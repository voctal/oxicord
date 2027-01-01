//! User types.

use std::collections::HashMap;

use rscord_macros::{
    DiscordBuilder, discord_bitflags, discord_enum, discord_str_enum, discord_type,
};
use rscord_snowflake::{ApplicationId, GuildId, IntegrationId, SkuId, UserId};

use crate::v10::{
    guild::{
        ApiGuildIntegrationAccount, GuildFeature, GuildIntegrationExpireBehavior,
        GuildIntegrationType,
    },
    permissions::Permissions,
};

/// A Discord user.
///
/// See <https://docs.discord.com/developers/resources/user#user-object-user-structure>
#[discord_type]
pub struct ApiUser {
    /// The user's id.
    ///
    /// Required OAuth2 scope: `identify`.
    pub id: UserId,
    /// The user's username, not unique across the platform.
    ///
    /// Required OAuth2 scope: `identify`.
    pub username: String,
    /// The user's Discord-tag.
    ///
    /// Required OAuth2 scope: `identify`.
    pub discriminator: String,
    /// The user's display name, if it is set.
    ///
    /// Required OAuth2 scope: `identify`.
    #[nullable]
    pub global_name: Option<String>,
    /// The user's [avatar hash](https://docs.discord.com/developers/reference#image-formatting).
    ///
    /// Required OAuth2 scope: `identify`.
    #[nullable]
    pub avatar: Option<String>,
    /// Whether the user belongs to an OAuth2 application.
    ///
    /// Required OAuth2 scope: `identify`.
    pub bot: Option<bool>,
    /// Whether the user is an Official Discord System user (part of the urgent message system).
    ///
    /// Required OAuth2 scope: `identify`.
    pub system: Option<bool>,
    /// Whether the user has two factor enabled on their account.
    ///
    /// Required OAuth2 scope: `identify`.
    pub mfa_enabled: Option<bool>,
    /// The user's [banner hash](https://docs.discord.com/developers/reference#image-formatting).
    ///
    /// Required OAuth2 scope: `identify`.
    pub banner: Option<String>,
    /// The user's banner color encoded as an integer representation of hexadecimal color code.
    ///
    /// Required OAuth2 scope: `identify`.
    pub accent_color: Option<u32>,
    /// The user's chosen [language option](https://docs.discord.com/developers/reference#locales).
    ///
    /// Required OAuth2 scope: `identify`.
    pub locale: Option<String>,
    /// Whether the email on this account has been verified.
    ///
    /// Required OAuth2 scope: `email`.
    pub verified: Option<bool>,
    /// The user's email.
    ///
    /// Required OAuth2 scope: `email`.
    pub email: Option<String>,
    /// The [flags](https://docs.discord.com/developers/resources/user#user-object-user-flags) on a user's account.
    ///
    /// Required OAuth2 scope: `identify`.
    pub flags: Option<UserFlags>,
    /// The [type of Nitro subscription](https://docs.discord.com/developers/resources/user#user-object-premium-types) on a user's account.
    ///
    /// Required OAuth2 scope: `identify.premium`.
    pub premium_type: Option<UserPremiumType>,
    /// The public [flags](https://docs.discord.com/developers/resources/user#user-object-user-flags) on a user's account.
    ///
    /// Required OAuth2 scope: `identify`.
    pub public_flags: Option<UserFlags>,
    /// Data for the user's avatar decoration.
    ///
    /// Required OAuth2 scope: `identify`.
    pub avatar_decoration_data: Option<ApiAvatarDecorationData>,
    /// Data for the user's collectibles.
    ///
    /// Required OAuth2 scope: `identify`.
    pub collectibles: Option<ApiCollectibles>,
    /// The user's primary guild.
    ///
    /// Required OAuth2 scope: `identify`.
    pub primary_guild: Option<ApiUserPrimaryGuild>,
}

impl ApiUser {
    /// If the user is a bot.
    ///
    /// Equivalents of `.bot.is_some_and(|v| v)`.
    pub fn is_bot(&self) -> bool {
        self.bot.is_some_and(|v| v)
    }

    /// The `global_name`, or the `username` if the user has none.
    pub fn display_name(&self) -> &str {
        self.global_name.as_deref().unwrap_or(&self.username)
    }
}

