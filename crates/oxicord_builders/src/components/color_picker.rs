use oxicord_api_types::v10::components::{ApiColorPickerComponent, ComponentType};

/// Builder for color pickers.
///
/// See <https://docs.discord.com/developers/components/reference#color-picker>
#[derive(Debug)]
pub struct ColorPickerBuilder {
    id: Option<i32>,
    custom_id: String,
    required: Option<bool>,
    default: Option<u32>,
}

impl ColorPickerBuilder {
    pub fn new(custom_id: impl Into<String>) -> Self {
        Self {
            id: None,
            custom_id: custom_id.into(),
            required: None,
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

    /// Sets whether a color is required.
    pub fn required(mut self, required: bool) -> Self {
        self.required = Some(required);
        self
    }

    /// Removes the `required` field.
    pub fn clear_required(mut self) -> Self {
        self.required = None;
        self
    }

    /// Sets the pre-selected RGB color.
    pub fn default(mut self, color: u32) -> Self {
        self.default = Some(color);
        self
    }

    /// Removes the `default` field.
    pub fn clear_default(mut self) -> Self {
        self.default = None;
        self
    }

    /// Builds the component.
    pub fn build(self) -> ApiColorPickerComponent {
        ApiColorPickerComponent {
            kind: ComponentType::ColorPicker,
            id: self.id,
            custom_id: self.custom_id,
            required: self.required,
            default: self.default,
        }
    }
}
