//! Message and modal component types.

use oxicord_macros::{
    discord_bitflags, discord_enum, discord_str_enum, discord_tagged_enum, discord_type,
};
use oxicord_snowflake::{AnyId, AttachmentId, SkuId};

use crate::v10::{channel::ChannelType, emoji::ApiPartialEmoji};

/// See <https://docs.discord.com/developers/components/reference#component-object-component-types>
#[discord_enum(u8)]
pub enum ComponentType {
    /// Container to display a row of interactive components.
    ActionRow = 1,
    /// Button component.
    Button = 2,
    /// Select menu for picking from defined text options.
    StringSelect = 3,
    /// Text Input component.
    TextInput = 4,
    /// Select menu for users.
    UserSelect = 5,
    /// Select menu for roles.
    RoleSelect = 6,
    /// Select menu for mentionables (users and roles).
    MentionableSelect = 7,
    /// Select menu for channels.
    ChannelSelect = 8,
    /// Container to display text alongside an accessory component.
    Section = 9,
    /// Markdown text.
    TextDisplay = 10,
    /// Small image that can be used as an accessory.
    Thumbnail = 11,
    /// Display images and other media.
    MediaGallery = 12,
    /// Displays an attached file.
    File = 13,
    /// Component to add vertical padding between other components.
    Separator = 14,
    /// Container that visually groups a set of components.
    Container = 17,
    /// Container associating a label and description with a component.
    Label = 18,
    /// Component for uploading files.
    FileUpload = 19,
    /// Single-choice set of options.
    RadioGroup = 21,
    /// Multi-selectable group of checkboxes.
    CheckboxGroup = 22,
    /// Single checkbox for yes/no choice.
    Checkbox = 23,
    /// Expandable group of components.
    Collapsible = 24,
    /// Menu for additional actions.
    OverflowMenu = 25,
    /// Action item for an Overflow Menu.
    MenuActionItem = 26,
    /// Color selection input.
    ColorPicker = 28,
}

/// Any component.
///
/// See <https://docs.discord.com/developers/components/reference>
// TODO: less memory usage if possible
#[discord_tagged_enum(ComponentType)]
pub enum ApiComponent {
    ActionRow(ApiActionRowComponent),
    Button(ApiButtonComponent),
    ChannelSelect(ApiChannelSelectComponent),
    MentionableSelect(ApiMentionableSelectComponent),
    RoleSelect(ApiRoleSelectComponent),
    StringSelect(ApiStringSelectComponent),
    UserSelect(ApiUserSelectComponent),
    TextInput(ApiTextInputComponent),
    TextDisplay(ApiTextDisplayComponent),
    Thumbnail(ApiThumbnailComponent),
    MediaGallery(ApiMediaGalleryComponent),
    File(ApiFileComponent),
    Separator(ApiSeparatorComponent),
    Container(ApiContainerComponent),
    Label(ApiLabelComponent),
    FileUpload(ApiFileUploadComponent),
    RadioGroup(ApiRadioGroupComponent),
    CheckboxGroup(ApiCheckboxGroupComponent),
    Checkbox(ApiCheckboxComponent),
    Section(ApiSectionComponent),
    Collapsible(ApiCollapsibleComponent),
    OverflowMenu(ApiOverflowMenuComponent),
    MenuActionItem(ApiMenuActionItem),
    ColorPicker(ApiColorPickerComponent),
}

/// See <https://docs.discord.com/developers/components/reference#action-row>
#[discord_type]
pub struct ApiActionRowComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    pub id: Option<i32>,
    pub components: Vec<ApiComponent>,
}

/// See <https://docs.discord.com/developers/components/reference#button>
#[discord_type]
pub struct ApiButtonComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for the button.
    pub id: Option<i32>,
    pub style: ButtonStyle,
    pub label: Option<String>,
    pub emoji: Option<ApiPartialEmoji>,
    pub custom_id: Option<String>,
    pub sku_id: Option<SkuId>,
    pub url: Option<String>,
    /// Whether the button is disabled.
    pub disabled: Option<bool>,
}

