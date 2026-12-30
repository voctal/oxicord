use super::*;

macro_rules! context_accessors {
    ($context:ident) => {
        impl<'a, B, M> $context<'a, B, M>
        where
            M: CacheModels,
            B: CacheBackend<M>,
        {
            /// Returns the invoking user ID.
            pub fn user_id(&self) -> UserId {
                self.user.id
            }

            /// Returns the invoking guild member, if present.
            pub fn member(&self) -> Option<&'a ApiGuildMember> {
                self.interaction.member.as_ref()
            }

            /// Returns the guild ID, if this interaction came from a guild.
            pub fn guild_id(&self) -> Option<GuildId> {
                self.interaction.guild_id
            }

            /// Returns the channel supplied with the interaction, if present.
            pub fn channel(&self) -> Option<&'a ApiChannel> {
                self.interaction.channel.as_ref()
            }

            /// Returns the channel ID, if present.
            pub fn channel_id(&self) -> Option<ChannelId> {
                self.interaction
                    .channel_id
                    .or_else(|| self.interaction.channel.as_ref().map(|channel| channel.id))
            }
        }
    };
}

context_accessors!(SlashContext);
context_accessors!(AutocompleteContext);

macro_rules! command_accessors {
    ($context:ident) => {
        impl<'a, B, M> $context<'a, B, M>
        where
            M: CacheModels,
            B: CacheBackend<M>,
        {
            /// Returns the command payload.
            pub fn command(&self) -> &'a ApiApplicationCommandInteractionData {
                self.data
            }

            /// Returns the registered command name.
            pub fn command_name(&self) -> &'a str {
                &self.data.name
            }

            /// Returns the registered command ID.
            pub fn command_id(&self) -> CommandId {
                self.data.id
            }

            /// Returns the guild where the command is registered.
            pub fn command_guild_id(&self) -> Option<GuildId> {
                self.data.guild_id
            }

            /// Returns the command options.
            pub fn options(&self) -> CommandOptions<'a> {
                CommandOptions::new(self.data)
            }
        }
    };
}

command_accessors!(SlashContext);
command_accessors!(AutocompleteContext);
command_accessors!(ContextMenuContext);
context_accessors!(MessageComponentContext);
context_accessors!(ModalSubmitContext);
context_accessors!(ContextMenuContext);
