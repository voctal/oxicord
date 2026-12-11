use std::{collections::BTreeMap, error::Error, fmt::Write, fs};

use heck::ToPascalCase;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Spec {
    paths: BTreeMap<String, PathItem>,
}

#[derive(Deserialize)]
struct PathItem {
    #[serde(default)]
    parameters: Vec<Parameter>,
    #[serde(flatten)]
    operations: BTreeMap<String, Operation>,
}

#[derive(Deserialize)]
struct Operation {
    #[serde(rename = "operationId")]
    operation_id: String,
    #[serde(default)]
    parameters: Vec<Parameter>,
}

#[derive(Deserialize)]
struct Parameter {
    name: String,
    #[serde(rename = "in")]
    location: String,
    schema: Value,
}

/// Converts an OpenAPI parameter into a Rust type.
///
/// # Examples
/// ```ignore
/// rust_type("guild_id", &schema) -> "GuildId"
/// ```
fn rust_type(name: &str, schema: &Value) -> String {
    let is_snowflake = |s: &Value| {
        s["$ref"]
            .as_str()
            .is_some_and(|r| r.ends_with("/SnowflakeType"))
    };

    let id = || match name {
        "application_id" => "ApplicationId",
        "attachment_id" => "AttachmentId",
        "channel_id" | "thread_id" | "target_channel_id" => "ChannelId",
        "emoji_id" => "EmojiId",
        "guild_id" => "GuildId",
        "interaction_id" => "InteractionId",
        "message_id" | "target_message_id" | "replied_to_message_id" => "MessageId",
        "role_id" | "include_roles" | "mentions_role_id" => "RoleId",
        "guild_scheduled_event_id" => "ScheduledEventId",
        "sound_id" => "SoundboardSoundId",
        "sticker_id" => "StickerId",
        "pack_id" => "StickerPackId",
        "user_id" | "user_id_1" | "user_id_2" | "author_id" | "mentions" | "replied_to_user_id" => {
            "UserId"
        }
        "webhook_id" => "WebhookId",
        "sku_id" => "SkuId",
        "team_id" => "TeamId",
        _ => "AnyId",
    };

    if is_snowflake(schema) {
        return id().to_owned();
    }

    match schema["type"].as_str() {
        Some("boolean") => "bool".to_owned(),
        Some("integer") => "u64".to_owned(),
        Some("array") if is_snowflake(&schema["items"]) => format!("&'a [{}]", id()),
        Some("array") => "&'a [&'a str]".to_owned(),
        _ => "&'a str".to_owned(),
    }
}

fn params<'a>(
    item: &'a PathItem,
    operation: &'a Operation,
    location: &'a str,
) -> impl Iterator<Item = &'a Parameter> {
    item.parameters
        .iter()
        .chain(&operation.parameters)
        .filter(move |p| p.location == location)
}

fn main() -> Result<(), Box<dyn Error>> {
    let raw = fs::read_to_string("discord_openapi.json")?;
    let spec: Spec = serde_json::from_str(&raw)?;

    let mut variants = String::new();
    let mut display_arms = String::new();
    let mut queries = String::new();

    for (path, item) in &spec.paths {
        for (method, operations) in &item.operations {
            let variant = operations.operation_id.to_pascal_case();

            let mut fields = String::new();
            let mut path_fields: Vec<String> = Vec::new();

            for param in params(item, operations, "path") {
                let name = &param.name;
                let kind = rust_type(&param.name, &param.schema);

                path_fields.push(name.to_owned());
                writeln!(fields, "        {name}: {kind},")?;
            }

            let pattern = if path_fields.is_empty() {
                String::new()
            } else {
                format!("{{ {} }}", path_fields.join(","))
            };

            writeln!(variants, "/// `{} {path}`", method.to_uppercase())?;

            if fields.is_empty() {
                writeln!(variants, "{variant},")?;
            } else {
                writeln!(variants, "{variant} {{\n{fields}    }},")?;
            }

            let mut parts: Vec<String> = Vec::new();
            let mut rest = path.trim_start_matches("/");

            while let Some(start) = rest.find("{") {
                let end = start + rest[start..].find("}").ok_or("unclosed `}`")?;

                if start > 0 {
                    parts.push(format!("f.write_str(\"{}\")", &rest[..start]))
                }

                parts.push(format!("Display::fmt({}, f)", &rest[start + 1..end]));
                rest = &rest[end + 1..];
            }

            if !rest.is_empty() {
                parts.push(format!("f.write_str(\"{rest}\")"));
            }

            if parts.len() == 1 {
                writeln!(display_arms, "Self::{variant}{pattern} => {},", parts[0])?;
            } else {
                writeln!(
                    display_arms,
                    "Self::{variant}{pattern} => {{\n{}\n}}",
                    parts.join("?;\n")
                )?;
            }

            let mut query_fields = String::new();

            for param in params(item, operations, "query") {
                // `type` is a Rust keyword
                let name = if param.name == "type" {
                    "kind"
                } else {
                    &param.name
                };
                let kind = rust_type(&param.name, &param.schema);

                writeln!(query_fields, "pub {name}: Option<{kind}>,")?;
            }

            if !query_fields.is_empty() {
                let lifetime = if query_fields.contains("'a") {
                    "<'a>"
                } else {
                    ""
                };

                writeln!(
                    queries,
                    "
                    #[derive(Clone, Debug, Default, PartialEq)]\n\
                    pub struct {variant}Query{lifetime} {{\n{query_fields}}}\n",
                )?;
            }
        }
    }

    let lifetime = if variants.contains("'a") { "<'a>" } else { "" };
    let elided = if lifetime.is_empty() { "" } else { "<'_>" };

    let output = format!(
        "//! AUTO-GENERATED, DO NOT EDIT MANUALLY\n\
        \n\
        use std::fmt::{{Display, Formatter, Result as FmtResult}};\n\
        \n\
        use oxicord_snowflake::*;\n\
        \n\
        #[derive(Clone, Debug, Eq, Hash, PartialEq)]\n\
        #[non_exhaustive]\n\
        pub enum Route{lifetime} {{\n{variants}}}\n\
        \n\
        impl Display for Route{elided} {{\n\
        \x20   fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {{\n\
        \x20       match self {{\n{display_arms}        }}\n    }}\n}}\n\
        \n\
        {queries}"
    );

    fs::write("route.rs", output)?;

    Ok(())
}
