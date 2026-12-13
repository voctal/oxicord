use std::collections::HashMap;

use serde::Deserialize;
use serde_json::Number;

#[derive(Deserialize)]
pub struct OpenApiSpec {
    pub paths: HashMap<String, PathItem>,
}

#[derive(Deserialize)]
pub struct PathItem {
    #[serde(default)]
    pub parameters: Vec<Parameter>,
    #[serde(flatten)]
    pub operations: HashMap<String, Operation>,
}

#[derive(Deserialize)]
pub struct Operation {
    #[serde(rename = "operationId")]
    pub operation_id: String,
    #[serde(default)]
    pub parameters: Vec<Parameter>,
}

#[derive(Deserialize)]
pub struct Parameter {
    pub name: String,
    #[serde(rename = "in")]
    pub location: String,
    pub schema: ParameterSchema,
}

#[derive(Deserialize)]
pub struct ParameterSchema {
    #[serde(rename = "$ref")]
    pub reference: Option<String>,
    #[serde(rename = "type")]
    pub schema_type: Option<String>,
    pub items: Option<Box<ParameterSchema>>,
    pub minimum: Option<Number>,
    pub maximum: Option<Number>,
}
