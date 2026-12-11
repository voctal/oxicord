use oxicord_api_types::v10::components::{ApiTextDisplayComponent, ComponentType};

/// Builder for text displays.
///
/// See <https://docs.discord.com/developers/components/reference#text-display>
#[derive(Debug)]
pub struct TextDisplayBuilder {
    id: Option<i32>,
    content: String,
}

impl TextDisplayBuilder {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            id: None,
            content: content.into(),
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

    /// Sets the `content`.
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = content.into();
        self
    }

    pub fn build(self) -> ApiTextDisplayComponent {
        ApiTextDisplayComponent {
            component_type: ComponentType::TextDisplay,
            id: self.id,
            content: self.content,
        }
    }
}
