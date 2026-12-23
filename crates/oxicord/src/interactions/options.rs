use oxicord_api_types::v10::{
    channel::{ApiAttachment, ApiChannel},
    guild::ApiPartialGuildMember,
    interactions::{
        ApiApplicationCommandInteractionData, ApiApplicationCommandInteractionDataOption,
        ApiMessageComponentInteractionData, ApiResolvedData, ApplicationCommandOptionType as Kind,
        ApplicationCommandOptionValue as Value,
    },
    role::ApiRole,
    user::ApiUser,
};
use oxicord_snowflake::AnyId;
use thiserror::Error;

/// An option could not be resolved to the requested type.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum OptionError {
    /// The named option was not supplied.
    #[error("option {0:?} was not provided")]
    Missing(String),
    /// The option has a different type or an invalid value.
    #[error("option {0:?} has an unexpected type or value")]
    Invalid(String),
    /// Discord did not include the referenced object in the resolved data.
    #[error("option {0:?} could not be resolved")]
    Unresolved(String),
}

/// A user or role selected by a mentionable option.
pub enum Mentionable<'a> {
    /// A resolved user.
    User(&'a ApiUser),
    /// A resolved role.
    Role(&'a ApiRole),
    /// A resolved partial member.
    Member(&'a ApiPartialGuildMember),
}

/// Command options, including the active subcommand's options.
#[derive(Clone, Copy)]
pub struct CommandOptions<'a> {
    data: &'a ApiApplicationCommandInteractionData,
}

impl<'a> CommandOptions<'a> {
    pub(crate) fn new(data: &'a ApiApplicationCommandInteractionData) -> Self {
        Self { data }
    }

    /// Returns the raw option by name (also searching nested subcommands).
    pub fn get(&self, name: &str) -> Option<&'a ApiApplicationCommandInteractionDataOption> {
        fn find<'a>(
            options: &'a [ApiApplicationCommandInteractionDataOption],
            name: &str,
        ) -> Option<&'a ApiApplicationCommandInteractionDataOption> {
            options.iter().find_map(|option| {
                if option.name == name {
                    Some(option)
                } else {
                    option
                        .options
                        .as_deref()
                        .and_then(|nested| find(nested, name))
                }
            })
        }
        find(self.data.options.as_deref()?, name)
    }

    // Looks up a named option and checks its declared Discord type.
    fn option(
        &self,
        name: &str,
        kind: Kind,
    ) -> Result<&'a ApiApplicationCommandInteractionDataOption, OptionError> {
        let option = self
            .get(name)
            .ok_or_else(|| OptionError::Missing(name.into()))?;
        if option.kind != kind {
            return Err(OptionError::Invalid(name.into()));
        }
        Ok(option)
    }

    // Include the option name when Discord omitted the resolved entities.
    fn resolved(&self, name: &str) -> Result<&'a ApiResolvedData, OptionError> {
        self.data
            .resolved
            .as_ref()
            .ok_or_else(|| OptionError::Unresolved(name.into()))
    }

    // Parses a snowflake string into the ID type needed to look up a resolved object.
    fn option_id<T: std::str::FromStr>(&self, name: &str, kind: Kind) -> Result<T, OptionError> {
        match self.option(name, kind)?.value.as_ref() {
            Some(Value::String(value)) => {
                value.parse().map_err(|_| OptionError::Invalid(name.into()))
            }
            _ => Err(OptionError::Invalid(name.into())),
        }
    }
}

macro_rules! scalar_option {
    ($get:ident, $require:ident, $kind:ident, $ty:ty, $($pattern:pat => $value:expr),+ $(,)?) => {
        impl<'a> CommandOptions<'a> {
            #[doc = concat!("Gets the optional `", stringify!($kind), "` option.")]
            pub fn $get(&self, name: &str) -> Option<$ty> {
                self.$require(name).ok()
            }

            #[doc = concat!("Requires the `", stringify!($kind), "` option.")]
            pub fn $require(&self, name: &str) -> Result<$ty, OptionError> {
                match self.option(name, Kind::$kind)?.value.as_ref() {
                    $($pattern => Ok($value),)+
                    _ => Err(OptionError::Invalid(name.into())),
                }
            }
        }
    };
}

