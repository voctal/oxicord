#![doc = include_str!("../README.md")]

use proc_macro::TokenStream;

mod discord_bitflags;
mod discord_builder;
mod discord_enum;
mod discord_str_enum;
mod discord_tagged_enum;
mod discord_type;
mod utils;

/// Creates a Discord bitflags, which serializes into a number,
/// and auto derives basic traits.
///
/// Note: unknown bits are kept when it deserializes.
#[proc_macro]
pub fn discord_bitflags(input: TokenStream) -> TokenStream {
    discord_bitflags::expand(input)
}

/// Derives the common traits of the Discord API types structures, and
/// adds the serde attributes that optional fields need.
///
/// The type of a field says how it is (de)serialized:
///
/// | Discord docs     | Field                           | `None` is                            |
/// |------------------|---------------------------------|--------------------------------------|
/// | `field`: `T`     | `field: T`                      |                                      |
/// | `field?`: `T`    | `field: Option<T>`              | left out                             |
/// | `field`: `?T`    | `#[nullable] field: Option<T>`  | `null`                               |
/// | `field?`: `?T`   | `field: Option<Option<T>>`      | left out, and `Some(None)` is `null` |
///
/// Attributes written by hand have priority over the generated ones.
///
/// Note: `Option<Option<T>>` fields use `crate::serde_utils::double_option`.
///
/// ```
/// # use oxicord_macros::discord_type;
/// #[discord_type]
/// pub struct Example {
///     pub optional: Option<u32>,
///     #[nullable]
///     pub nullable: Option<u32>,
/// }
///
/// let example = Example { optional: None, nullable: None };
/// assert_eq!(serde_json::to_string(&example).unwrap(), r#"{"nullable":null}"#);
/// ```
#[proc_macro_attribute]
pub fn discord_type(_attr: TokenStream, item: TokenStream) -> TokenStream {
    discord_type::expand(item)
}

/// Adds a `new` function and chainable setters to a structure.
///
/// - `new` takes the required fields (the ones that are not an `Option`).
/// - Each field has a setter with its name. It takes anything that converts into
///   the type of the field, or an iterator for a `Vec`.
/// - `Option<Option<T>>` fields also have a `null_{field}` method, to send `null`.
/// - If there is no required field, `Default` is implemented as well.
///
/// Using it is optional: a struct literal works too, with
/// `..Default::default()` or `..Example::new(...)`.
///
/// ```
/// # use oxicord_macros::DiscordBuilder;
/// #[derive(Debug, PartialEq, DiscordBuilder)]
/// pub struct Example {
///     pub content: Option<String>,
///     pub topic: Option<Option<String>>,
///     pub roles: Option<Vec<u64>>,
/// }
///
/// let example = Example::new().content("Hello").null_topic().roles([1, 2]);
/// assert_eq!(
///     example,
///     Example {
///         content: Some("Hello".to_string()),
///         topic: Some(None),
///         roles: Some(vec![1, 2]),
///     }
/// );
///
/// let example = Example {
///     content: Some("Hello".to_string()),
///     ..Default::default()
/// };
/// assert_eq!(example, Example::new().content("Hello"));
/// ```
#[proc_macro_derive(DiscordBuilder)]
pub fn discord_builder(input: TokenStream) -> TokenStream {
    discord_builder::expand(input)
}

/// Creates an untagged enum of structures, deserialized using their `type` field.
///
/// The argument is the [`discord_enum`] of the `type` field, its variants
/// must have the same names. Other types are kept in an `Unknown` variant.
///
/// `From` is implemented for the value of each variant (and for `T` if it is a `Box<T>`).
///
/// ```
/// # use serde;
/// # use oxicord_macros::{discord_enum, discord_tagged_enum, discord_type};
///
/// #[discord_enum(u8)]
/// pub enum ComponentType {
///     TextDisplay = 10,
/// }
///
/// #[discord_type]
/// pub struct ApiTextDisplayComponent {
///     #[serde(rename = "type")]
///     pub kind: ComponentType,
///     pub content: String,
/// }
///
/// #[discord_tagged_enum(ComponentType)]
/// pub enum ApiComponent {
///     TextDisplay(ApiTextDisplayComponent),
/// }
///
/// let component: ApiComponent =
///     serde_json::from_str(r#"{"type":10,"content":"Hello, world!"}"#).unwrap();
/// assert!(matches!(component, ApiComponent::TextDisplay(_)));
/// ```
#[proc_macro_attribute]
pub fn discord_tagged_enum(attr: TokenStream, item: TokenStream) -> TokenStream {
    discord_tagged_enum::expand(attr, item)
}

/// Create a Discord non-exhaustive enum with an Unknown variant.
#[proc_macro_attribute]
pub fn discord_enum(attr: TokenStream, input: TokenStream) -> TokenStream {
    discord_enum::expand(attr, input)
}

/// Like [`discord_enum`] but for string enums.
///
/// Variant names are converted to snake_case, but you can override
/// them use `#[value = "..."]` like this:
///
/// ```
/// # use serde;
/// # use oxicord_macros::discord_str_enum;
///
/// #[discord_str_enum]
/// pub enum Example {
///     TestA,
///     #[value = "another_name"]
///     TestB,
/// }
/// ```
///
/// Use `#[discord_str_enum(SCREAMING_SNAKE_CASE)]` if the values are uppercase.
#[proc_macro_attribute]
pub fn discord_str_enum(attr: TokenStream, item: TokenStream) -> TokenStream {
    discord_str_enum::expand(attr, item)
}
