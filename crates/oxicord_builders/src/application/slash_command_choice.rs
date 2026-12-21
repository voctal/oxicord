use oxicord_api_types::v10::interactions::{
    ApiApplicationCommandOptionChoice, ApplicationCommandOptionValue, LocalizationMap,
};

/// Builder for application command choices, for a string, integer, or number option.
#[derive(Debug)]
pub struct SlashCommandChoiceBuilder {
    choice: ApiApplicationCommandOptionChoice,
}

impl SlashCommandChoiceBuilder {
    pub fn new(name: impl Into<String>, value: impl Into<ApplicationCommandOptionValue>) -> Self {
        Self {
            choice: ApiApplicationCommandOptionChoice {
                name: name.into(),
                value: value.into(),
                name_localizations: None,
                name_localized: None,
            },
        }
    }

    /// Sets localized choice names.
    pub fn name_localizations(mut self, localizations: LocalizationMap) -> Self {
        self.choice.name_localizations = Some(localizations);
        self
    }

    /// Builds the application command option choice.
    pub fn build(self) -> ApiApplicationCommandOptionChoice {
        self.choice
    }
}

impl From<SlashCommandChoiceBuilder> for ApiApplicationCommandOptionChoice {
    fn from(builder: SlashCommandChoiceBuilder) -> Self {
        builder.build()
    }
}