/// Button styles.
///
/// See <https://docs.discord.com/developers/components/reference#button-button-styles>
#[discord_enum(u8)]
pub enum ButtonStyle {
    /// The most important or recommended action in a group of options.
    Primary = 1,
    /// Alternative or supporting actions.
    Secondary = 2,
    /// Positive confirmation or completion actions.
    Success = 3,
    /// An action with irreversible consequences.
    Danger = 4,
    /// Navigates to a URL.
    Link = 5,
    /// Purchase.
    Premium = 6,
}

/// See <https://docs.discord.com/developers/components/reference#section>
#[discord_type]
pub struct ApiSectionComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    pub id: Option<i32>,
    pub components: Vec<ApiComponent>,
    pub accessory: Box<ApiComponent>,
}

/// See <https://docs.discord.com/developers/components/reference#string-select>
#[discord_type]
pub struct ApiStringSelectComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    pub id: Option<i32>,
    /// Custom identifier for the select menu, max 100 characters.
    pub custom_id: String,
    pub options: Vec<ApiStringSelectOption>,
    pub placeholder: Option<String>,
    pub min_values: Option<u8>,
    pub max_values: Option<u8>,
    /// Whether this select is required when used in a modal.
    pub required: Option<bool>,
    pub disabled: Option<bool>,
}

/// See <https://docs.discord.com/developers/components/reference#string-select-select-option-structure>
#[discord_type]
pub struct ApiStringSelectOption {
    pub label: String,
    pub value: String,
    pub description: Option<String>,
    pub emoji: Option<ApiPartialEmoji>,
    pub default: Option<bool>,
}

/// See <https://docs.discord.com/developers/components/reference#text-input>
#[discord_type]
pub struct ApiTextInputComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for the component.
    pub id: Option<i32>,
    /// Custom identifier for the text input, max 100 characters.
    pub custom_id: String,
    /// The text input style.
    pub style: TextInputStyle,
    /// Minimum input length, min 0, max 4000.
    pub min_length: Option<u16>,
    /// Maximum input length, min 1, max 4000.
    pub max_length: Option<u16>,
    /// Whether this component must be filled (defaults to `true`).
    pub required: Option<bool>,
    /// Pre-filled value for this component, max 4000 characters.
    pub value: Option<String>,
    /// Custom placeholder text if the input is empty, max 100 characters.
    pub placeholder: Option<String>,
}

#[discord_enum(u8)]
pub enum TextInputStyle {
    /// Single-line input
    Short = 1,
    /// Multi-line input
    Paragraph = 2,
}

#[discord_str_enum]
pub enum SelectDefaultValueType {
    User,
    Role,
    Channel,
}

/// See <https://docs.discord.com/developers/components/reference#user-select-select-default-value-structure>
#[discord_type]
pub struct ApiSelectDefaultValue {
    /// ID of a user, role, or channel.
    pub id: AnyId,
    /// Type of value that id represents.
    #[serde(rename = "type")]
    pub kind: SelectDefaultValueType,
}

/// See <https://docs.discord.com/developers/components/reference#mentionable-select>
#[discord_type]
pub struct ApiMentionableSelectComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for the component.
    pub id: Option<i32>,
    /// Custom identifier for the text input, max 100 characters.
    pub custom_id: String,
    /// Placeholder text displayed when no option is selected, max 150 characters.
    pub placeholder: Option<String>,
    /// Default values shown when the menu loads; count must respect `min_values`/`max_values`.
    pub default_values: Option<Vec<ApiSelectDefaultValue>>,
    /// Minimum number of items that can be chosen (defaults to 1); min 0, max 25.
    pub min_values: Option<u8>,
    /// Maximum number of items that can be chosen (defaults to 1); max 25.
    pub max_values: Option<u8>,
    /// Whether the mentionable select is required to answer in a modal (defaults to `true`).
    pub required: Option<bool>,
    /// Whether the select menu is disabled in a message (defaults to `false`).
    pub disabled: Option<bool>,
}

