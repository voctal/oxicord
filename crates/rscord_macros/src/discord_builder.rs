use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::{Attribute, Data, DeriveInput, Error, Fields, Type, ext::IdentExt, parse_macro_input};

use crate::utils::{generic_arg, is_primitive};

/// See the docs in lib.rs
pub(super) fn expand(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_struct(&input)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

fn expand_struct(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let name = &input.ident;
    let Data::Struct(data) = &input.data else {
        return Err(Error::new_spanned(
            name,
            "`DiscordBuilder` only works on structs",
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(Error::new_spanned(
            name,
            "`DiscordBuilder` needs named fields",
        ));
    };

    let mut params = Vec::new();
    let mut values = Vec::new();
    let mut setters = Vec::new();

    for field in &fields.named {
        let ident = field.ident.as_ref().expect("the fields are named");
        let vis = &field.vis;
        let docs: Vec<&Attribute> = field
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("doc"))
            .collect();

        let optional = generic_arg(&field.ty, "Option");
        let nullable = optional.and_then(|inner| generic_arg(inner, "Option"));
        let (param, convert) = parameter(nullable.or(optional).unwrap_or(&field.ty));

        if optional.is_some() {
            values.push(quote!(#ident: ::core::option::Option::None));
        } else {
            params.push(quote!(#ident: #param));
            values.push(quote!(#ident: { let value = #ident; #convert }));
        }

        let value = match (optional, nullable) {
            (_, Some(_)) => {
                quote!(::core::option::Option::Some(::core::option::Option::Some(#convert)))
            }
            (Some(_), None) => quote!(::core::option::Option::Some(#convert)),
            (None, None) => convert,
        };
        let summary = format!("Sets the `{}` field.", ident.unraw());
        setters.push(quote! {
            #[doc = #summary]
            #[doc = ""]
            #(#docs)*
            #[must_use]
            #vis fn #ident(mut self, value: #param) -> Self {
                self.#ident = #value;
                self
            }
        });

        if nullable.is_some() {
            let null_ident = format_ident!("null_{}", ident.unraw());
            let summary = format!(
                "Sets the `{}` field to `null`, instead of leaving it out.",
                ident.unraw()
            );
            setters.push(quote! {
                #[doc = #summary]
                #[must_use]
                #vis fn #null_ident(mut self) -> Self {
                    self.#ident = ::core::option::Option::Some(::core::option::Option::None);
                    self
                }
            });
        }
    }

    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    // A default value would be meaningless for required fields
    let default = params.is_empty().then(|| {
        quote! {
            #[automatically_derived]
            impl #impl_generics ::core::default::Default for #name #ty_generics #where_clause {
                fn default() -> Self {
                    Self::new()
                }
            }
        }
    });
    let new_doc = if params.is_empty() {
        format!("Creates a `{name}` with every field unset.")
    } else {
        format!("Creates a `{name}` from its required fields, the others are unset.")
    };
    let vis = &input.vis;

    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics #name #ty_generics #where_clause {
            #[doc = #new_doc]
            #[allow(clippy::too_many_arguments)]
            #vis fn new(#(#params),*) -> Self {
                Self { #(#values),* }
            }

            #(#setters)*
        }

        #default
    })
}

/// The type of a setter parameter for a field of type `ty`,
/// and the expression converting `value` into `ty`.
fn parameter(ty: &Type) -> (TokenStream2, TokenStream2) {
    // `impl Into<u32>` breaks the inference of literals
    if is_primitive(ty) {
        return (quote!(#ty), quote!(value));
    }

    if let Some(item) = generic_arg(ty, "Vec") {
        return if is_primitive(item) {
            (
                quote!(impl ::core::iter::IntoIterator<Item = #item>),
                quote!(value.into_iter().collect()),
            )
        } else {
            (
                quote!(impl ::core::iter::IntoIterator<Item = impl ::core::convert::Into<#item>>),
                quote!(value.into_iter().map(::core::convert::Into::into).collect()),
            )
        };
    }

    (
        quote!(impl ::core::convert::Into<#ty>),
        quote!(::core::convert::Into::into(value)),
    )
}
