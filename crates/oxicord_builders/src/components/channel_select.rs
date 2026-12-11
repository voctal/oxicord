use std::ops::RangeBounds;

use oxicord_api_types::v10::{
    channel::ChannelType,
    components::{
        ApiChannelSelectComponent, ApiSelectDefaultValue, ComponentType, SelectDefaultValueType,
    },
};
use oxicord_snowflake::ChannelId;

/// Builder for channel selects.
///
/// See <https://docs.discord.com/developers/components/reference#channel-select>
#[derive(Debug)]
pub struct ChannelSelectBuilder {
    id: Option<i32>,
    custom_id: String,
    channel_types: Option<Vec<ChannelType>>,
    placeholder: Option<String>,
    default_values: Option<Vec<ChannelId>>,
    min_values: Option<u8>,
    max_values: Option<u8>,
    required: Option<bool>,
    disabled: Option<bool>,
}

impl ChannelSelectBuilder {
    pub fn new(custom_id: impl Into<String>) -> Self {
        Self {
            id: None,
            custom_id: custom_id.into(),
            channel_types: None,
            placeholder: None,
            default_values: None,
            min_values: None,
            max_values: None,
            required: None,
            disabled: None,
        }
    }

    /// Sets the `id`.
    pub fn id(mut self, id: i32) -> Self {
        self.id = Some(id);
        self
    }

    /// Removes the `id` field.
    pub fn clear_id(mut self) -> Self {
        self.id = None;
        self
    }

    /// Sets the `custom_id`.
    pub fn custom_id(mut self, custom_id: impl Into<String>) -> Self {
        self.custom_id = custom_id.into();
        self
    }

    /// Sets the `channel_types`.
    pub fn channel_types(mut self, channel_types: impl Into<Vec<ChannelType>>) -> Self {
        self.channel_types = Some(channel_types.into());
        self
    }

    /// Removes the `channel_types` field.
    pub fn clear_channel_types(mut self) -> Self {
        self.channel_types = None;
        self
    }

    /// Sets the `placeholder`.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Removes the `placeholder` field.
    pub fn clear_placeholder(mut self) -> Self {
        self.placeholder = None;
        self
    }

    /// Adds a single default value.
    pub fn default_channel(mut self, id: ChannelId) -> Self {
        self.default_values.get_or_insert_with(Vec::new).push(id);
        self
    }

    /// Sets the default values, replacing any previously set.
    pub fn default_channels<I, V>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = V>,
        V: Into<ChannelId>,
    {
        self.default_values = Some(values.into_iter().map(Into::into).collect());
        self
    }

    /// Removes all default values.
    pub fn clear_default_channels(mut self) -> Self {
        self.default_values = None;
        self
    }

    /// Replaces, removes, or inserts default values in the specified range, like Vec::splice.
    pub fn splice_default_channels<R, I, V>(mut self, range: R, replace_with: I) -> Self
    where
        R: RangeBounds<usize>,
        I: IntoIterator<Item = V>,
        V: Into<ChannelId>,
    {
        self.default_values
            .get_or_insert_with(Vec::new)
            .splice(range, replace_with.into_iter().map(Into::into));
        self
    }

    /// Sets the `min_values`.
    pub fn min_values(mut self, min_values: u8) -> Self {
        self.min_values = Some(min_values);
        self
    }

    /// Removes the `min_values` field.
    pub fn clear_min_values(mut self) -> Self {
        self.min_values = None;
        self
    }

    /// Sets the `max_values`.
    pub fn max_values(mut self, max_values: u8) -> Self {
        self.max_values = Some(max_values);
        self
    }

    /// Removes the `max_values` field.
    pub fn clear_max_values(mut self) -> Self {
        self.max_values = None;
        self
    }

    /// Sets the `required`.
    pub fn required(mut self, required: bool) -> Self {
        self.required = Some(required);
        self
    }

    /// Removes the `required` field.
    pub fn clear_required(mut self) -> Self {
        self.required = None;
        self
    }

    /// Sets the `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Removes the `disabled` field.
    pub fn clear_disabled(mut self) -> Self {
        self.disabled = None;
        self
    }

    /// Build the component.
    pub fn build(self) -> ApiChannelSelectComponent {
        ApiChannelSelectComponent {
            component_type: ComponentType::ChannelSelect,
            id: self.id,
            custom_id: self.custom_id,
            channel_types: self.channel_types,
            placeholder: self.placeholder,
            default_values: self.default_values.map(|v| {
                v.into_iter()
                    .map(|id| ApiSelectDefaultValue {
                        id: id.cast(),
                        id_type: SelectDefaultValueType::Channel,
                    })
                    .collect()
            }),
            min_values: self.min_values,
            max_values: self.max_values,
            required: self.required,
            disabled: self.disabled,
        }
    }
}
