use oxicord_macros::discord_bitflags;

discord_bitflags! {
    /// See <https://docs.discord.com/developers/resources/application#application-object-application-flags>
    pub struct ApplicationFlags: u64 {
        /// Indicates if an app uses the [Auto Moderation API](https://docs.discord.com/developers/resources/auto-moderation.md)
        const APPLICATION_AUTO_MODERATION_RULE_CREATE_BADGE = 1 << 6;
        /// Intent required for bots in **100 or more servers** to receive [`presence_update` events](https://docs.discord.com/developers/events/gateway-events#presence-update)
        const GATEWAY_PRESENCE = 1 << 12;
        /// Intent required for bots in under 100 servers to receive [`presence_update` events](https://docs.discord.com/developers/events/gateway-events#presence-update), found on the **Bot** page in your app's settings
        const GATEWAY_PRESENCE_LIMITED = 1 << 13;
        /// Intent required for bots in **100 or more servers** to receive member-related events like `guild_member_add`. See the list of member-related events [under `GUILD_MEMBERS`](https://docs.discord.com/developers/events/gateway#list-of-intents)
        const GATEWAY_GUILD_MEMBERS = 1 << 14;
        /// Intent required for bots in under 100 servers to receive member-related events like `guild_member_add`, found on the **Bot** page in your app's settings. See the list of member-related events [under `GUILD_MEMBERS`](https://docs.discord.com/developers/events/gateway#list-of-intents)
        const GATEWAY_GUILD_MEMBERS_LIMITED = 1 << 15;
        /// Indicates unusual growth of an app that prevents verification
        const VERIFICATION_PENDING_GUILD_LIMIT = 1 << 16;
        /// Indicates if an app is embedded within the Discord client (currently unavailable publicly)
        const EMBEDDED = 1 << 17;
        /// Intent required for bots in **100 or more servers** to receive [message content](https://support-dev.discord.com/hc/en-us/articles/4404772028055)
        const GATEWAY_MESSAGE_CONTENT = 1 << 18;
        /// Intent required for bots in under 100 servers to receive [message content](https://support-dev.discord.com/hc/en-us/articles/4404772028055), found on the **Bot** page in your app's settings
        const GATEWAY_MESSAGE_CONTENT_LIMITED = 1 << 19;
        /// Indicates if an app has registered global [application commands](https://docs.discord.com/developers/interactions/application-commands.md)
        const APPLICATION_COMMAND_BADGE = 1 << 23;
    }
}

impl std::fmt::Display for ApplicationFlags {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.bits())
    }
}

impl std::str::FromStr for ApplicationFlags {
    type Err = std::num::ParseIntError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse::<u64>().map(Self::from_bits_retain)
    }
}
