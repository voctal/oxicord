use oxicord_api_types::v10::{
    interactions::{
        ApiApplicationCommandOption, ApplicationCommandOptionType, ApplicationCommandType,
        ApplicationIntegrationType, InteractionContextType, LocalizationMap,
        RestCreateApplicationCommandBody,
    },
    permissions::Permissions,
};

use super::SlashCommandOptionBuilder;

/// Builder for chat-input application commands.
///
/// See <https://docs.discord.com/developers/interactions/application-commands>.
#[derive(Debug)]
pub struct SlashCommandBuilder {
    body: RestCreateApplicationCommandBody,
}

impl SlashCommandBuilder {
    pub fn new(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            body: RestCreateApplicationCommandBody {
                name: name.into(),
                description: Some(description.into()),
                kind: Some(ApplicationCommandType::ChatInput),
                name_localizations: None,
                description_localizations: None,
                options: None,
                default_member_permissions: None,
                integration_types: None,
                contexts: None,
                nsfw: None,
                handler: None,
            },
        }
    }

    /// Sets the command name.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.body.name = name.into();
        self
    }

    /// Sets the command description.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.body.description = Some(description.into());
        self
    }

    /// Sets localized command names.
    pub fn name_localizations(mut self, localizations: LocalizationMap) -> Self {
        self.body.name_localizations = Some(localizations);
        self
    }

    /// Sets localized command descriptions.
    pub fn description_localizations(mut self, localizations: LocalizationMap) -> Self {
        self.body.description_localizations = Some(localizations);
        self
    }

    /// Sets the default permissions required to use the command.
    pub fn default_member_permissions(mut self, permissions: Permissions) -> Self {
        self.body.default_member_permissions = Some(permissions);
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

    /// Sets the interaction contexts where the command can be used.
    pub fn contexts(mut self, contexts: impl IntoIterator<Item = InteractionContextType>) -> Self {
        self.body.contexts = Some(contexts.into_iter().collect());
        self
    }

    /// Sets whether the command is age-restricted.
    pub fn nsfw(mut self, nsfw: bool) -> Self {
        self.body.nsfw = Some(nsfw);
        self
    }

    /// Adds a command option.
    pub fn option(mut self, option: impl Into<ApiApplicationCommandOption>) -> Self {
        self.body
            .options
            .get_or_insert_with(Vec::new)
            .push(option.into());
        self
    }

    pub fn option_with<F>(
        self,
        kind: ApplicationCommandOptionType,
        name: impl Into<String>,
        description: impl Into<String>,
        f: F,
    ) -> Self
    where
        F: FnOnce(SlashCommandOptionBuilder) -> SlashCommandOptionBuilder,
    {
        self.option(f(SlashCommandOptionBuilder::new(kind, name, description)))
    }

    pub fn options<I, O>(mut self, options: I) -> Self
    where
        I: IntoIterator<Item = O>,
        O: Into<ApiApplicationCommandOption>,
    {
        self.body.options = Some(options.into_iter().map(Into::into).collect());
        self
    }

    /// Removes all options.
    pub fn clear_options(mut self) -> Self {
        self.body.options = None;
        self
    }

    /// Builds the command creation body.
    pub fn build(self) -> RestCreateApplicationCommandBody {
        self.body
    }
}

impl From<SlashCommandBuilder> for RestCreateApplicationCommandBody {
    fn from(builder: SlashCommandBuilder) -> Self {
        builder.build()
    }
}
