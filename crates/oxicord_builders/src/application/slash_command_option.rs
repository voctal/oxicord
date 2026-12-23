use oxicord_api_types::v10::{
    channel::ChannelType,
    interactions::{
        ApiApplicationCommandOption, ApiApplicationCommandOptionChoice,
        ApplicationCommandOptionNumber, ApplicationCommandOptionType, LocalizationMap,
    },
};

/// Builder for application command options, including subcommands and groups.
///
/// Options must follow Discord's nesting and ordering rules.
#[derive(Debug)]
pub struct SlashCommandOptionBuilder {
    option: ApiApplicationCommandOption,
}

impl SlashCommandOptionBuilder {
    pub fn new(
        kind: ApplicationCommandOptionType,
        name: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            option: ApiApplicationCommandOption {
                kind,
                name: name.into(),
                description: description.into(),
                name_localizations: None,
                name_localized: None,
                description_localizations: None,
                description_localized: None,
                required: None,
                choices: None,
                options: None,
                channel_types: None,
                min_value: None,
                max_value: None,
                min_length: None,
                max_length: None,
                autocomplete: None,
                file_types: None,
            },
        }
    }

    /// Sets the option name.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.option.name = name.into();
        self
    }

    /// Sets the option description.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.option.description = description.into();
        self
    }

    /// Sets localized option names.
    pub fn name_localizations(mut self, localizations: LocalizationMap) -> Self {
        self.option.name_localizations = Some(localizations);
        self
    }

    /// Sets localized option descriptions.
    pub fn description_localizations(mut self, localizations: LocalizationMap) -> Self {
        self.option.description_localizations = Some(localizations);
        self
    }

    /// Sets whether this parameter is required. Applies to non-subcommand options.
    pub fn required(mut self, required: bool) -> Self {
        self.option.required = Some(required);
        self
    }

    /// Adds a choice to a string, integer, or number option.
    pub fn choice(mut self, choice: impl Into<ApiApplicationCommandOptionChoice>) -> Self {
        self.option.autocomplete = None;
        self.option
            .choices
            .get_or_insert_with(Vec::new)
            .push(choice.into());
        self
    }

    pub fn choices<I, C>(mut self, choices: I) -> Self
    where
        I: IntoIterator<Item = C>,
        C: Into<ApiApplicationCommandOptionChoice>,
    {
        self.option.autocomplete = None;
        self.option.choices = Some(choices.into_iter().map(Into::into).collect());
        self
    }

    /// Enables autocomplete for string, integer, or number options.
    ///
    /// You cannot have choices if this is enabled.
    /// Choices will be cleared if there are any.
    pub fn autocomplete(mut self, autocomplete: bool) -> Self {
        self.option.choices = None;
        self.option.autocomplete = Some(autocomplete);
        self
    }

    /// Adds a nested option to a subcommand or group.
    pub fn option(mut self, option: impl Into<ApiApplicationCommandOption>) -> Self {
        self.option
            .options
            .get_or_insert_with(Vec::new)
            .push(option.into());
        self
    }

    pub fn options<I, O>(mut self, options: I) -> Self
    where
        I: IntoIterator<Item = O>,
        O: Into<ApiApplicationCommandOption>,
    {
        self.option.options = Some(options.into_iter().map(Into::into).collect());
        self
    }

    /// Restricts channel options to the given channel types.
    pub fn channel_types(mut self, types: impl IntoIterator<Item = ChannelType>) -> Self {
        self.option.channel_types = Some(types.into_iter().collect());
        self
    }

    /// Sets the minimum value for integer or number options.
    pub fn min_value(mut self, value: impl Into<ApplicationCommandOptionNumber>) -> Self {
        self.option.min_value = Some(value.into());
        self
    }

    /// Sets the maximum value for integer or number options.
    pub fn max_value(mut self, value: impl Into<ApplicationCommandOptionNumber>) -> Self {
        self.option.max_value = Some(value.into());
        self
    }

    /// Sets the minimum length for string options.
    pub fn min_length(mut self, length: u16) -> Self {
        self.option.min_length = Some(length);
        self
    }

    /// Sets the maximum length for string options.
    pub fn max_length(mut self, length: u16) -> Self {
        self.option.max_length = Some(length);
        self
    }

    /// Filters attachment options by file type.
    pub fn file_types(mut self, types: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.option.file_types = Some(types.into_iter().map(Into::into).collect());
        self
    }

    /// Builds the application command option.
    pub fn build(self) -> ApiApplicationCommandOption {
        self.option
    }
}

macro_rules! option_constructors {
    ($($name:ident => $kind:ident),* $(,)?) => {
        impl SlashCommandOptionBuilder {
            $(
                #[doc = concat!("Creates a `", stringify!($kind), "` option.")]
                pub fn $name(name: impl Into<String>, description: impl Into<String>) -> Self {
                    Self::new(ApplicationCommandOptionType::$kind, name, description)
                }
            )*
        }
    };
}

option_constructors! {
    subcommand => SubCommand,
    subcommand_group => SubCommandGroup,
    string => String,
    integer => Integer,
    boolean => Boolean,
    user => User,
    channel => Channel,
    role => Role,
    mentionable => Mentionable,
    number => Number,
    attachment => Attachment,
}

impl From<SlashCommandOptionBuilder> for ApiApplicationCommandOption {
    fn from(builder: SlashCommandOptionBuilder) -> Self {
        builder.build()
    }
}
