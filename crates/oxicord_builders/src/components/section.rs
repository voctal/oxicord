use oxicord_api_types::v10::components::{ApiComponent, ApiSectionComponent, ComponentType};

use crate::{ButtonBuilder, OverflowMenuBuilder, TextDisplayBuilder, ThumbnailBuilder};

/// Builder for sections.
///
/// See <https://docs.discord.com/developers/components/reference#section>
#[derive(Debug)]
pub struct SectionBuilder {
    id: Option<i32>,
    components: Vec<ApiComponent>,
    accessory: Box<ApiComponent>,
}

impl SectionBuilder {
    pub fn new(accessory: impl Into<ApiComponent>) -> Self {
        Self {
            id: None,
            components: Vec::new(),
            accessory: Box::new(accessory.into()),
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

    /// Sets the `components`.
    pub fn components(mut self, components: Vec<impl Into<ApiComponent>>) -> Self {
        self.components = components.into_iter().map(Into::into).collect();
        self
    }

    /// Clears the `components`.
    pub fn clear_components(mut self) -> Self {
        self.components.clear();
        self
    }

    /// Adds a component to this section.
    pub fn component(mut self, component: impl Into<ApiComponent>) -> Self {
        self.components.push(component.into());
        self
    }

    /// Adds a text display component with only its content.
    ///
    /// Use [`text_display_with`](Self::text_display_with) to set its other fields.
    pub fn text_display(self, content: impl Into<String>) -> Self {
        self.component(TextDisplayBuilder::new(content))
    }

    impl_component_builder_methods! {
        add components {
            /// Adds a text display component to this section.
            text_display_with(content: impl Into<String>): TextDisplayBuilder = TextDisplayBuilder::new(content) => TextDisplay;
        }
    }

    /// Sets the `accessory`.
    pub fn accessory(mut self, accessory: impl Into<ApiComponent>) -> Self {
        self.accessory = Box::new(accessory.into());
        self
    }

    impl_component_builder_methods! {
        set accessory {
            /// Sets a button component as the accessory of this section.
            button_accessory_with(): ButtonBuilder = ButtonBuilder::new() => Button;
            /// Sets a thumbnail component as the accessory of this section.
            thumbnail_accessory_with(url: impl Into<String>): ThumbnailBuilder = ThumbnailBuilder::new(url) => Thumbnail;
            /// Sets an overflow menu component as the accessory of this section.
            overflow_menu_accessory_with(): OverflowMenuBuilder = OverflowMenuBuilder::new() => OverflowMenu;
        }
    }

    /// Build the component.
    pub fn build(self) -> ApiSectionComponent {
        ApiSectionComponent {
            kind: ComponentType::Section,
            id: self.id,
            components: self.components,
            accessory: self.accessory,
        }
    }
}