/// See <https://docs.discord.com/developers/components/reference#channel-select>
#[discord_type]
pub struct ApiChannelSelectComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for the component.
    pub id: Option<i32>,
    /// Custom identifier for the channel select, max 100 characters.
    pub custom_id: String,
    /// List of channel types to include in the channel select component.
    pub channel_types: Option<Vec<ChannelType>>,
    /// Placeholder text displayed when no option is selected, max 150 characters.
    pub placeholder: Option<String>,
    /// Default values shown when the menu loads; count must respect `min_values`/`max_values`.
    pub default_values: Option<Vec<ApiSelectDefaultValue>>,
    /// Minimum number of items that can be chosen (defaults to 1); min 0, max 25.
    pub min_values: Option<u8>,
    /// Maximum number of items that can be chosen (defaults to 1); max 25.
    pub max_values: Option<u8>,
    /// Whether the mentionable select is required to answer in a modal (defaults to `true`).
    pub required: Option<bool>,
    /// Whether the select menu is disabled in a message (defaults to `false`).
    pub disabled: Option<bool>,
}

/// See <https://docs.discord.com/developers/components/reference#role-select>
#[discord_type]
pub struct ApiRoleSelectComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for the component.
    pub id: Option<i32>,
    /// Custom identifier for the role select, max 100 characters.
    pub custom_id: String,
    /// Placeholder text displayed when no option is selected, max 150 characters.
    pub placeholder: Option<String>,
    /// Default values shown when the menu loads; count must respect `min_values`/`max_values`.
    pub default_values: Option<Vec<ApiSelectDefaultValue>>,
    /// Minimum number of items that can be chosen (defaults to 1); min 0, max 25.
    pub min_values: Option<u8>,
    /// Maximum number of items that can be chosen (defaults to 1); max 25.
    pub max_values: Option<u8>,
    /// Whether the mentionable select is required to answer in a modal (defaults to `true`).
    pub required: Option<bool>,
    /// Whether the select menu is disabled in a message (defaults to `false`).
    pub disabled: Option<bool>,
}

/// See <https://docs.discord.com/developers/components/reference#user-select>
#[discord_type]
pub struct ApiUserSelectComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for the component.
    pub id: Option<i32>,
    /// Custom identifier for the user select, max 100 characters.
    pub custom_id: String,
    /// Placeholder text displayed when no option is selected, max 150 characters.
    pub placeholder: Option<String>,
    /// Default values shown when the menu loads; count must respect `min_values`/`max_values`.
    pub default_values: Option<Vec<ApiSelectDefaultValue>>,
    /// Minimum number of items that can be chosen (defaults to 1); min 0, max 25.
    pub min_values: Option<u8>,
    /// Maximum number of items that can be chosen (defaults to 1); max 25.
    pub max_values: Option<u8>,
    /// Whether the mentionable select is required to answer in a modal (defaults to `true`).
    pub required: Option<bool>,
    /// Whether the select menu is disabled in a message (defaults to `false`).
    pub disabled: Option<bool>,
}

/// See <https://docs.discord.com/developers/components/reference#text-display>
#[discord_type]
pub struct ApiTextDisplayComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    pub id: Option<i32>,
    /// Markdown text to display.
    pub content: String,
}

/// See <https://docs.discord.com/developers/components/reference#thumbnail>
#[discord_type]
pub struct ApiThumbnailComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for the component.
    pub id: Option<i32>,
    /// The media for the thumbnail.
    pub media: ApiUnfurledMediaItem,
    /// Alt text for the media.
    pub description: Option<String>,
    /// Whether the thumbnail should be a spoiler (blurred out).
    pub spoiler: Option<bool>,
    /// A thumbnail size. Defaults to 0 (Large Responsive).
    pub size: Option<ThumbnailSize>,
}

/// See <https://docs.discord.com/developers/components/reference#thumbnail>
#[discord_enum(u8)]
pub enum ThumbnailSize {
    LargeResponsive = 0,
    Large = 1,
    MediumResponsive = 2,
    Medium = 3,
    Small = 4,
}

/// See <https://docs.discord.com/developers/components/reference#media-gallery>
#[discord_type]
pub struct ApiMediaGalleryComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for the component.
    pub id: Option<i32>,
    /// Items shown in the media gallery, up to 10.
    pub items: Vec<ApiMediaGalleryItem>,
}

