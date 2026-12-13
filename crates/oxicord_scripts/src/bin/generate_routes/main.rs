mod query;
mod route;

use std::{error::Error, fs};

use heck::ToPascalCase;
use oxicord_scripts::openapi::OpenApiSpec;

struct GeneratedRoutes {
    routes: Vec<route::Route>,
    queries: Vec<query::Query>,
}

impl GeneratedRoutes {
    fn render(&self) -> String {
        let variants = self
            .routes
            .iter()
            .map(route::render_variant)
            .collect::<String>();
        let display_arms = self
            .routes
            .iter()
            .map(route::render_display_arm)
            .collect::<String>();
        let queries = self
            .queries
            .iter()
            .map(query::render)
            .collect::<Vec<_>>()
            .join("\n");
        let lifetime = if route::needs_lifetime(&self.routes) {
            "<'a>"
        } else {
            ""
        };
        let display_lifetime = if lifetime.is_empty() { "" } else { "<'_>" };

        include_str!("template.txt")
            .replace("{{route_lifetime}}", lifetime)
            .replace("{{display_lifetime}}", display_lifetime)
            .replace("{{route_variants}}", &variants)
            .replace("{{display_arms}}", &display_arms)
            .replace("{{queries}}", &queries)
    }
}

const IGNORED_ROUTES: [&str; 1] = ["/partner-sdk"];

fn generate(spec: &OpenApiSpec) -> Result<GeneratedRoutes, Box<dyn Error>> {
    let mut generated = GeneratedRoutes {
        routes: Vec::new(),
        queries: Vec::new(),
    };

    for (path, item) in &spec.paths {
        if IGNORED_ROUTES.iter().any(|p| path.starts_with(p)) {
            continue;
        };

        for (method, operation) in &item.operations {
            let name = operation.operation_id.to_pascal_case();
            generated
                .routes
                .push(route::from_operation(&name, method, path, item, operation)?);

            if let Some(query) = query::from_operation(&name, item, operation) {
                generated.queries.push(query);
            }
        }
    }

    route::sort_by_name(&mut generated.routes);
    query::sort_by_name(&mut generated.queries);

    Ok(generated)
}

const INPUT_FILE: &str = "discord_openapi_spec.json";
const OUTPUT_FILE: &str = "crates/oxicord_api_types/src/v10/generated/routes.rs";

fn main() -> Result<(), Box<dyn Error>> {
    let raw = fs::read_to_string(INPUT_FILE)?;
    let spec: OpenApiSpec = serde_json::from_str(&raw)?;
    fs::write(OUTPUT_FILE, generate(&spec)?.render())?;

    Ok(())
}
