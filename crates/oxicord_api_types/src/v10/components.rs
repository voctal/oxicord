use oxicord_macros::{discord_bitflags, discord_enum, discord_str_enum, discord_type};
use oxicord_snowflake::{AnyId, AttachmentId, SkuId};

use crate::v10::{channel::ChannelType, emoji::ApiMessageComponentEmoji};

/// <https://discord.com/developers/docs/components/reference#component-object-component-types>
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
}

/// An enum of all components.
///
/// TODO: less memory usage if possible
#[derive(Debug, Clone, PartialEq, ::serde::Serialize)]
#[serde(untagged)]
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
    Unknown(::serde_json::Value),
}

impl<'de> ::serde::Deserialize<'de> for ApiComponent {
    fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(::serde::Deserialize)]
        struct ComponentTag {
            #[serde(rename = "type")]
            kind: ComponentType,
        }

        let value = <::serde_json::Value as ::serde::Deserialize>::deserialize(deserializer)?;
        let tag: ComponentTag = ::serde_json::from_value(value.clone())
            .map_err(<D::Error as ::serde::de::Error>::custom)?;

        let component = match tag.kind {
            ComponentType::ActionRow => ::serde_json::from_value(value).map(Self::ActionRow),
            ComponentType::Button => ::serde_json::from_value(value).map(Self::Button),
            ComponentType::ChannelSelect => {
                ::serde_json::from_value(value).map(Self::ChannelSelect)
            }
            ComponentType::MentionableSelect => {
                ::serde_json::from_value(value).map(Self::MentionableSelect)
            }
            ComponentType::RoleSelect => ::serde_json::from_value(value).map(Self::RoleSelect),
            ComponentType::StringSelect => ::serde_json::from_value(value).map(Self::StringSelect),
            ComponentType::UserSelect => ::serde_json::from_value(value).map(Self::UserSelect),
            ComponentType::TextInput => ::serde_json::from_value(value).map(Self::TextInput),
            ComponentType::TextDisplay => ::serde_json::from_value(value).map(Self::TextDisplay),
            ComponentType::Thumbnail => ::serde_json::from_value(value).map(Self::Thumbnail),
            ComponentType::MediaGallery => ::serde_json::from_value(value).map(Self::MediaGallery),
            ComponentType::File => ::serde_json::from_value(value).map(Self::File),
            ComponentType::Separator => ::serde_json::from_value(value).map(Self::Separator),
            ComponentType::Container => ::serde_json::from_value(value).map(Self::Container),
            ComponentType::Label => ::serde_json::from_value(value).map(Self::Label),
            ComponentType::FileUpload => ::serde_json::from_value(value).map(Self::FileUpload),
            ComponentType::RadioGroup => ::serde_json::from_value(value).map(Self::RadioGroup),
            ComponentType::CheckboxGroup => {
                ::serde_json::from_value(value).map(Self::CheckboxGroup)
            }
            ComponentType::Checkbox => ::serde_json::from_value(value).map(Self::Checkbox),
            ComponentType::Section => ::serde_json::from_value(value).map(Self::Section),
            ComponentType::Unknown(_) => return Ok(Self::Unknown(value)),
        };
        component.map_err(<D::Error as ::serde::de::Error>::custom)
    }
}

macro_rules! impl_from_component {
    ($component:ty, $variant:ident) => {
        impl From<$component> for ApiComponent {
            fn from(component: $component) -> Self {
                Self::$variant(component)
            }
        }
    };
}

impl_from_component!(ApiActionRowComponent, ActionRow);
impl_from_component!(ApiButtonComponent, Button);
impl_from_component!(ApiChannelSelectComponent, ChannelSelect);
impl_from_component!(ApiMentionableSelectComponent, MentionableSelect);
impl_from_component!(ApiRoleSelectComponent, RoleSelect);
impl_from_component!(ApiStringSelectComponent, StringSelect);
impl_from_component!(ApiUserSelectComponent, UserSelect);
impl_from_component!(ApiTextInputComponent, TextInput);
impl_from_component!(ApiTextDisplayComponent, TextDisplay);
impl_from_component!(ApiThumbnailComponent, Thumbnail);
impl_from_component!(ApiMediaGalleryComponent, MediaGallery);
impl_from_component!(ApiFileComponent, File);
impl_from_component!(ApiSeparatorComponent, Separator);
impl_from_component!(ApiContainerComponent, Container);
impl_from_component!(ApiLabelComponent, Label);
impl_from_component!(ApiFileUploadComponent, FileUpload);
impl_from_component!(ApiRadioGroupComponent, RadioGroup);
impl_from_component!(ApiCheckboxGroupComponent, CheckboxGroup);
impl_from_component!(ApiCheckboxComponent, Checkbox);
impl_from_component!(ApiSectionComponent, Section);

/// <https://discord.com/developers/docs/components/reference#action-row>
#[discord_type]
pub struct ApiActionRowComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    pub id: Option<i32>,
    pub components: Vec<ApiComponent>,
}

/// <https://discord.com/developers/docs/components/reference#button>
#[discord_type]
pub struct ApiButtonComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for the button.
    pub id: Option<i32>,
    pub style: ButtonStyle,
    pub label: Option<String>,
    pub emoji: Option<ApiMessageComponentEmoji>,
    pub custom_id: Option<String>,
    pub sku_id: Option<SkuId>,
    pub url: Option<String>,
    /// Whether the button is disabled.
    pub disabled: Option<bool>,
}