scalar_option!(get_string, require_string, String, &'a str, Some(Value::String(value)) => value.as_str());
scalar_option!(get_integer, require_integer, Integer, i64, Some(Value::Integer(value)) => *value);
scalar_option!(get_boolean, require_boolean, Boolean, bool, Some(Value::Boolean(value)) => *value);
scalar_option!(
    get_number, require_number, Number, f64,
    Some(Value::Number(value)) => *value,
    Some(Value::Integer(value)) => *value as f64,
);

macro_rules! resolved_option {
    ($get:ident, $require:ident, $kind:ident, $ty:ty, $field:ident) => {
        impl<'a> CommandOptions<'a> {
            #[doc = concat!("Gets the optional resolved `", stringify!($kind), "` option.")]
            pub fn $get(&self, name: &str) -> Option<&'a $ty> {
                self.$require(name).ok()
            }

            #[doc = concat!("Requires the resolved `", stringify!($kind), "` option.")]
            pub fn $require(&self, name: &str) -> Result<&'a $ty, OptionError> {
                let id = self.option_id(name, Kind::$kind)?;
                self.resolved(name)?
                    .$field
                    .as_ref()
                    .and_then(|map| map.get(&id))
                    .ok_or_else(|| OptionError::Unresolved(name.into()))
            }
        }
    };
}

resolved_option!(get_user, require_user, User, ApiUser, users);
resolved_option!(
    get_member,
    require_member,
    User,
    ApiPartialGuildMember,
    members
);
resolved_option!(get_channel, require_channel, Channel, ApiChannel, channels);
resolved_option!(get_role, require_role, Role, ApiRole, roles);
resolved_option!(
    get_attachment,
    require_attachment,
    Attachment,
    ApiAttachment,
    attachments
);

impl<'a> CommandOptions<'a> {
    /// Gets an optional user or role.
    pub fn get_mentionable(&self, name: &str) -> Option<Mentionable<'a>> {
        self.require_mentionable(name).ok()
    }

    /// Requires a resolved user or role.
    pub fn require_mentionable(&self, name: &str) -> Result<Mentionable<'a>, OptionError> {
        let id: AnyId = self.option_id(name, Kind::Mentionable)?;
        let resolved = self.resolved(name)?;
        if let Some(user) = resolved.users.as_ref().and_then(|map| map.get(&id.cast())) {
            return Ok(Mentionable::User(user));
        }
        if let Some(role) = resolved.roles.as_ref().and_then(|map| map.get(&id.cast())) {
            return Ok(Mentionable::Role(role));
        }
        if let Some(member) = resolved
            .members
            .as_ref()
            .and_then(|map| map.get(&id.cast()))
        {
            return Ok(Mentionable::Member(member));
        }
        Err(OptionError::Unresolved(name.into()))
    }

    /// Gets the active subcommand name, if present.
    pub fn get_subcommand(&self) -> Option<&'a str> {
        self.require_subcommand().ok()
    }

    /// Requires the active subcommand name.
    pub fn require_subcommand(&self) -> Result<&'a str, OptionError> {
        let options = self.data.options.as_deref().unwrap_or_default();
        let group = options
            .iter()
            .find(|option| option.kind == Kind::SubCommandGroup);
        let options = group
            .and_then(|option| option.options.as_deref())
            .unwrap_or(options);
        options
            .iter()
            .find(|option| option.kind == Kind::SubCommand)
            .map(|option| option.name.as_str())
            .ok_or_else(|| OptionError::Missing("subcommand".into()))
    }

    /// Gets the active subcommand group name, if present.
    pub fn get_subcommand_group(&self) -> Option<&'a str> {
        self.require_subcommand_group().ok()
    }

    /// Requires the active subcommand group name.
    pub fn require_subcommand_group(&self) -> Result<&'a str, OptionError> {
        self.data
            .options
            .as_deref()
            .unwrap_or_default()
            .iter()
            .find(|option| option.kind == Kind::SubCommandGroup)
            .map(|option| option.name.as_str())
            .ok_or_else(|| OptionError::Missing("subcommand group".into()))
    }
}

#[cfg(test)]
mod tests {
    use oxicord_api_types::v10::interactions::ApplicationCommandType;

    use super::*;

    fn option(
        name: &str,
        kind: Kind,
        value: Option<Value>,
        options: Option<Vec<ApiApplicationCommandInteractionDataOption>>,
        focused: bool,
    ) -> ApiApplicationCommandInteractionDataOption {
        ApiApplicationCommandInteractionDataOption {
            name: name.into(),
            kind,
            value,
            options,
            focused: focused.then_some(true),
        }
    }

