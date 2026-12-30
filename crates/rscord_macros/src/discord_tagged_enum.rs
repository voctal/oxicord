use proc_macro::TokenStream;
use quote::quote;
use syn::{Error, Fields, ItemEnum, Path, parse_macro_input};

use crate::utils::generic_arg;

/// See the docs in lib.rs
pub(super) fn expand(attr: TokenStream, item: TokenStream) -> TokenStream {
    let tag = parse_macro_input!(attr as Path);
    let input = parse_macro_input!(item as ItemEnum);

    let name = &input.ident;
    let vis = &input.vis;
    let attrs = &input.attrs;
    let variants = input.variants.iter();

    let mut idents = Vec::new();
    let mut from_impls = Vec::new();
    for variant in &input.variants {
        let ident = &variant.ident;
        let ty = match &variant.fields {
            Fields::Unnamed(fields) if fields.unnamed.len() == 1 => &fields.unnamed[0].ty,
            _ => {
                return Error::new_spanned(variant, "expected a variant with exactly one value")
                    .into_compile_error()
                    .into();
            }
        };

        from_impls.push(quote! {
            impl ::core::convert::From<#ty> for #name {
                fn from(value: #ty) -> Self {
                    Self::#ident(value)
                }
            }
        });
        if let Some(inner) = generic_arg(ty, "Box") {
            from_impls.push(quote! {
                impl ::core::convert::From<#inner> for #name {
                    fn from(value: #inner) -> Self {
                        Self::#ident(::std::boxed::Box::new(value))
                    }
                }
            });
        }
        idents.push(ident);
    }

    quote! {
        #(#attrs)*
        #[derive(Debug, Clone, PartialEq, ::serde::Serialize)]
        #[serde(untagged)]
        #[non_exhaustive]
        #vis enum #name {
            #(#variants,)*
            /// A type unknown to this version of the crate, kept as raw JSON.
            Unknown(::serde_json::Value),
        }

        impl<'de> ::serde::Deserialize<'de> for #name {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> ::core::result::Result<Self, D::Error> {
                use ::serde::de::Error as _;

                let value = <::serde_json::Value as ::serde::Deserialize>::deserialize(deserializer)?;
                let tag = value.get("type").ok_or_else(|| D::Error::missing_field("type"))?;
                let tag = <#tag as ::serde::Deserialize>::deserialize(tag).map_err(D::Error::custom)?;

                match tag {
                    #(#tag::#idents => ::serde_json::from_value(value).map(Self::#idents),)*
                    _ => return ::core::result::Result::Ok(Self::Unknown(value)),
                }
                .map_err(D::Error::custom)
            }
        }

        #(#from_impls)*
    }
    .into()
}