/// See <https://docs.discord.com/developers/components/reference#media-gallery-media-gallery-item-structure>
#[discord_type]
pub struct ApiMediaGalleryItem {
    /// The media for the thumbnail.
    pub media: ApiUnfurledMediaItem,
    /// Alt text for the media.
    pub description: Option<String>,
    /// Whether the thumbnail should be a spoiler (blurred out).
    pub spoiler: Option<bool>,
}

/// See <https://docs.discord.com/developers/components/reference#file>
#[discord_type]
pub struct ApiFileComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for the component.
    pub id: Option<i32>,
    /// The file referenced via an `attachment://<filename>` URI.
    pub file: ApiUnfurledMediaItem,
    /// Whether the file should be blurred as a spoiler. Defaults to `false`.
    pub spoiler: Option<bool>,
    /// The file's name (read-only).
    pub name: Option<String>,
    /// The file's size in bytes (read-only).
    pub size: Option<u32>,
}

/// See <https://docs.discord.com/developers/components/reference#separator>
#[discord_type]
pub struct ApiSeparatorComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    pub id: Option<i32>,
    /// Whether extra vertical padding should be added.
    pub divider: Option<bool>,
    /// Spacing size around the separator.
    pub spacing: Option<SeparatorSpacingSize>,
}

#[discord_enum(u8)]
pub enum SeparatorSpacingSize {
    Small = 1,
    Large = 2,
}

/// See <https://docs.discord.com/developers/components/reference#container>
#[discord_type]
pub struct ApiContainerComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    pub id: Option<i32>,
    pub components: Vec<ApiComponent>,
    /// Accent color shown on the container.
    pub accent_color: Option<Option<u32>>,
    /// Whether the container is rendered as a spoiler.
    pub spoiler: Option<bool>,
}

/// See <https://docs.discord.com/developers/components/reference#label>
#[discord_type]
pub struct ApiLabelComponent {
    /// The type of component.
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for the component.
    pub id: Option<i32>,
    /// The label text.
    pub label: String,
    /// Optional description shown below the label.
    pub description: Option<String>,
    /// The wrapped component. See <https://docs.discord.com/developers/components/reference#label-label-child-components> for valid types.
    pub component: Box<ApiComponent>,
}

/// See <https://docs.discord.com/developers/components/reference#file-upload>
#[discord_type]
pub struct ApiFileUploadComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for the component.
    pub id: Option<i32>,
    /// Custom identifier for the file upload, max 100 characters.
    pub custom_id: String,
    /// Minimum number of items that must be uploaded (defaults to 1); min 0, max 10
    pub min_values: Option<u8>,
    /// Maximum number of items that can be uploaded (defaults to 1); max 10
    pub max_values: Option<u8>,
    /// Whether at least one file is needed to submit the modal (defaults to `true`).
    pub required: Option<bool>,
    /// Restricts which files can be picked. See <https://docs.discord.com/developers/reference#file-type-filtering> for valid types.
    pub file_types: Option<Vec<String>>,
}

/// See <https://docs.discord.com/developers/components/reference#radio-group>
#[discord_type]
pub struct ApiRadioGroupComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional id for the component.
    pub id: Option<i32>,
    /// Custom identifier for the radio group, max 100 characters.
    pub custom_id: String,
    /// List of options to display, between 2 and 10.
    pub options: Vec<ApiRadioGroupOption>,
    /// Whether a selection is required.
    pub required: Option<bool>,
}

/// See <https://docs.discord.com/developers/components/reference#radio-group-option-structure>
#[discord_type]
pub struct ApiRadioGroupOption {
    /// Dev-defined value tied to this option, max 100 characters.
    pub value: String,
    /// Label displayed to the user, max 100 characters.
    pub label: String,
    /// Optional description shown alongside the option, max 100 characters.
    pub description: Option<String>,
    /// Whether this option is selected by default.
    pub default: Option<bool>,
}