    fn command(
        options: Vec<ApiApplicationCommandInteractionDataOption>,
    ) -> ApiApplicationCommandInteractionData {
        ApiApplicationCommandInteractionData {
            id: "1".parse().unwrap(),
            name: "test".into(),
            kind: ApplicationCommandType::ChatInput,
            resolved: None,
            options: Some(options),
            guild_id: None,
            target_id: None,
        }
    }

    #[test]
    fn resolves_nested_options_and_focus() {
        let data = command(vec![option(
            "group",
            Kind::SubCommandGroup,
            None,
            Some(vec![option(
                "run",
                Kind::SubCommand,
                None,
                Some(vec![
                    option("query", Kind::String, Some("hello".into()), None, true),
                    option("count", Kind::Integer, Some(3_i64.into()), None, false),
                    option("ratio", Kind::Number, Some(2_i64.into()), None, false),
                ]),
                false,
            )]),
            false,
        )]);
        let options = CommandOptions::new(&data);
        assert_eq!(options.get_subcommand_group(), Some("group"));
        assert_eq!(options.require_subcommand(), Ok("run"));
        assert_eq!(
            super::super::autocomplete::focused_option(&data).map(|option| option.name.as_str()),
            Some("query")
        );
        assert_eq!(options.get_string("query"), Some("hello"));
        assert_eq!(options.require_integer("count"), Ok(3));
        assert_eq!(options.get_number("ratio"), Some(2.0));
        assert_eq!(options.get_boolean("count"), None);
        assert_eq!(
            options.require_boolean("count"),
            Err(OptionError::Invalid("count".into()))
        );
        assert_eq!(
            options.require_string("absent"),
            Err(OptionError::Missing("absent".into()))
        );
    }

    #[test]
    fn reports_unresolved_objects() {
        let data = command(vec![option(
            "target",
            Kind::User,
            Some("123".into()),
            None,
            false,
        )]);
        let options = CommandOptions::new(&data);
        assert!(options.get_user("target").is_none());
        assert_eq!(
            options.require_user("target").unwrap_err(),
            OptionError::Unresolved("target".into())
        );
    }
}

/// Selections and resolved entities from a message component.
#[derive(Clone, Copy)]
pub struct ComponentOptions<'a> {
    data: &'a ApiMessageComponentInteractionData,
}

impl<'a> ComponentOptions<'a> {
    pub(crate) fn new(data: &'a ApiMessageComponentInteractionData) -> Self {
        Self { data }
    }

    /// Returns the selected values in Discord's order.
    pub fn values(&self) -> &'a [String] {
        self.data.values.as_deref().unwrap_or_default()
    }

    /// Returns the selected value at an index.
    pub fn get_string(&self, index: usize) -> Option<&'a str> {
        self.values().get(index).map(String::as_str)
    }

    /// Returns the resolved entities, if supplied.
    pub fn resolved(&self) -> Option<&'a ApiResolvedData> {
        self.data.resolved.as_ref()
    }

    /// Requires the selected value at an index.
    pub fn require_string(&self, index: usize) -> Result<&'a str, OptionError> {
        self.get_string(index)
            .ok_or_else(|| OptionError::Missing(index.to_string()))
    }

    // Parses a selected value as a Discord snowflake.
    fn selected_id<T: std::str::FromStr>(&self, index: usize) -> Result<T, OptionError> {
        self.require_string(index)?
            .parse()
            .map_err(|_| OptionError::Invalid(index.to_string()))
    }
}

macro_rules! component_resolved {
    ($get:ident, $require:ident, $ty:ty, $field:ident) => {
        impl<'a> ComponentOptions<'a> {
            #[doc = concat!("Gets the resolved selection from `", stringify!($field), "` at an index.")]
            pub fn $get(&self, index: usize) -> Option<&'a $ty> {
                self.$require(index).ok()
            }

            #[doc = concat!("Requires the resolved selection from `", stringify!($field), "` at an index.")]
            pub fn $require(&self, index: usize) -> Result<&'a $ty, OptionError> {
                let id = self.selected_id(index)?;
                self.resolved().and_then(|resolved| resolved.$field.as_ref())
                    .and_then(|map| map.get(&id))
                    .ok_or_else(|| OptionError::Unresolved(index.to_string()))
            }
        }
    };
}

component_resolved!(get_user, require_user, ApiUser, users);
component_resolved!(get_member, require_member, ApiPartialGuildMember, members);
component_resolved!(get_channel, require_channel, ApiChannel, channels);
component_resolved!(get_role, require_role, ApiRole, roles);
