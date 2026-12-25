use oxicord_api_types::v10::components::{ApiComponent, ApiContainerComponent, ComponentType};

use crate::{
    ActionRowBuilder, CollapsibleBuilder, FileBuilder, MediaGalleryBuilder, SectionBuilder,
    SeparatorBuilder, TextDisplayBuilder,
};

/// Builder for containers.
///
/// See <https://docs.discord.com/developers/components/reference#container>
#[derive(Debug)]
pub struct ContainerBuilder {
    id: Option<i32>,
    components: Vec<ApiComponent>,
    accent_color: Option<u32>,
    spoiler: Option<bool>,
}

impl ContainerBuilder {
    pub fn new() -> Self {
        Self {
            id: None,
            components: Vec::new(),
            accent_color: None,
            spoiler: None,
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

    /// Adds a component to this container.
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
            /// Adds an action row component to this container.
            action_row_with(): ActionRowBuilder = ActionRowBuilder::new() => ActionRow;
            /// Adds a text display component to this container.
            text_display_with(content: impl Into<String>): TextDisplayBuilder = TextDisplayBuilder::new(content) => TextDisplay;
            /// Adds a section component to this container.
            section_with(accessory: impl Into<ApiComponent>): SectionBuilder = SectionBuilder::new(accessory) => Section;
            /// Adds a media gallery component to this container.
            media_gallery_with(): MediaGalleryBuilder = MediaGalleryBuilder::new() => MediaGallery;
            /// Adds a separator component to this container.
            separator_with(): SeparatorBuilder = SeparatorBuilder::new() => Separator;
            /// Adds a file component to this container.
            file_with(url: impl Into<String>): FileBuilder = FileBuilder::new(url) => File;
            /// Adds a collapsible component to this container.
            collapsible_with(): CollapsibleBuilder = CollapsibleBuilder::new() => Collapsible;
        }
    }

    /// Sets the `accent_color`.
    pub fn accent_color(mut self, color: u32) -> Self {
        self.accent_color = Some(color);
        self
    }

    /// Removes the `accent_color` field.
    pub fn clear_accent_color(mut self) -> Self {
        self.accent_color = None;
        self
    }

    /// Sets the `spoiler`.
    pub fn spoiler(mut self, spoiler: bool) -> Self {
        self.spoiler = Some(spoiler);
        self
    }

    /// Removes the `spoiler` field.
    pub fn clear_spoiler(mut self) -> Self {
        self.spoiler = None;
        self
    }

    /// Build the component.
    pub fn build(self) -> ApiContainerComponent {
        ApiContainerComponent {
            kind: ComponentType::Container,
            id: self.id,
            accent_color: if self.accent_color.is_none() {
                None
            } else {
                Some(self.accent_color) // Some(Some(_))
            },
            components: self.components,
            spoiler: self.spoiler,
        }
    }
}

impl From<ContainerBuilder> for Vec<ApiComponent> {
    fn from(builder: ContainerBuilder) -> Self {
        vec![ApiComponent::Container(builder.build())]
    }
}