discord_bitflags! {
    /// User account flags.
    ///
    /// See <https://docs.discord.com/developers/resources/user#user-object-user-flags>
    pub struct UserFlags: u64 {
        /// Discord Employee.
        const STAFF = 1 << 0;
        /// Partnered Server Owner.
        const PARTNER = 1 << 1;
        /// HypeSquad Events Member.
        const HYPESQUAD = 1 << 2;
        /// Bug Hunter Level 1.
        const BUG_HUNTER_LEVEL_1 = 1 << 3;
        /// Undocumented.
        const MFA_SMS = 1 << 4;
        /// Undocumented.
        const PREMIUM_PROMO_DISMISSED = 1 << 5;
        /// House Bravery Member.
        const HYPESQUAD_ONLINE_HOUSE_1 = 1 << 6;
        /// House Brilliance Member.
        const HYPESQUAD_ONLINE_HOUSE_2 = 1 << 7;
        /// House Balance Member.
        const HYPESQUAD_ONLINE_HOUSE_3 = 1 << 8;
        /// Early Nitro Supporter.
        const PREMIUM_EARLY_SUPPORTER = 1 << 9;
        /// User is a [team](https://docs.discord.com/developers/topics/teams).
        const TEAM_PSEUDO_USER = 1 << 10;
        /// Undocumented.
        const HAS_UNREAD_URGENT_MESSAGES = 1 << 13;
        /// Bug Hunter Level 2.
        const BUG_HUNTER_LEVEL_2 = 1 << 14;
        /// Verified Bot.
        const VERIFIED_BOT = 1 << 16;
        /// Early Verified Bot Developer.
        const VERIFIED_DEVELOPER = 1 << 17;
        /// Moderator Programs Alumni.
        const CERTIFIED_MODERATOR = 1 << 18;
        /// Bot uses only [HTTP interactions](https://docs.discord.com/developers/interactions/receiving-and-responding#receiving-an-interaction) and is shown in the online member list.
        const BOT_HTTP_INTERACTIONS = 1 << 19;
        /// Undocumented; User has been identified as spammer.
        const SPAMMER = 1 << 20;
        /// Undocumented.
        const DISABLE_PREMIUM = 1 << 21;
        /// User is an Active Developer (no longer documented).
        const ACTIVE_DEVELOPER = 1 << 22;
        /// Undocumented; The user account has been quarantined based on recent activity.
        const QUARANTINED = 1 << 44;
        /// Undocumented.
        const COLLABORATOR = 1 << 50;
        /// Undocumented.
        const RESTRICTED_COLLABORATOR = 1 << 51;
    }
}

/// The level of premium a user has.
///
/// See <https://docs.discord.com/developers/resources/user#user-object-premium-types>
#[discord_enum(u8)]
pub enum UserPremiumType {
    None = 0,
    NitroClassic = 1,
    Nitro = 2,
    NitroBasic = 3,
}

/// The primary guild of a user.
///
/// See <https://docs.discord.com/developers/resources/user#user-object-user-primary-guild>
#[discord_type]
pub struct ApiUserPrimaryGuild {
    /// The id of the user's primary guild.
    #[nullable]
    pub identity_guild_id: Option<GuildId>,
    /// Whether the user is displaying the primary guild's server tag. This can be `null` if the system clears the identity, e.g. the server no longer supports tags. This will be `false` if the user manually removes their tag.
    #[nullable]
    pub identity_enabled: Option<bool>,
    /// The text of the user's server tag. Limited to 4 characters.
    #[nullable]
    pub tag: Option<String>,
    /// The [server tag badge hash](https://docs.discord.com/developers/reference#image-formatting).
    #[nullable]
    pub badge: Option<String>,
}

/// The data for an avatar decoration.
///
/// See <https://docs.discord.com/developers/resources/user#avatar-decoration-data-object-avatar-decoration-data-structure>
#[discord_type]
pub struct ApiAvatarDecorationData {
    /// The [avatar decoration hash](https://docs.discord.com/developers/reference#image-formatting).
    pub asset: String,
    /// Id of the avatar decoration's SKU.
    pub sku_id: SkuId,
}

/// The collectibles a user has, excluding Avatar Decorations and Profile Effects.
///
/// See <https://docs.discord.com/developers/resources/user#collectibles-collectible-structure>
#[discord_type]
pub struct ApiCollectibles {
    /// The nameplate the user has.
    pub nameplate: Option<ApiNameplateData>,
}

/// The nameplate a user has.
///
/// See <https://docs.discord.com/developers/resources/user#nameplate-nameplate-structure>
#[discord_type]
pub struct ApiNameplateData {
    /// Id of the nameplate SKU.
    pub sku_id: SkuId,
    /// Path to the [nameplate asset](https://docs.discord.com/developers/reference#image-formatting).
    pub asset: String,
    /// The label of this nameplate. Currently unused.
    pub label: String,
    /// Background color of the nameplate, one of: `crimson`, `berry`, `sky`, `teal`, `forest`, `bubble_gum`, `violet`, `cobalt`, `clover`, `lemon`, `white`.
    pub palette: NameplatePalette,
}

