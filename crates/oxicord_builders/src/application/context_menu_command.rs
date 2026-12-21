use oxicord_api_types::v10::{
    interactions::{
        ApplicationCommandType, ApplicationIntegrationType, InteractionContextType,
        LocalizationMap, RestCreateApplicationCommandBody,
    },
    permissions::Permissions,
};

/// Builder for context menu commands.
///
/// See <https://docs.discord.com/developers/interactions/application-commands#application-command-object-application-command-types>.
#[derive(Debug)]
pub struct ContextMenuCommandBuilder {
    body: RestCreateApplicationCommandBody,
}

impl ContextMenuCommandBuilder {
    fn new(name: impl Into<String>, kind: ApplicationCommandType) -> Self {
        Self {
            body: RestCreateApplicationCommandBody {
                name: name.into(),
                name_localizations: None,
                description: None,
                description_localizations: None,
                options: None,
                default_member_permissions: None,
                integration_types: None,
                contexts: None,
                kind: Some(kind),
                nsfw: None,
                handler: None,
            },
        }
    }

    /// Creates a context menu command for users.
    pub fn user(name: impl Into<String>) -> Self {
        Self::new(name, ApplicationCommandType::User)
    }

    /// Creates a context menu command for messages.
    pub fn message(name: impl Into<String>) -> Self {
        Self::new(name, ApplicationCommandType::Message)
    }

    /// Sets the command name.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.body.name = name.into();
        self
    }

    /// Sets localized command names.
    pub fn name_localizations(mut self, localizations: LocalizationMap) -> Self {
        self.body.name_localizations = Some(localizations);
        self
    }

    /// Removes localized command names.
    pub fn clear_name_localizations(mut self) -> Self {
        self.body.name_localizations = None;
        self
    }

    /// Sets the default permissions required to use the command.
    pub fn default_member_permissions(mut self, permissions: Permissions) -> Self {
        self.body.default_member_permissions = Some(permissions);
        self
    }

    /// Removes the default member permissions.
    pub fn clear_default_member_permissions(mut self) -> Self {
        self.body.default_member_permissions = None;
        self
    }

    /// Sets the installation contexts where the command is available.
    pub fn integration_types(
        mut self,
        types: impl IntoIterator<Item = ApplicationIntegrationType>,
    ) -> Self {
        self.body.integration_types = Some(types.into_iter().collect());
        self
    }

    /// Removes the installation contexts.
    pub fn clear_integration_types(mut self) -> Self {
        self.body.integration_types = None;
        self
    }

    /// Sets the interaction contexts where the command can be used.
    pub fn contexts(mut self, contexts: impl IntoIterator<Item = InteractionContextType>) -> Self {
        self.body.contexts = Some(contexts.into_iter().collect());
        self
    }

    /// Removes the interaction contexts.
    pub fn clear_contexts(mut self) -> Self {
        self.body.contexts = None;
        self
    }

    /// Sets whether the command is age-restricted.
    pub fn nsfw(mut self, nsfw: bool) -> Self {
        self.body.nsfw = Some(nsfw);
        self
    }

    /// Removes the age-restriction setting.
    pub fn clear_nsfw(mut self) -> Self {
        self.body.nsfw = None;
        self
    }

    /// Builds the command creation body.
    pub fn build(self) -> RestCreateApplicationCommandBody {
        self.body
    }
}

impl From<ContextMenuCommandBuilder> for RestCreateApplicationCommandBody {
    fn from(builder: ContextMenuCommandBuilder) -> Self {
        builder.build()
    }
}
