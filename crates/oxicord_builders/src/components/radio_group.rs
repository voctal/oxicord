use std::ops::RangeBounds;

use oxicord_api_types::v10::components::{
    ApiRadioGroupComponent, ApiRadioGroupOption, ComponentType,
};

/// Builder for radio groups.
///
/// See <https://docs.discord.com/developers/components/reference#radio-group>
#[derive(Debug)]
pub struct RadioGroupBuilder {
    id: Option<i32>,
    custom_id: String,
    options: Vec<ApiRadioGroupOption>,
    required: Option<bool>,
}

impl RadioGroupBuilder {
    pub fn new(custom_id: impl Into<String>) -> Self {
        Self {
            id: None,
            custom_id: custom_id.into(),
            options: Vec::new(),
            required: None,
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

    /// Adds a configured option to the group.
    pub fn option(mut self, option: impl Into<ApiRadioGroupOption>) -> Self {
        self.options.push(option.into());
        self
    }

    /// Adds a configured option to the group.
    pub fn option_with<F>(
        mut self,
        value: impl Into<String>,
        label: impl Into<String>,
        f: F,
    ) -> Self
    where
        F: FnOnce(RadioGroupOptionBuilder) -> RadioGroupOptionBuilder,
    {
        self.options
            .push(f(RadioGroupOptionBuilder::new(value, label)).build());
        self
    }

    /// Sets the options, replacing any previously set.
    pub fn options<I, O>(mut self, options: I) -> Self
    where
        I: IntoIterator<Item = O>,
        O: Into<ApiRadioGroupOption>,
    {
        self.options = options.into_iter().map(Into::into).collect();
        self
    }

    /// Removes all options.
    pub fn clear_options(mut self) -> Self {
        self.options.clear();
        self
    }

    /// Replaces, removes, or inserts options in the specified range, like Vec::splice.
    pub fn splice_options<R, I, O>(mut self, range: R, replace_with: I) -> Self
    where
        R: RangeBounds<usize>,
        I: IntoIterator<Item = O>,
        O: Into<ApiRadioGroupOption>,
    {
        self.options
            .splice(range, replace_with.into_iter().map(Into::into));
        self
    }

    /// Sets whether a selection within the group is required.
    pub fn required(mut self, required: bool) -> Self {
        self.required = Some(required);
        self
    }

    /// Removes the `required` field.
    pub fn clear_required(mut self) -> Self {
        self.required = None;
        self
    }

    pub fn build(self) -> ApiRadioGroupComponent {
        ApiRadioGroupComponent {
            component_type: ComponentType::RadioGroup,
            id: self.id,
            custom_id: self.custom_id,
            options: self.options,
            required: self.required,
        }
    }
}

/// Builder for radio group options.
///
/// See <https://docs.discord.com/developers/components/reference#radio-group-option-structure>
#[derive(Debug)]
pub struct RadioGroupOptionBuilder {
    value: String,
    label: String,
    description: Option<String>,
    default: Option<bool>,
}

impl RadioGroupOptionBuilder {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            default: None,
        }
    }

    /// Sets the `value`.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    /// Sets the `label`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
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

    /// Sets the `default` property.
    pub fn default(mut self, default: bool) -> Self {
        self.default = Some(default);
        self
    }

    /// Removes the `default` field.
    pub fn clear_default(mut self) -> Self {
        self.default = None;
        self
    }

    pub fn build(self) -> ApiRadioGroupOption {
        ApiRadioGroupOption {
            value: self.value,
            label: self.label,
            description: self.description,
            default: self.default,
        }
    }
}

impl From<RadioGroupOptionBuilder> for ApiRadioGroupOption {
    fn from(builder: RadioGroupOptionBuilder) -> Self {
        builder.build()
    }
}