/// Background color of a nameplate.
///
/// See <https://docs.discord.com/developers/resources/user#nameplate-nameplate-structure>
#[discord_str_enum]
pub enum NameplatePalette {
    Crimson,
    Berry,
    Sky,
    Teal,
    Forest,
    BubbleGum,
    Violet,
    Cobalt,
    Clover,
    Lemon,
    White,
}

/// The online status of a user.
///
/// See <https://docs.discord.com/developers/events/gateway-events#update-presence-status-types>
#[discord_str_enum]
pub enum PresenceStatus {
    /// Online.
    Online,
    /// Do Not Disturb.
    Dnd,
    /// AFK.
    Idle,
    /// Invisible and shown as offline.
    Invisible,
    /// Offline.
    Offline,
}

/// The connection object that a user has attached.
///
/// See <https://docs.discord.com/developers/resources/user#connection-object-connection-structure>
#[discord_type]
pub struct ApiConnection {
    /// Id of the connection account.
    pub id: String,
    /// The username of the connection account.
    pub name: String,
    /// The [service](https://docs.discord.com/developers/resources/user#connection-object-services) of this connection.
    #[serde(rename = "type")]
    pub kind: ConnectionService,
    /// Whether the connection is revoked.
    pub revoked: Option<bool>,
    /// An array of partial [server integrations](https://docs.discord.com/developers/resources/guild#integration-object).
    pub integrations: Option<Vec<ApiPartialGuildIntegration>>,
    /// Whether the connection is verified.
    pub verified: bool,
    /// Whether friend sync is enabled for this connection.
    pub friend_sync: bool,
    /// Whether activities related to this connection will be shown in presence updates.
    pub show_activity: bool,
    /// Whether this connection has a corresponding third party OAuth2 token.
    pub two_way_link: bool,
    /// [Visibility](https://docs.discord.com/developers/resources/user#connection-object-visibility-types) of this connection.
    pub visibility: ConnectionVisibility,
}

/// An integration of an [`ApiConnection`]. Discord doesn't document which fields are sent.
///
/// The complete object is [`ApiGuildIntegration`](crate::v10::guild::ApiGuildIntegration).
///
/// See <https://docs.discord.com/developers/resources/guild#integration-object-integration-structure>
#[discord_type]
pub struct ApiPartialGuildIntegration {
    /// Integration id.
    pub id: IntegrationId,
    /// Integration name.
    pub name: Option<String>,
    /// Integration type (twitch, youtube, discord, or guild_subscription).
    #[serde(rename = "type")]
    pub kind: Option<GuildIntegrationType>,
    /// Is this integration enabled.
    pub enabled: Option<bool>,
    /// The behavior of expiring subscribers.
    ///
    /// These fields are not provided for discord bot integrations.
    pub expire_behavior: Option<GuildIntegrationExpireBehavior>,
    /// Integration account information.
    pub account: Option<ApiGuildIntegrationAccount>,
    /// Id of the application of the integration, only in audit logs.
    pub application_id: Option<ApplicationId>,
}

/// The service of an [`ApiConnection`].
///
/// See <https://docs.discord.com/developers/resources/user#connection-object-services>
#[discord_str_enum]
pub enum ConnectionService {
    #[value = "amazon-music"]
    AmazonMusic,
    /// No longer documented.
    #[value = "battlenet"]
    BattleNet,
    Bungie,
    Bluesky,
    Crunchyroll,
    Domain,
    Ebay,
    #[value = "epicgames"]
    EpicGames,
    Facebook,
    #[value = "github"]
    GitHub,
    Instagram,
    /// No longer documented.
    #[value = "leagueoflegends"]
    LeagueOfLegends,
    Mastodon,
    #[value = "paypal"]
    PayPal,
    #[value = "playstation"]
    PlayStation,
    Reddit,
    /// No longer documented.
    #[value = "riotgames"]
    RiotGames,
    Roblox,
    Spotify,
    Skype,
    Steam,
    #[value = "tiktok"]
    TikTok,
    Twitch,
    /// X (Twitter).
    Twitter,
    Xbox,
    #[value = "youtube"]
    YouTube,
}

/// Who can see an [`ApiConnection`].
///
/// See <https://docs.discord.com/developers/resources/user#connection-object-visibility-types>
#[discord_enum(u8)]
pub enum ConnectionVisibility {
    /// Invisible to everyone except the user themselves.
    None = 0,
    /// Visible to everyone.
    Everyone = 1,
}

