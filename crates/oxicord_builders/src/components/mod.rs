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
mod collapsible;
mod color_picker;
mod container;
mod file;
mod file_upload;
mod label;
mod media_gallery;
mod mentionable_select;
mod overflow_menu;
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
pub use collapsible::*;
pub use color_picker::*;
pub use container::*;
pub use file::*;
pub use file_upload::*;
pub use label::*;
pub use media_gallery::*;
pub use mentionable_select::*;
pub use overflow_menu::*;
pub use radio_group::*;
pub use role_select::*;
pub use section::*;
pub use separator::*;
pub use string_select::*;
pub use text_display::*;
pub use text_input::*;
pub use thumbnail::*;
pub use user_select::*;

macro_rules! impl_builder_conversions {
    ($builder:ty => $component:ty) => {
        impl From<$builder> for $component {
            fn from(builder: $builder) -> Self {
                builder.build()
            }
        }

        impl From<$builder> for oxicord_api_types::v10::components::ApiComponent {
            fn from(builder: $builder) -> Self {
                builder.build().into()
            }
        }
    };
}

impl_builder_conversions!(ActionRowBuilder => oxicord_api_types::v10::components::ApiActionRowComponent);
impl_builder_conversions!(ButtonBuilder => oxicord_api_types::v10::components::ApiButtonComponent);
impl_builder_conversions!(ChannelSelectBuilder => oxicord_api_types::v10::components::ApiChannelSelectComponent);
impl_builder_conversions!(MentionableSelectBuilder => oxicord_api_types::v10::components::ApiMentionableSelectComponent);
impl_builder_conversions!(RoleSelectBuilder => oxicord_api_types::v10::components::ApiRoleSelectComponent);
impl_builder_conversions!(StringSelectBuilder => oxicord_api_types::v10::components::ApiStringSelectComponent);
impl_builder_conversions!(UserSelectBuilder => oxicord_api_types::v10::components::ApiUserSelectComponent);
impl_builder_conversions!(TextInputBuilder => oxicord_api_types::v10::components::ApiTextInputComponent);
impl_builder_conversions!(TextDisplayBuilder => oxicord_api_types::v10::components::ApiTextDisplayComponent);
impl_builder_conversions!(ThumbnailBuilder => oxicord_api_types::v10::components::ApiThumbnailComponent);
impl_builder_conversions!(MediaGalleryBuilder => oxicord_api_types::v10::components::ApiMediaGalleryComponent);
impl_builder_conversions!(FileBuilder => oxicord_api_types::v10::components::ApiFileComponent);
impl_builder_conversions!(SeparatorBuilder => oxicord_api_types::v10::components::ApiSeparatorComponent);
impl_builder_conversions!(ContainerBuilder => oxicord_api_types::v10::components::ApiContainerComponent);
impl_builder_conversions!(LabelBuilder => oxicord_api_types::v10::components::ApiLabelComponent);
impl_builder_conversions!(FileUploadBuilder => oxicord_api_types::v10::components::ApiFileUploadComponent);
impl_builder_conversions!(RadioGroupBuilder => oxicord_api_types::v10::components::ApiRadioGroupComponent);
impl_builder_conversions!(CheckboxGroupBuilder => oxicord_api_types::v10::components::ApiCheckboxGroupComponent);
impl_builder_conversions!(CheckboxBuilder => oxicord_api_types::v10::components::ApiCheckboxComponent);
impl_builder_conversions!(SectionBuilder => oxicord_api_types::v10::components::ApiSectionComponent);
impl_builder_conversions!(ColorPickerBuilder => oxicord_api_types::v10::components::ApiColorPickerComponent);
impl_builder_conversions!(CollapsibleBuilder => oxicord_api_types::v10::components::ApiCollapsibleComponent);
impl_builder_conversions!(OverflowMenuBuilder => oxicord_api_types::v10::components::ApiOverflowMenuComponent);
impl_builder_conversions!(MenuActionItemBuilder => oxicord_api_types::v10::components::ApiMenuActionItem);