/// Button styles.
///
/// <https://docs.discord.com/developers/components/reference#button-button-styles>
#[discord_enum(u8)]
#[derive(Hash)]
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

/// <https://discord.com/developers/docs/components/reference#section>
#[discord_type]
pub struct ApiSectionComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    pub id: Option<i32>,
    pub components: Vec<ApiComponent>,
    pub accessory: Box<ApiComponent>,
}

/// <https://discord.com/developers/docs/components/reference#string-select>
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

/// <https://docs.discord.com/developers/components/reference#string-select-select-option-structure>
#[discord_type]
pub struct ApiStringSelectOption {
    pub label: String,
    pub value: String,
    pub description: Option<String>,
    pub emoji: Option<ApiMessageComponentEmoji>,
    pub default: Option<bool>,
}

/// <https://discord.com/developers/docs/components/reference#text-input>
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

/// <https://docs.discord.com/developers/components/reference#user-select-select-default-value-structure>
#[discord_type]
pub struct ApiSelectDefaultValue {
    /// ID of a user, role, or channel.
    pub id: AnyId,
    /// Type of value that id represents.
    #[serde(rename = "type")]
    pub id_type: SelectDefaultValueType,
}

/// <https://docs.discord.com/developers/components/reference#mentionable-select>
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

/// <https://docs.discord.com/developers/components/reference#channel-select>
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

/// <https://docs.discord.com/developers/components/reference#role-select>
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

/// <https://docs.discord.com/developers/interactions/receiving-and-responding#interaction-response-object-modal>
#[discord_type]
pub struct ApiModalInteractionResponseCallbackData {
    /// Developer-defined identifier for the modal, 1-100 characters.
    pub custom_id: String,
    /// Title of the popup modal, max 45 characters.
    pub title: String,
    /// Between 1 and 5 (inclusive) components that make up the modal.
    pub components: Vec<ApiComponent>,
}

/// <https://docs.discord.com/developers/components/reference#user-select>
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

/// <https://discord.com/developers/docs/components/reference#text-display>
#[discord_type]
pub struct ApiTextDisplayComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    pub id: Option<i32>,
    /// Markdown text to display.
    pub content: String,
}

/// <https://discord.com/developers/docs/components/reference#thumbnail>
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
}

/// <https://docs.discord.com/developers/components/reference#media-gallery>
#[discord_type]
pub struct ApiMediaGalleryComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// Optional identifier for the component.
    pub id: Option<i32>,
    /// Items shown in the media gallery, up to 10.
    pub items: Vec<ApiMediaGalleryItem>,
}

///  <https://docs.discord.com/developers/components/reference#media-gallery-media-gallery-item-structure>
#[discord_type]
pub struct ApiMediaGalleryItem {
    /// The media for the thumbnail.
    pub media: ApiUnfurledMediaItem,
    /// Alt text for the media.
    pub description: Option<String>,
    /// Whether the thumbnail should be a spoiler (blurred out).
    pub spoiler: Option<bool>,
}

/// <https://docs.discord.com/developers/components/reference#file>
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

/// <https://discord.com/developers/docs/components/reference#separator>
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

/// <https://discord.com/developers/docs/components/reference#container>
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

/// <https://docs.discord.com/developers/components/reference#label>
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

/// <https://docs.discord.com/developers/components/reference#file-upload>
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

/// <https://docs.discord.com/developers/components/reference#radio-group>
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

/// <https://docs.discord.com/developers/components/reference#radio-group-option-structure>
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

/// <https://docs.discord.com/developers/components/reference#checkbox-group>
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

/// <https://docs.discord.com/developers/components/reference#checkbox-group-option-structure>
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

/// <https://docs.discord.com/developers/components/reference#checkbox>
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

/// <https://discord.com/developers/docs/components/reference#unfurled-media-item>
#[discord_type]
pub struct ApiUnfurledMediaItem {
    /// Supports arbitrary urls and `attachment://<filename>` references.
    pub url: String,
    /// The proxied url of the media item.
    #[serde(default)]
    pub proxy_url: Option<String>,
    /// The height of the media item (if image or video).
    #[serde(default)]
    pub height: Option<u32>,
    /// The width of the media item (if image or video).
    #[serde(default)]
    pub width: Option<u32>,
    /// Thumbhash placeholder (if image or video).
    #[serde(default)]
    pub placeholder: Option<String>,
    /// Version of the placeholder (if image or video).
    #[serde(default)]
    pub placeholder_version: Option<u32>,
    /// The media type of the content.
    #[serde(default)]
    pub content_type: Option<String>,
    /// Unfurled media item flags combined as a bitfield.
    #[serde(default)]
    pub flags: Option<UnfurledMediaItemFlags>,
    /// The id of the uploaded attachment.
    #[serde(default)]
    pub attachment_id: Option<AttachmentId>,
}

discord_bitflags!(
    /// Flags for an unfurled media item.
    ///
    /// <https://docs.discord.com/developers/components/reference#unfurled-media-item-unfurled-media-item-flags>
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
