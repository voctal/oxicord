use crate::openapi::{Operation, Parameter, PathItem};

pub fn params<'a>(
    item: &'a PathItem,
    operation: &'a Operation,
    location: &'a str,
) -> impl Iterator<Item = &'a Parameter> {
    item.parameters
        .iter()
        .chain(&operation.parameters)
        .filter(move |p| p.location == location)
}