/// See <https://docs.discord.com/developers/components/reference#checkbox-group>
#[discord_type]
pub struct ApiCheckboxGroupComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for the component.
    pub id: Option<i32>,
    /// Custom identifier for the checkbox group, max 100 characters.
    pub custom_id: String,
    /// List of options to display, between 1 and 10.
    pub options: Vec<ApiCheckboxGroupOption>,
    /// Minimum number of items that must be selected, between 0 and 10.
    pub min_values: Option<u8>,
    /// Maximum number of items that can be selected, between 1 and 10.
    pub max_values: Option<u8>,
    /// Whether a selection is required within the group.
    pub required: Option<bool>,
}

/// See <https://docs.discord.com/developers/components/reference#checkbox-group-option-structure>
#[discord_type]
pub struct ApiCheckboxGroupOption {
    /// Developer-defined value for this option, up to 100 characters.
    pub value: String,
    /// Label displayed to the user, up to 100 characters.
    pub label: String,
    /// Optional description shown alongside the option, up to 100 characters.
    pub description: Option<String>,
    /// Whether this option is selected by default.
    pub default: Option<bool>,
}

/// See <https://docs.discord.com/developers/components/reference#checkbox>
#[discord_type]
pub struct ApiCheckboxComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for the component.
    pub id: Option<i32>,
    /// Custom identifier for the checkbox, max 100 characters.
    pub custom_id: String,
    /// Whether the checkbox should be checked by default.
    pub default: Option<bool>,
}

/// A Color Picker is an interactive component that allows users to choose a color in modals.
///
/// See <https://docs.discord.com/developers/components/reference#color-picker>
#[discord_type]
pub struct ApiColorPickerComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for component.
    pub id: Option<i32>,
    /// Developer-defined identifier for the input; 1-100 characters.
    pub custom_id: String,
    /// Whether a color is required to submit the modal (defaults to `true`).
    pub required: Option<bool>,
    /// Color that is pre-selected when the modal opens, from `0x000000` (`0`) to `0xFFFFFF` (`16777215`).
    pub default: Option<u32>,
}

/// A Collapsible is a top-level layout component that groups components into one or more items.
///
/// See <https://docs.discord.com/developers/components/reference#collapsible>
#[discord_type]
pub struct ApiCollapsibleComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for component.
    pub id: Option<i32>,
    /// 1 to 10 collapsible items.
    pub items: Vec<ApiCollapsibleItem>,
}

/// See <https://docs.discord.com/developers/components/reference#collapsible>
#[discord_type]
pub struct ApiCollapsibleItem {
    /// Text displayed for the item; 1-100 characters.
    pub label: String,
    /// Text displayed below the label; 1-100 characters.
    pub description: Option<String>,
    /// Whether the item is expanded when the message is first displayed (defaults to `false`).
    pub expanded: Option<bool>,
    /// Components shown when the item is expanded; at least 1.
    pub components: Vec<ApiComponent>,
}

/// An Overflow Menu is a layout component that displays as a button and,
/// when clicked, opens a menu of Menu Action Items.
///
/// See <https://docs.discord.com/developers/components/reference#overflow-menu>
#[discord_type]
pub struct ApiOverflowMenuComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for component.
    pub id: Option<i32>,
    /// 1 to 8 groups; max 8 Menu Action Items across all groups.
    pub groups: Vec<ApiOverflowMenuGroup>,
}

/// See <https://docs.discord.com/developers/components/reference#overflow-menu>
#[discord_type]
pub struct ApiOverflowMenuGroup {
    /// Header text displayed above the group; 1-80 characters.
    pub label: Option<String>,
    /// 1 to 8 Menu Action Items.
    pub components: Vec<ApiMenuActionItem>,
}

/// See <https://docs.discord.com/developers/components/reference#overflow-menu>
#[discord_type]
pub struct ApiMenuActionItem {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for component.
    pub id: Option<i32>,
    /// Developer-defined identifier for the item; 1-100 characters.
    pub custom_id: Option<String>,
    /// Text that appears on the item; 1-80 characters.
    pub label: String,
    /// A menu action item style (defaults to `1`).
    pub style: Option<MenuActionItemStyle>,
    /// Text that appears below the label; 1-100 characters.
    pub description: Option<String>,
    /// URL for link-style items; max 512 characters.
    pub url: Option<String>,
    /// The item's emoji.
    pub emoji: Option<ApiPartialEmoji>,
    /// Whether the item is disabled (defaults to `false`).
    pub disabled: Option<bool>,
}

