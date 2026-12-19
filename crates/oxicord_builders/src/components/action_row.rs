use oxicord_api_types::v10::components::{ApiActionRowComponent, ApiComponent, ComponentType};

use crate::{
    ButtonBuilder, ChannelSelectBuilder, MentionableSelectBuilder, OverflowMenuBuilder,
    RoleSelectBuilder, StringSelectBuilder, UserSelectBuilder,
};

/// Builder for action rows.
#[derive(Debug)]
pub struct ActionRowBuilder {
    id: Option<i32>,
    components: Vec<ApiComponent>,
}

impl ActionRowBuilder {
    pub fn new() -> Self {
        Self {
            id: None,
            components: Vec::new(),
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

    /// Adds a component to this action row.
    pub fn component(mut self, component: impl Into<ApiComponent>) -> Self {
        self.components.push(component.into());
        self
    }

    impl_component_builder_methods! {
        add components {
            /// Adds a button component to this action row.
            button_with(): ButtonBuilder = ButtonBuilder::new() => Button;
            /// Adds a string select component to this action row.
            string_select_with(custom_id: String): StringSelectBuilder = StringSelectBuilder::new(custom_id) => StringSelect;
            /// Adds a user select component to this action row.
            user_select_with(custom_id: String): UserSelectBuilder = UserSelectBuilder::new(custom_id) => UserSelect;
            /// Adds a role select component to this action row.
            role_select_with(custom_id: String): RoleSelectBuilder = RoleSelectBuilder::new(custom_id) => RoleSelect;
            /// Adds a mentionable select component to this action row.
            mentionable_select_with(custom_id: String): MentionableSelectBuilder = MentionableSelectBuilder::new(custom_id) => MentionableSelect;
            /// Adds a channel select component to this action row.
            channel_select_with(custom_id: String): ChannelSelectBuilder = ChannelSelectBuilder::new(custom_id) => ChannelSelect;
            /// Adds an overflow menu component to this action row.
            overflow_menu_with(): OverflowMenuBuilder = OverflowMenuBuilder::new() => OverflowMenu;
        }
    }

    /// Build the component.
    pub fn build(self) -> ApiActionRowComponent {
        ApiActionRowComponent {
            kind: ComponentType::ActionRow,
            id: self.id,
            components: self.components,
        }
    }
}
