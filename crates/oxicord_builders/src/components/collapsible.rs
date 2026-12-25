use oxicord_api_types::v10::components::{
    ApiCollapsibleComponent, ApiCollapsibleItem, ApiComponent, ComponentType,
};

use crate::{
    ActionRowBuilder, FileBuilder, MediaGalleryBuilder, SectionBuilder, SeparatorBuilder,
    TextDisplayBuilder,
};

/// Builder for collapsibles.
///
/// See <https://docs.discord.com/developers/components/reference#collapsible>
#[derive(Debug)]
pub struct CollapsibleBuilder {
    id: Option<i32>,
    items: Vec<ApiCollapsibleItem>,
}

impl CollapsibleBuilder {
    pub fn new() -> Self {
        Self {
            id: None,
            items: Vec::new(),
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

    /// Adds an item to this collapsible.
    pub fn item(mut self, item: impl Into<ApiCollapsibleItem>) -> Self {
        self.items.push(item.into());
        self
    }

    /// Adds a configured item to this collapsible.
    pub fn item_with<F>(mut self, label: impl Into<String>, f: F) -> Self
    where
        F: FnOnce(CollapsibleItemBuilder) -> CollapsibleItemBuilder,
    {
        self.items
            .push(f(CollapsibleItemBuilder::new(label)).build());
        self
    }

    /// Replaces the items in this collapsible.
    pub fn items<I, T>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<ApiCollapsibleItem>,
    {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }

    /// Removes all items.
    pub fn clear_items(mut self) -> Self {
        self.items.clear();
        self
    }

    /// Builds the component.
    pub fn build(self) -> ApiCollapsibleComponent {
        ApiCollapsibleComponent {
            kind: ComponentType::Collapsible,
            id: self.id,
            items: self.items,
        }
    }
}

/// Builder for collapsible items.
#[derive(Debug)]
pub struct CollapsibleItemBuilder {
    label: String,
    description: Option<String>,
    expanded: Option<bool>,
    components: Vec<ApiComponent>,
}

impl CollapsibleItemBuilder {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            description: None,
            expanded: None,
            components: Vec::new(),
        }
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

    /// Sets whether the item is expanded initially.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Removes the `expanded` field.
    pub fn clear_expanded(mut self) -> Self {
        self.expanded = None;
        self
    }

    /// Sets the components shown when the item is expanded.
    pub fn components(mut self, components: Vec<impl Into<ApiComponent>>) -> Self {
        self.components = components.into_iter().map(Into::into).collect();
        self
    }

    /// Clears the components.
    pub fn clear_components(mut self) -> Self {
        self.components.clear();
        self
    }

    /// Adds a component to this item.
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
            /// Adds an action row component to this item.
            action_row_with(): ActionRowBuilder = ActionRowBuilder::new() => ActionRow;
            /// Adds a section component to this item.
            section_with(accessory: impl Into<ApiComponent>): SectionBuilder = SectionBuilder::new(accessory) => Section;
            /// Adds a text display component to this item.
            text_display_with(content: impl Into<String>): TextDisplayBuilder = TextDisplayBuilder::new(content) => TextDisplay;
            /// Adds a media gallery component to this item.
            media_gallery_with(): MediaGalleryBuilder = MediaGalleryBuilder::new() => MediaGallery;
            /// Adds a file component to this item.
            file_with(url: impl Into<String>): FileBuilder = FileBuilder::new(url) => File;
            /// Adds a separator component to this item.
            separator_with(): SeparatorBuilder = SeparatorBuilder::new() => Separator;
        }
    }

    /// Builds the item.
    pub fn build(self) -> ApiCollapsibleItem {
        ApiCollapsibleItem {
            label: self.label,
            description: self.description,
            expanded: self.expanded,
            components: self.components,
        }
    }
}

impl From<CollapsibleItemBuilder> for ApiCollapsibleItem {
    fn from(builder: CollapsibleItemBuilder) -> Self {
        builder.build()
    }
}