/// Menu Action Item styles.
#[discord_enum(u8)]
pub enum MenuActionItemStyle {
    /// A standard action.
    Default = 1,
    /// An action with irreversible consequences.
    Danger = 2,
    /// Navigates to a URL.
    Link = 3,
}

/// See <https://docs.discord.com/developers/components/reference#unfurled-media-item>
#[discord_type]
pub struct ApiUnfurledMediaItem {
    /// Supports arbitrary urls and `attachment://<filename>` references.
    pub url: String,
    /// The proxied url of the media item.
    pub proxy_url: Option<String>,
    /// The height of the media item (if image or video).
    pub height: Option<u32>,
    /// The width of the media item (if image or video).
    pub width: Option<u32>,
    /// Thumbhash placeholder (if image or video).
    pub placeholder: Option<String>,
    /// Version of the placeholder (if image or video).
    pub placeholder_version: Option<u32>,
    /// The media type of the content.
    pub content_type: Option<String>,
    /// Unfurled media item flags combined as a bitfield.
    pub flags: Option<UnfurledMediaItemFlags>,
    /// The id of the uploaded attachment.
    pub attachment_id: Option<AttachmentId>,
}

discord_bitflags!(
    /// Flags for an unfurled media item.
    ///
    /// See <https://docs.discord.com/developers/components/reference#unfurled-media-item-unfurled-media-item-flags>
    pub struct UnfurledMediaItemFlags: u32 {
        /// This image is animated.
        const IS_ANIMATED = 1 << 0;
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_uses_type_for_deserialization() {
        let component: ApiComponent =
            ::serde_json::from_str(r#"{"type":14,"id":2,"divider":false,"spacing":1}"#).unwrap();

        assert_eq!(
            component,
            ApiComponent::Separator(ApiSeparatorComponent {
                kind: ComponentType::Separator,
                id: Some(2),
                divider: Some(false),
                spacing: Some(SeparatorSpacingSize::Small),
            })
        );
    }

    #[test]
    fn component_serializes_without_an_enum_tag() {
        let component = ApiComponent::Separator(ApiSeparatorComponent {
            kind: ComponentType::Separator,
            id: Some(2),
            divider: Some(false),
            spacing: Some(SeparatorSpacingSize::Small),
        });

        let value = ::serde_json::to_value(component).unwrap();
        assert_eq!(
            value,
            ::serde_json::json!({
                "type": 14,
                "id": 2,
                "divider": false,
                "spacing": 1,
            })
        );
    }

    #[test]
    fn new_components_round_trip() {
        let value = ::serde_json::json!([
            {
                "type": 24,
                "items": [{
                    "label": "Details",
                    "components": [{ "type": 10, "content": "More information" }]
                }]
            },
            {
                "type": 25,
                "groups": [{
                    "label": "Actions",
                    "components": [{
                        "type": 26,
                        "custom_id": "archive",
                        "label": "Archive",
                        "style": 2
                    }]
                }]
            },
            {
                "type": 28,
                "custom_id": "color",
                "default": 16777215
            }
        ]);
        let components: Vec<ApiComponent> =
            ::serde_json::from_value(value.clone()).expect("new component types should parse");

        assert_eq!(components.len(), 3);
        assert!(matches!(components[0], ApiComponent::Collapsible(_)));
        assert!(matches!(components[1], ApiComponent::OverflowMenu(_)));
        assert!(matches!(components[2], ApiComponent::ColorPicker(_)));
        assert_eq!(::serde_json::to_value(components).unwrap(), value);
    }

    #[test]
    fn component_preserves_unknown_type() {
        let value = ::serde_json::json!({"type": 99, "future": true});
        let component: ApiComponent =
            ::serde_json::from_value(value.clone()).expect("unknown components should be kept");

        assert_eq!(component, ApiComponent::Unknown(value));
        assert_eq!(
            ::serde_json::to_value(component).unwrap(),
            ::serde_json::json!({"type": 99, "future": true})
        );
    }
}
