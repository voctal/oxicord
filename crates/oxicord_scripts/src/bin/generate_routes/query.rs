use oxicord_scripts::openapi::{Operation, PathItem, params, rust_type};

pub(super) struct Query {
    name: String,
    fields: Vec<QueryField>,
}

struct QueryField {
    name: String,
    kind: String,
}

pub(super) fn from_operation(name: &str, item: &PathItem, operation: &Operation) -> Option<Query> {
    let fields = params(item, operation, "query")
        .map(|param| QueryField {
            name: if param.name == "type" {
                "kind".to_owned()
            } else {
                param.name.clone()
            },
            kind: rust_type(&param.name, &param.schema),
        })
        .collect::<Vec<_>>();

    (!fields.is_empty()).then(|| Query {
        name: name.to_owned(),
        fields,
    })
}

pub(super) fn render(query: &Query) -> String {
    let lifetime = if query.fields.iter().any(|field| field.kind.contains("'a")) {
        "<'a>"
    } else {
        ""
    };
    let mut output = format!(
        "#[derive(Clone, Debug, Default, PartialEq)]\npub struct {}Query{lifetime} {{\n",
        query.name
    );

    for field in &query.fields {
        output.push_str(&format!(
            "    pub {}: Option<{}>,\n",
            field.name, field.kind
        ));
    }

    output.push_str("}\n");

    output
}

pub(super) fn sort_by_name(queries: &mut [Query]) {
    queries.sort_by(|left, right| left.name.cmp(&right.name));
}
