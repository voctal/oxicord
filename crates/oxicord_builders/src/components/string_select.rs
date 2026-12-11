use std::ops::RangeBounds;

use oxicord_api_types::v10::{
    components::{ApiStringSelectComponent, ApiStringSelectOption, ComponentType},
    emoji::ApiMessageComponentEmoji,
};
use oxicord_snowflake::EmojiId;

/// Builder for string selects.
///
/// See <https://docs.discord.com/developers/components/reference#string-select>
#[derive(Debug)]
pub struct StringSelectBuilder {
    id: Option<i32>,
    custom_id: String,
    options: Vec<ApiStringSelectOption>,
    placeholder: Option<String>,
    min_values: Option<u8>,
    max_values: Option<u8>,
    required: Option<bool>,
    disabled: Option<bool>,
}

impl StringSelectBuilder {
    pub fn new(custom_id: impl Into<String>) -> Self {
        Self {
            id: None,
            custom_id: custom_id.into(),
            options: Vec::new(),
            placeholder: None,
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

    /// Adds a single option to the select.
    pub fn option(mut self, option: impl Into<ApiStringSelectOption>) -> Self {
        self.options.push(option.into());
        self
    }

    /// Adds a configured option to the select.
    pub fn option_with<F>(
        mut self,
        label: impl Into<String>,
        value: impl Into<String>,
        f: F,
    ) -> Self
    where
        F: FnOnce(StringSelectOptionBuilder) -> StringSelectOptionBuilder,
    {
        self.options
            .push(f(StringSelectOptionBuilder::new(label, value)).build());
        self
    }

    /// Sets the options, replacing any previously set.
    pub fn options<I, O>(mut self, options: I) -> Self
    where
        I: IntoIterator<Item = O>,
        O: Into<ApiStringSelectOption>,
    {
        self.options = options.into_iter().map(Into::into).collect();
        self
    }

    /// Replaces, removes, or inserts options in the specified range, like Vec::splice.
    pub fn splice_options<R, I, O>(mut self, range: R, replace_with: I) -> Self
    where
        R: RangeBounds<usize>,
        I: IntoIterator<Item = O>,
        O: Into<ApiStringSelectOption>,
    {
        self.options
            .splice(range, replace_with.into_iter().map(Into::into));
        self
    }

    /// Removes all options.
    pub fn clear_options(mut self) -> Self {
        self.options.clear();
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

    /// Sets the `min_values`.
    pub fn min_values(mut self, min: u8) -> Self {
        self.min_values = Some(min);
        self
    }

    /// Removes the `min_values` field.
    pub fn clear_min_values(mut self) -> Self {
        self.min_values = None;
        self
    }

    /// Sets the `max_values`.
    pub fn max_values(mut self, max: u8) -> Self {
        self.max_values = Some(max);
        self
    }

    /// Removes the `max_values` field.
    pub fn clear_max_values(mut self) -> Self {
        self.max_values = None;
        self
    }

    /// Sets whether a selection is required when the select is used in a modal.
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
    pub fn build(self) -> ApiStringSelectComponent {
        ApiStringSelectComponent {
            component_type: ComponentType::StringSelect,
            id: self.id,
            custom_id: self.custom_id,
            options: self.options,
            placeholder: self.placeholder,
            min_values: self.min_values,
            max_values: self.max_values,
            required: self.required,
            disabled: self.disabled,
        }
    }
}

/// Builder for string select options.
///
/// See <https://docs.discord.com/developers/components/reference#string-select>
#[derive(Debug)]
pub struct StringSelectOptionBuilder {
    label: String,
    value: String,
    description: Option<String>,
    emoji: Option<ApiMessageComponentEmoji>,
    default: Option<bool>,
}

impl StringSelectOptionBuilder {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            description: None,
            emoji: None,
            default: None,
        }
    }

    /// Sets the `label`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Sets the `value`.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    /// Sets the `description`.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Removes the `description` field.
    pub fn clear_description(mut self) -> Self {
        self.description = None;
        self
    }

    /// Sets the `emoji`.
    ///
    /// Helpers:
    /// - [`Self::unicode_emoji`]
    /// - [`Self::custom_emoji`]
    pub fn emoji(mut self, emoji: ApiMessageComponentEmoji) -> Self {
        self.emoji = Some(emoji);
        self
    }

    /// Removes the `emoji` field.
    pub fn clear_emoji(mut self) -> Self {
        self.emoji = None;
        self
    }

    /// Sets the `emoji` as an unicode emoji.
    pub fn unicode_emoji(mut self, name: impl Into<String>) -> Self {
        self.emoji = Some(ApiMessageComponentEmoji {
            id: None,
            name: Some(name.into()),
            animated: None,
        });
        self
    }

    /// Sets the `emoji` as a custom emoji.
    pub fn custom_emoji(mut self, id: EmojiId) -> Self {
        self.emoji = Some(ApiMessageComponentEmoji {
            id: Some(id),
            name: None,
            animated: None,
        });
        self
    }

    /// Sets the `default`.
    pub fn default(mut self, default: bool) -> Self {
        self.default = Some(default);
        self
    }

    /// Removes the `default` field.
    pub fn clear_default(mut self) -> Self {
        self.default = None;
        self
    }

    /// Build the component.
    pub fn build(self) -> ApiStringSelectOption {
        ApiStringSelectOption {
            label: self.label,
            value: self.value,
            description: self.description,
            emoji: self.emoji,
            default: self.default,
        }
    }
}

impl From<StringSelectOptionBuilder> for ApiStringSelectOption {
    fn from(builder: StringSelectOptionBuilder) -> Self {
        builder.build()
    }
}
