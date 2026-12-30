use proc_macro::TokenStream;
use quote::quote;
use syn::{
    Attribute, Error, Field, Fields, Item, Meta, Token, parse_macro_input, parse_quote,
    punctuated::Punctuated,
};

use crate::utils::generic_arg;

/// See the docs in lib.rs
pub(super) fn expand(item: TokenStream) -> TokenStream {
    let mut item = parse_macro_input!(item as Item);

    if let Item::Struct(item) = &mut item
        && let Fields::Named(fields) = &mut item.fields
    {
        for field in &mut fields.named {
            if let Err(error) = add_serde_attributes(field) {
                return error.into_compile_error().into();
            }
        }
    }

    quote! {
        #[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
        #item
    }
    .into()
}

/// Adds the serde attributes an optional field needs, except those already written by hand.
fn add_serde_attributes(field: &mut Field) -> syn::Result<()> {
    let attrs_count = field.attrs.len();
    field.attrs.retain(|attr| !attr.path().is_ident("nullable"));
    let nullable = field.attrs.len() != attrs_count;

    let inner = generic_arg(&field.ty, "Option");
    let double = inner.is_some_and(|inner| generic_arg(inner, "Option").is_some());

    if nullable {
        return if inner.is_some() && !double {
            Ok(())
        } else {
            Err(Error::new_spanned(
                &field.ty,
                "`#[nullable]` is for required keys, the type must be `Option<T>`",
            ))
        };
    }
    if inner.is_none() {
        return Ok(());
    }

    let existing = serde_keys(&field.attrs)?;
    let has = |keys: &[&str]| existing.iter().any(|key| keys.contains(&key.as_str()));

    if !has(&["default", "flatten"]) {
        field.attrs.push(parse_quote!(#[serde(default)]));
    }
    if !has(&["skip_serializing_if", "skip_serializing", "skip", "flatten"]) {
        field
            .attrs
            .push(parse_quote!(#[serde(skip_serializing_if = "Option::is_none")]));
    }
    if double && !has(&["deserialize_with", "with", "skip_deserializing", "skip"]) {
        field
            .attrs
            .push(parse_quote!(#[serde(deserialize_with = "crate::serde_utils::double_option")]));
    }

    Ok(())
}

/// Every key used in the `#[serde(...)]` attributes.
fn serde_keys(attrs: &[Attribute]) -> syn::Result<Vec<String>> {
    let mut keys = Vec::new();
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("serde")) {
        let metas = attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
        keys.extend(
            metas
                .iter()
                .filter_map(|meta| meta.path().get_ident().map(ToString::to_string)),
        );
    }
    Ok(keys)
}
