use serde_json::Number;

use crate::openapi::ParameterSchema;

/// Converts an OpenAPI parameter into a Rust type.
///
/// # Examples
///
/// ```ignore
/// rust_type("guild_id", &schema) -> "GuildId"
/// ```
pub fn rust_type(name: &str, schema: &ParameterSchema) -> String {
    let is_snowflake = |s: &ParameterSchema| {
        s.reference
            .as_deref()
            .is_some_and(|reference| reference.ends_with("/SnowflakeType"))
    };

    let id = || match name {
        "application_id" => "ApplicationId",
        "attachment_id" => "AttachmentId",
        "channel_id" | "thread_id" | "target_channel_id" => "ChannelId",
        "emoji_id" => "EmojiId",
        "guild_id" => "GuildId",
        "interaction_id" => "InteractionId",
        e if e.contains("message_id") => "MessageId",
        "role_id" | "include_roles" | "mentions_role_id" => "RoleId",
        "guild_scheduled_event_id" => "ScheduledEventId",
        "exception_id"
        | "guild_scheduled_event_exception_id"
        | "guild_scheduled_event_exception_ids" => "ScheduledEventExceptionId",
        "rule_id" => "AutoModerationRuleId",
        "subscription_id" => "SubscriptionId",
        "request_id" => "JoinRequestId",
        "sound_id" => "SoundboardSoundId",
        "sticker_id" => "StickerId",
        "pack_id" => "StickerPackId",
        "author_id" | "mentions" => "UserId",
        e if e.contains("user_id") => "UserId",
        "webhook_id" => "WebhookId",
        "sku_id" => "SkuId",
        "team_id" => "TeamId",
        "lobby_id" => "LobbyId",
        "entitlement_id" => "EntitlementId",
        "command_id" => "CommandId",
        "integration_id" => "IntegrationId",
        _ => "AnyId",
    };

    if is_snowflake(schema) {
        return id().to_owned();
    }

    match schema.schema_type.as_deref() {
        Some("boolean") => "bool".to_owned(),
        Some("integer") => integer_type(schema).to_owned(),
        Some("array") if schema.items.as_deref().is_some_and(is_snowflake) => {
            format!("&'a [{}]", id())
        }
        Some("array") => "&'a [&'a str]".to_owned(),
        _ => "&'a str".to_owned(),
    }
}

fn integer_type(schema: &ParameterSchema) -> &'static str {
    let bound = |value: &Option<Number>| {
        value.as_ref().and_then(|value| {
            value
                .as_i64()
                .map(i128::from)
                .or_else(|| value.as_u64().map(i128::from))
        })
    };
    let minimum = bound(&schema.minimum);
    let maximum = bound(&schema.maximum);

    if minimum.is_some_and(|value| value < 0) || maximum.is_some_and(|value| value < 0) {
        let minimum = minimum.unwrap_or(i64::MIN as i128);
        let maximum = maximum.unwrap_or(i64::MAX as i128);
        if minimum >= i8::MIN as i128 && maximum <= i8::MAX as i128 {
            "i8"
        } else if minimum >= i16::MIN as i128 && maximum <= i16::MAX as i128 {
            "i16"
        } else if minimum >= i32::MIN as i128 && maximum <= i32::MAX as i128 {
            "i32"
        } else if minimum >= i64::MIN as i128 && maximum <= i64::MAX as i128 {
            "i64"
        } else {
            "i128"
        }
    } else {
        let maximum = maximum.unwrap_or(u64::MAX as i128);
        if maximum <= u8::MAX as i128 {
            "u8"
        } else if maximum <= u16::MAX as i128 {
            "u16"
        } else if maximum <= u32::MAX as i128 {
            "u32"
        } else {
            "u64"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::rust_type;
    use crate::openapi::ParameterSchema;

    fn schema(value: &str) -> ParameterSchema {
        serde_json::from_str(value).unwrap()
    }

    #[test]
    fn maps_ids_with_guarded_name_matches() {
        let schema = schema(r##"{"$ref":"#/components/schemas/SnowflakeType"}"##);
        assert_eq!(rust_type("referenced_message_id", &schema), "MessageId");
        assert_eq!(rust_type("some_user_id", &schema), "UserId");
    }

    #[test]
    fn selects_integer_type_from_schema_bounds() {
        assert_eq!(
            rust_type(
                "count",
                &schema(r#"{"type":"integer","minimum":1,"maximum":100}"#)
            ),
            "u8"
        );
        assert_eq!(
            rust_type(
                "count",
                &schema(r#"{"type":"integer","minimum":0,"maximum":6000}"#)
            ),
            "u16"
        );
        assert_eq!(
            rust_type(
                "count",
                &schema(r#"{"type":"integer","minimum":-10,"maximum":10}"#)
            ),
            "i8"
        );
        assert_eq!(rust_type("count", &schema(r#"{"type":"integer"}"#)), "u64");
    }
}