/// The role connection that an application has attached to a user.
///
/// See <https://docs.discord.com/developers/resources/user#application-role-connection-object-application-role-connection-structure>
#[discord_type]
pub struct ApiApplicationRoleConnection {
    /// The vanity name of the platform a bot has connected (max 50 characters).
    pub platform_name: Option<String>,
    /// The username on the platform a bot has connected (max 100 characters).
    pub platform_username: Option<String>,
    /// Object mapping [application role connection metadata](https://docs.discord.com/developers/resources/application-role-connection-metadata#application-role-connection-metadata-object) keys to their `string`-ified value (max 100 characters) for the user on the platform a bot has connected.
    pub metadata: Option<HashMap<String, String>>,
}

/// A guild the current user is a member of.
///
/// See <https://docs.discord.com/developers/resources/user#get-current-user-guilds-example-partial-guild>
#[discord_type]
pub struct ApiCurrentUserGuild {
    /// Guild id.
    pub id: GuildId,
    /// Guild name.
    pub name: String,
    /// [Icon hash](https://docs.discord.com/developers/reference#image-formatting).
    #[nullable]
    pub icon: Option<String>,
    /// [Banner hash](https://docs.discord.com/developers/reference#image-formatting).
    #[nullable]
    pub banner: Option<String>,
    /// Whether the user is the owner of the guild.
    pub owner: bool,
    /// Total permissions for the user in the guild (excludes overwrites and implicit permissions).
    pub permissions: Permissions,
    /// Enabled guild features.
    pub features: Vec<GuildFeature>,
    /// Approximate number of members in this guild, sent when `with_counts` is `true`.
    pub approximate_member_count: Option<u32>,
    /// Approximate number of non-offline members in this guild, sent when `with_counts` is `true`.
    pub approximate_presence_count: Option<u32>,
}

/// Body of [`Route::UpdateMyUser`](crate::v10::routes::Route::UpdateMyUser).
///
/// See <https://docs.discord.com/developers/resources/user#modify-current-user-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateMyUserBody {
    /// User's username, if changed may cause the user's discriminator to be randomized.
    pub username: Option<String>,
    /// If passed, modifies the user's avatar.
    pub avatar: Option<Option<String>>,
    /// If passed, modifies the user's banner.
    pub banner: Option<Option<String>>,
}

/// Query string of [`Route::ListMyGuilds`](crate::v10::routes::Route::ListMyGuilds), which returns a list of [`ApiCurrentUserGuild`].
///
/// See <https://docs.discord.com/developers/resources/user#get-current-user-guilds-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestListMyGuildsQuery {
    /// Get guilds before this guild ID.
    pub before: Option<GuildId>,
    /// Get guilds after this guild ID.
    pub after: Option<GuildId>,
    /// Max number of guilds to return (1-200).
    ///
    /// Defaults to `200`.
    pub limit: Option<u8>,
    /// Only return guilds in this shard (`0` to `max_concurrency - 1`).
    pub shard: Option<u32>,
    /// Include approximate member and presence counts in response.
    ///
    /// Defaults to `false`.
    pub with_counts: Option<bool>,
}

/// Body of [`Route::CreateDm`](crate::v10::routes::Route::CreateDm), to open a DM with a user.
///
/// See <https://docs.discord.com/developers/resources/user#create-dm-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateDmBody {
    /// The recipient to open a DM channel with.
    pub recipient_id: UserId,
}

/// Body of [`Route::CreateDm`](crate::v10::routes::Route::CreateDm), to create a group DM.
///
/// See <https://docs.discord.com/developers/resources/user#create-group-dm-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateGroupDmBody {
    /// Access tokens of users that have granted your app the `gdm.join` scope.
    pub access_tokens: Vec<String>,
    /// A dictionary of user ids to their respective nicknames.
    pub nicks: HashMap<UserId, String>,
}

/// Body of [`Route::UpdateApplicationUserRoleConnection`](crate::v10::routes::Route::UpdateApplicationUserRoleConnection).
///
/// See <https://docs.discord.com/developers/resources/user#update-current-user-application-role-connection-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateApplicationUserRoleConnectionBody {
    /// The vanity name of the platform a bot has connected (max 50 characters).
    pub platform_name: Option<String>,
    /// The username on the platform a bot has connected (max 100 characters).
    pub platform_username: Option<String>,
    /// Object mapping [application role connection metadata](https://docs.discord.com/developers/resources/application-role-connection-metadata#application-role-connection-metadata-object) keys to their `string`-ified value (max 100 characters) for the user on the platform a bot has connected.
    pub metadata: Option<HashMap<String, String>>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn display_name_falls_back_to_the_username() {
        let mut user: ApiUser = serde_json::from_value(json!({
            "id": "1", "username": "user", "discriminator": "0", "global_name": null, "avatar": null
        }))
        .unwrap();
        assert_eq!(user.display_name(), "user");

        user.global_name = Some("User".into());
        assert_eq!(user.display_name(), "User");
    }
}
