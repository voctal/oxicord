use oxicord_api_types::v10::{
    components::{
        ApiMenuActionItem, ApiOverflowMenuComponent, ApiOverflowMenuGroup, ComponentType,
        MenuActionItemStyle,
    },
    emoji::ApiPartialEmoji,
};
use oxicord_snowflake::EmojiId;

/// Builder for overflow menus.
///
/// See <https://docs.discord.com/developers/components/reference#overflow-menu>
#[derive(Debug)]
pub struct OverflowMenuBuilder {
    id: Option<i32>,
    groups: Vec<ApiOverflowMenuGroup>,
}

impl OverflowMenuBuilder {
    pub fn new() -> Self {
        Self {
            id: None,
            groups: Vec::new(),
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

    /// Adds a group to this menu.
    pub fn group(mut self, group: impl Into<ApiOverflowMenuGroup>) -> Self {
        self.groups.push(group.into());
        self
    }

    /// Adds a configured group to this menu.
    pub fn group_with<F>(mut self, f: F) -> Self
    where
        F: FnOnce(OverflowMenuGroupBuilder) -> OverflowMenuGroupBuilder,
    {
        self.groups.push(f(OverflowMenuGroupBuilder::new()).build());
        self
    }

    /// Replaces the groups in this menu.
    pub fn groups<I, T>(mut self, groups: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<ApiOverflowMenuGroup>,
    {
        self.groups = groups.into_iter().map(Into::into).collect();
        self
    }

    /// Removes all groups.
    pub fn clear_groups(mut self) -> Self {
        self.groups.clear();
        self
    }

    /// Builds the component.
    pub fn build(self) -> ApiOverflowMenuComponent {
        ApiOverflowMenuComponent {
            kind: ComponentType::OverflowMenu,
            id: self.id,
            groups: self.groups,
        }
    }
}

/// Builder for overflow menu groups.
#[derive(Debug)]
pub struct OverflowMenuGroupBuilder {
    label: Option<String>,
    components: Vec<ApiMenuActionItem>,
}

impl OverflowMenuGroupBuilder {
    pub fn new() -> Self {
        Self {
            label: None,
            components: Vec::new(),
        }
    }

    /// Sets the group's `label`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Removes the `label` field.
    pub fn clear_label(mut self) -> Self {
        self.label = None;
        self
    }

    /// Adds an action item to this group.
    pub fn item(mut self, item: impl Into<ApiMenuActionItem>) -> Self {
        self.components.push(item.into());
        self
    }

    /// Adds a configured action item to this group.
    pub fn item_with<F>(mut self, label: impl Into<String>, f: F) -> Self
    where
        F: FnOnce(MenuActionItemBuilder) -> MenuActionItemBuilder,
    {
        self.components
            .push(f(MenuActionItemBuilder::new(label)).build());
        self
    }

    /// Replaces the action items in this group.
    pub fn items<I, T>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<ApiMenuActionItem>,
    {
        self.components = items.into_iter().map(Into::into).collect();
        self
    }

    /// Removes all action items from this group.
    pub fn clear_items(mut self) -> Self {
        self.components.clear();
        self
    }

    /// Builds the group.
    pub fn build(self) -> ApiOverflowMenuGroup {
        ApiOverflowMenuGroup {
            label: self.label,
            components: self.components,
        }
    }
}

impl From<OverflowMenuGroupBuilder> for ApiOverflowMenuGroup {
    fn from(builder: OverflowMenuGroupBuilder) -> Self {
        builder.build()
    }
}

/// Builder for overflow menu action items.
///
/// See <https://docs.discord.com/developers/components/reference#menu-action-item>
#[derive(Debug)]
pub struct MenuActionItemBuilder {
    id: Option<i32>,
    custom_id: Option<String>,
    label: String,
    style: Option<MenuActionItemStyle>,
    description: Option<String>,
    url: Option<String>,
    emoji: Option<ApiPartialEmoji>,
    disabled: Option<bool>,
}

impl MenuActionItemBuilder {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            id: None,
            custom_id: None,
            label: label.into(),
            style: None,
            description: None,
            url: None,
            emoji: None,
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
        self.custom_id = Some(custom_id.into());
        self
    }

    /// Removes the `custom_id` field.
    pub fn clear_custom_id(mut self) -> Self {
        self.custom_id = None;
        self
    }

    /// Sets the `label`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Sets the `style`.
    pub fn style(mut self, style: MenuActionItemStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Sets the `style` to `Default`.
    pub fn default_style(mut self) -> Self {
        self.style = Some(MenuActionItemStyle::Default);
        self
    }

    /// Sets the `style` to `Danger`.
    pub fn danger(mut self) -> Self {
        self.style = Some(MenuActionItemStyle::Danger);
        self
    }

    /// Sets the `style` to `Link` and sets the `url`.
    pub fn link(mut self, url: impl Into<String>) -> Self {
        self.style = Some(MenuActionItemStyle::Link);
        self.url = Some(url.into());
        self
    }

    /// Removes the `style` field.
    pub fn clear_style(mut self) -> Self {
        self.style = None;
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

    /// Sets the `url`.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// Removes the `url` field.
    pub fn clear_url(mut self) -> Self {
        self.url = None;
        self
    }

    /// Sets the `emoji`.
    pub fn emoji(mut self, emoji: ApiPartialEmoji) -> Self {
        self.emoji = Some(emoji);
        self
    }

    /// Sets the `emoji` as an unicode emoji.
    pub fn unicode_emoji(mut self, name: impl Into<String>) -> Self {
        self.emoji = Some(ApiPartialEmoji {
            id: None,
            name: Some(name.into()),
            animated: None,
        });
        self
    }

    /// Sets the `emoji` as a custom emoji.
    pub fn custom_emoji(mut self, id: EmojiId) -> Self {
        self.emoji = Some(ApiPartialEmoji {
            id: Some(id),
            name: None,
            animated: None,
        });
        self
    }

    /// Removes the `emoji` field.
    pub fn clear_emoji(mut self) -> Self {
        self.emoji = None;
        self
    }

    /// Sets the `disabled` flag.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Removes the `disabled` field.
    pub fn clear_disabled(mut self) -> Self {
        self.disabled = None;
        self
    }

    /// Builds the action item.
    pub fn build(self) -> ApiMenuActionItem {
        ApiMenuActionItem {
            kind: ComponentType::MenuActionItem,
            id: self.id,
            custom_id: self.custom_id,
            label: self.label,
            style: self.style,
            description: self.description,
            url: self.url,
            emoji: self.emoji,
            disabled: self.disabled,
        }
    }
}
