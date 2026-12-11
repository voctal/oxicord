macro_rules! impl_component_builder_methods {
    (add $field:ident {
        $(
            $(#[$meta:meta])*
            $method:ident($($arg:ident: $arg_ty:ty),* $(,)?)
                : $builder:ty = $new:expr => $variant:ident;
        )*
    }) => {
        $(
            $(#[$meta])*
            pub fn $method<F>(mut self, $($arg: $arg_ty,)* f: F) -> Self
            where
                F: FnOnce($builder) -> $builder,
            {
                self.$field
                    .push(ApiComponent::$variant(f($new).build()));
                self
            }
        )*
    };
    (set $field:ident {
        $(
            $(#[$meta:meta])*
            $method:ident($($arg:ident: $arg_ty:ty),* $(,)?)
                : $builder:ty = $new:expr => $variant:ident;
        )*
    }) => {
        $(
            $(#[$meta])*
            pub fn $method<F>(mut self, $($arg: $arg_ty,)* f: F) -> Self
            where
                F: FnOnce($builder) -> $builder,
            {
                self.$field = Box::new(ApiComponent::$variant(f($new).build()));
                self
            }
        )*
    };
}

mod action_row;
mod button;
mod channel_select;
mod checkbox;
mod checkbox_group;
mod container;
mod file;
mod file_upload;
mod label;
mod media_gallery;
mod mentionable_select;
mod radio_group;
mod role_select;
mod section;
mod separator;
mod string_select;
mod text_display;
mod text_input;
mod thumbnail;
mod user_select;

pub use action_row::*;
pub use button::*;
pub use channel_select::*;
pub use checkbox::*;
pub use checkbox_group::*;
pub use container::*;
pub use file::*;
pub use file_upload::*;
pub use label::*;
pub use media_gallery::*;
pub use mentionable_select::*;
pub use radio_group::*;
pub use role_select::*;
pub use section::*;
pub use separator::*;
pub use string_select::*;
pub use text_display::*;
pub use text_input::*;
pub use thumbnail::*;
pub use user_select::*;
