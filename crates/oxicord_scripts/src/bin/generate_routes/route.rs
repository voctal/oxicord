use oxicord_scripts::openapi::{Operation, PathItem, params, rust_type};

pub(super) struct Route {
    name: String,
    method: String,
    path: String,
    fields: Vec<RouteField>,
    path_parts: Vec<PathPart>,
}

struct RouteField {
    name: String,
    kind: String,
}

enum PathPart {
    Literal(String),
    Field(String),
}

impl PathPart {
    fn render_display(&self) -> String {
        match self {
            Self::Literal(value) => format!("f.write_str(\"{value}\")"),
            Self::Field(name) if name == "emoji_name" => {
                format!("f.write_str(&urlencoding::encode({name}))")
            }
            Self::Field(name) => format!("Display::fmt({name}, f)"),
        }
    }
}

impl Route {
    fn render_variant(&self) -> String {
        let fields = self
            .fields
            .iter()
            .map(|field| format!("        {}: {},\n", field.name, field.kind))
            .collect::<String>();
        let variant = if fields.is_empty() {
            format!("    {},\n", self.name)
        } else {
            format!("    {} {{\n{fields}    }},\n", self.name)
        };
        format!("    /// `{} {}`\n{variant}", self.method, self.path)
    }

    fn render_display_arm(&self) -> String {
        let fields = self
            .fields
            .iter()
            .map(|field| field.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let pattern = if fields.is_empty() {
            String::new()
        } else {
            format!(" {{{fields}}}")
        };
        let mut parts = self
            .path_parts
            .iter()
            .map(PathPart::render_display)
            .collect::<Vec<_>>();
        let result = parts
            .pop()
            .unwrap_or_else(|| "f.write_str(\"\")".to_owned());
        let expression = if parts.is_empty() {
            result
        } else {
            let statements = parts
                .iter()
                .map(|part| format!("                {part}?;"))
                .collect::<Vec<_>>()
                .join("\n");
            format!("{{\n{statements}\n                {result}\n            }}")
        };

        format!(
            "            Self::{}{pattern} => {expression},\n",
            self.name
        )
    }
}

pub(super) fn from_operation(
    name: &str,
    method: &str,
    path: &str,
    item: &PathItem,
    operation: &Operation,
) -> Result<Route, &'static str> {
    let fields = params(item, operation, "path")
        .map(|param| RouteField {
            name: param.name.clone(),
            kind: rust_type(&param.name, &param.schema),
        })
        .collect();

    Ok(Route {
        name: name.to_owned(),
        method: method.to_uppercase(),
        path: path.to_owned(),
        fields,
        path_parts: path_parts(path)?,
    })
}

pub(super) fn render_variant(route: &Route) -> String {
    route.render_variant()
}

pub(super) fn render_display_arm(route: &Route) -> String {
    route.render_display_arm()
}

pub(super) fn needs_lifetime(routes: &[Route]) -> bool {
    routes
        .iter()
        .flat_map(|route| &route.fields)
        .any(|field| field.kind.contains("'a"))
}

pub(super) fn sort_by_name(routes: &mut [Route]) {
    routes.sort_by(|left, right| left.name.cmp(&right.name));
}

fn path_parts(path: &str) -> Result<Vec<PathPart>, &'static str> {
    let mut parts = vec![PathPart::Literal("/".to_owned())];
    let mut rest = path.trim_start_matches('/');

    while let Some(start) = rest.find('{') {
        let end = start + rest[start..].find('}').ok_or("unclosed `}`")?;

        if start > 0 {
            parts.push(PathPart::Literal(rest[..start].to_owned()));
        }

        parts.push(PathPart::Field(rest[start + 1..end].to_owned()));
        rest = &rest[end + 1..];
    }

    if !rest.is_empty() {
        parts.push(PathPart::Literal(rest.to_owned()));
    }

    Ok(parts)
}

#[cfg(test)]
mod tests {
    use super::Route;

    #[test]
    fn renders_a_multi_part_path_as_a_result() {
        let route = Route {
            name: "GetChannelMessage".to_owned(),
            method: "GET".to_owned(),
            path: "/channels/{channel_id}/messages".to_owned(),
            fields: vec![super::RouteField {
                name: "channel_id".to_owned(),
                kind: "ChannelId".to_owned(),
            }],
            path_parts: super::path_parts("/channels/{channel_id}/messages").unwrap(),
        };

        let arm = route.render_display_arm();
        assert!(arm.starts_with(
            "            Self::GetChannelMessage {channel_id} => {\n                f.write_str(\"/\")?;"
        ));
        assert!(arm.contains("Display::fmt(channel_id, f)?;"));
        assert!(arm.ends_with("f.write_str(\"/messages\")\n            },\n"));
    }
}
