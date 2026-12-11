use oxicord_api_types::v10::components::{ApiCheckboxComponent, ComponentType};

/// Builder for checkboxes.
///
/// See <https://docs.discord.com/developers/components/reference#checkbox>
#[derive(Debug)]
pub struct CheckboxBuilder {
    id: Option<i32>,
    custom_id: String,
    default: Option<bool>,
}

impl CheckboxBuilder {
    pub fn new(custom_id: impl Into<String>) -> Self {
        Self {
            id: None,
            custom_id: custom_id.into(),
            default: None,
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

    /// Sets whether the checkbox is checked by default.
    pub fn default(mut self, default: bool) -> Self {
        self.default = Some(default);
        self
    }

    /// Removes the `default` field.
    pub fn clear_default(mut self) -> Self {
        self.default = None;
        self
    }

    pub fn build(self) -> ApiCheckboxComponent {
        ApiCheckboxComponent {
            component_type: ComponentType::Checkbox,
            id: self.id,
            custom_id: self.custom_id,
            default: self.default,
        }
    }
}
