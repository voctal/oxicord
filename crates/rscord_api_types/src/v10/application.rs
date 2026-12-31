//! Application types.

use std::collections::HashMap;

use rscord_macros::{
    DiscordBuilder, discord_bitflags, discord_enum, discord_str_enum, discord_type,
};
use rscord_snowflake::{ApplicationId, ChannelId, GuildId, SkuId, UserId};

use crate::v10::{
    channel::ApiAttachment,
    guild::ApiPartialGuild,
    interactions::{ApplicationIntegrationType, LocalizationMap},
    oauth2::OAuth2Scope,
    permissions::Permissions,
    team::ApiTeam,
    user::ApiUser,
};

/// An application (also called "app"), which can have a bot user and commands.
///
/// See <https://docs.discord.com/developers/resources/application#application-object-application-structure>
#[discord_type]
pub struct ApiApplication {
    /// ID of the app.
    pub id: ApplicationId,
    /// Name of the app.
    pub name: String,
    /// [Icon hash](https://docs.discord.com/developers/reference#image-formatting) of the app.
    #[nullable]
    pub icon: Option<String>,
    /// Description of the app.
    pub description: String,
    /// List of RPC origin URLs, if RPC is enabled.
    pub rpc_origins: Option<Vec<String>>,
    /// When `false`, only the app owner can add the app to guilds.
    pub bot_public: bool,
    /// When `true`, the app's bot will only join upon completion of the full OAuth2 code grant flow.
    pub bot_require_code_grant: bool,
    /// Partial user object for the bot user associated with the app.
    pub bot: Option<ApiUser>,
    /// URL of the app's Terms of Service.
    pub terms_of_service_url: Option<String>,
    /// URL of the app's Privacy Policy.
    pub privacy_policy_url: Option<String>,
    /// Partial user object for the owner of the app.
    pub owner: Option<ApiUser>,
    /// Hex encoded key for verification in interactions and the GameSDK's [GetTicket](https://docs.discord.com/developers/developer-tools/game-sdk#getticket).
    pub verify_key: String,
    /// If the app belongs to a team, this will be a list of the members of that team.
    #[nullable]
    pub team: Option<ApiTeam>,
    /// Guild associated with the app. For example, a developer support server.
    pub guild_id: Option<GuildId>,
    /// Partial object of the associated guild.
    pub guild: Option<ApiPartialGuild>,
    /// If this app is a game sold on Discord, this field will be the id of the "Game SKU" that is created, if exists.
    pub primary_sku_id: Option<SkuId>,
    /// If this app is a game sold on Discord, this field will be the URL slug that links to the store page.
    pub slug: Option<String>,
    /// App's default rich presence invite [cover image hash](https://docs.discord.com/developers/reference#image-formatting).
    pub cover_image: Option<String>,
    /// App's public [flags](https://docs.discord.com/developers/resources/application#application-object-application-flags).
    pub flags: Option<ApplicationFlags>,
    /// Approximate count of guilds the app has been added to.
    pub approximate_guild_count: Option<u32>,
    /// Approximate count of users that have installed the app (authorized with `application.commands` as a scope).
    pub approximate_user_install_count: Option<u32>,
    /// Approximate count of users that have OAuth2 authorizations for the app.
    pub approximate_user_authorization_count: Option<u32>,
    /// Array of redirect URIs for the app.
    pub redirect_uris: Option<Vec<String>>,
    /// [Interactions endpoint URL](https://docs.discord.com/developers/interactions/receiving-and-responding#receiving-an-interaction) for the app.
    pub interactions_endpoint_url: Option<String>,
    /// Role connection verification URL for the app.
    pub role_connections_verification_url: Option<String>,
    /// [Event webhooks URL](https://docs.discord.com/developers/events/webhook-events#preparing-for-events) for the app to receive webhook events.
    pub event_webhooks_url: Option<String>,
    /// If [webhook events](https://docs.discord.com/developers/events/webhook-events) are enabled for the app.
    pub event_webhooks_status: Option<ApplicationEventWebhookStatus>,
    /// List of [webhook event types](https://docs.discord.com/developers/events/webhook-events#event-types) the app subscribes to.
    pub event_webhooks_types: Option<Vec<String>>,
    /// List of tags describing the content and functionality of the app. Max of 5 tags.
    pub tags: Option<Vec<String>>,
    /// Settings for the app's default in-app authorization link, if enabled.
    pub install_params: Option<ApiInstallParams>,
    /// Default scopes and permissions for each supported installation context.
    pub integration_types_config:
        Option<HashMap<ApplicationIntegrationType, ApiApplicationIntegrationTypeConfig>>,
    /// Default custom authorization URL for the app, if enabled.
    pub custom_install_url: Option<String>,
}

/// An application with only some of its fields, like the application of a message or an invite.
///
/// See <https://docs.discord.com/developers/resources/application#application-object-application-structure>
#[discord_type]
pub struct ApiPartialApplication {
    /// ID of the app.
    pub id: ApplicationId,
    /// Name of the app.
    pub name: Option<String>,
    /// [Icon hash](https://docs.discord.com/developers/reference#image-formatting) of the app.
    pub icon: Option<String>,
    /// Description of the app.
    pub description: Option<String>,
    /// App's default rich presence invite [cover image hash](https://docs.discord.com/developers/reference#image-formatting).
    pub cover_image: Option<String>,
    /// List of RPC origin URLs, if RPC is enabled.
    pub rpc_origins: Option<Vec<String>>,
    /// When `false`, only the app owner can add the app to guilds.
    pub bot_public: Option<bool>,
    /// When `true`, the app's bot will only join upon completion of the full OAuth2 code grant flow.
    pub bot_require_code_grant: Option<bool>,
    /// Partial user object for the bot user associated with the app.
    pub bot: Option<ApiUser>,
    /// URL of the app's Terms of Service.
    pub terms_of_service_url: Option<String>,
    /// URL of the app's Privacy Policy.
    pub privacy_policy_url: Option<String>,
    /// Hex encoded key for verification in interactions and the GameSDK's [GetTicket](https://docs.discord.com/developers/developer-tools/game-sdk#getticket).
    pub verify_key: Option<String>,
    /// Guild associated with the app.
    pub guild_id: Option<GuildId>,
    /// If this app is a game sold on Discord, this field will be the id of the "Game SKU" that is created, if exists.
    pub primary_sku_id: Option<SkuId>,
    /// App's public [flags](https://docs.discord.com/developers/resources/application#application-object-application-flags).
    pub flags: Option<ApplicationFlags>,
    /// List of tags describing the content and functionality of the app.
    pub tags: Option<Vec<String>>,
    /// Settings for the app's default in-app authorization link, if enabled.
    pub install_params: Option<ApiInstallParams>,
    /// Default custom authorization URL for the app, if enabled.
    pub custom_install_url: Option<String>,
}

/// The default scopes and permissions of an installation context of an application.
///
/// See <https://docs.discord.com/developers/resources/application#application-object-application-integration-type-configuration-object>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiApplicationIntegrationTypeConfig {
    /// Install params for each installation context's default in-app authorization link.
    pub oauth2_install_params: Option<ApiInstallParams>,
}

/// Whether the webhook events of an application are enabled.
///
/// See <https://docs.discord.com/developers/resources/application#application-object-application-event-webhook-status>
#[discord_enum(u8)]
pub enum ApplicationEventWebhookStatus {
    /// Webhook events are disabled by developer.
    Disabled = 1,
    /// Webhook events are enabled by developer.
    Enabled = 2,
    /// Webhook events are disabled by Discord, usually due to inactivity.
    DisabledByDiscord = 3,
}

/// The scopes and permissions of the in-app authorization link of an application.
///
/// See <https://docs.discord.com/developers/resources/application#install-params-object-install-params-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiInstallParams {
    /// [Scopes](https://docs.discord.com/developers/topics/oauth2#shared-resources-oauth2-scopes) to add the application to the server with.
    pub scopes: Vec<OAuth2Scope>,
    /// [Permissions](https://docs.discord.com/developers/topics/permissions) to request for the bot role.
    pub permissions: Permissions,
}

/// An instance of an activity, an application launched in a channel.
///
/// See <https://docs.discord.com/developers/resources/application#get-application-activity-instance-activity-instance-object>
#[discord_type]
pub struct ApiActivityInstance {
    /// [Application ID](https://docs.discord.com/developers/resources/application#application-object-application-structure).
    pub application_id: ApplicationId,
    /// Activity Instance ID.
    pub instance_id: String,
    /// Unique identifier for the launch.
    pub launch_id: String,
    /// The Location the instance is running in.
    pub location: ApiActivityLocation,
    /// The [User IDs](https://docs.discord.com/developers/resources/user#user-object-user-structure) currently connected to the instance.
    pub users: Vec<UserId>,
}

/// Where an activity instance is running.
///
/// See <https://docs.discord.com/developers/resources/application#get-application-activity-instance-activity-location-object>
#[discord_type]
pub struct ApiActivityLocation {
    /// The unique identifier for the location.
    pub id: String,
    /// Enum describing kind of location.
    pub kind: ActivityLocationKind,
    /// The id of the channel.
    pub channel_id: ChannelId,
    /// The id of the guild.
    pub guild_id: Option<GuildId>,
}

/// The kind of channel an activity instance is running in.
///
/// See <https://docs.discord.com/developers/resources/application#get-application-activity-instance-activity-location-kind-enum>
#[discord_str_enum]
pub enum ActivityLocationKind {
    /// The Location is a Guild Channel.
    #[value = "gc"]
    GuildChannel,
    /// The Location is a Private Channel, such as a DM or GDM.
    #[value = "pc"]
    PrivateChannel,
}

/// A metadata field of the role connections of an application, used by linked roles.
///
/// See <https://docs.discord.com/developers/resources/application-role-connection-metadata#application-role-connection-metadata-object-application-role-connection-metadata-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiApplicationRoleConnectionMetadata {
    /// [Type](https://docs.discord.com/developers/resources/application-role-connection-metadata#application-role-connection-metadata-object-application-role-connection-metadata-type) of metadata value.
    #[serde(rename = "type")]
    pub kind: ApplicationRoleConnectionMetadataType,
    /// Dictionary key for the metadata field (must be `a-z`, `0-9`, or `_` characters; 1-50 characters).
    pub key: String,
    /// Name of the metadata field (1-100 characters).
    pub name: String,
    /// Translations of the name.
    pub name_localizations: Option<LocalizationMap>,
    /// Description of the metadata field (1-200 characters).
    pub description: String,
    /// Translations of the description.
    pub description_localizations: Option<LocalizationMap>,
}

/// How the value of a role connection metadata is compared to the value of a role requirement.
///
/// See <https://docs.discord.com/developers/resources/application-role-connection-metadata#application-role-connection-metadata-object-application-role-connection-metadata-type>
#[discord_enum(u8)]
pub enum ApplicationRoleConnectionMetadataType {
    /// The metadata value (`integer`) is less than or equal to the guild's configured value (`integer`).
    IntegerLessThanOrEqual = 1,
    /// The metadata value (`integer`) is greater than or equal to the guild's configured value (`integer`).
    IntegerGreaterThanOrEqual = 2,
    /// The metadata value (`integer`) is equal to the guild's configured value (`integer`).
    IntegerEqual = 3,
    /// The metadata value (`integer`) is not equal to the guild's configured value (`integer`).
    IntegerNotEqual = 4,
    /// The metadata value (`ISO8601 string`) is less than or equal to the guild's configured value (`integer`; `days before current date`).
    DatetimeLessThanOrEqual = 5,
    /// The metadata value (`ISO8601 string`) is greater than or equal to the guild's configured value (`integer`; `days before current date`).
    DatetimeGreaterThanOrEqual = 6,
    /// The metadata value (`integer`) is equal to the guild's configured value (`integer`; `1`).
    BooleanEqual = 7,
    /// The metadata value (`integer`) is not equal to the guild's configured value (`integer`; `1`).
    BooleanNotEqual = 8,
}

/// Entry of the list sent as body of [`Route::UpdateApplicationRoleConnectionsMetadata`](crate::v10::routes::Route::UpdateApplicationRoleConnectionsMetadata).
///
/// See <https://docs.discord.com/developers/resources/application-role-connection-metadata#update-application-role-connection-metadata-records>
pub type RestUpdateApplicationRoleConnectionsMetadataItem = ApiApplicationRoleConnectionMetadata;

/// Body of [`Route::UpdateMyApplication`](crate::v10::routes::Route::UpdateMyApplication).
///
/// See <https://docs.discord.com/developers/resources/application#edit-current-application-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateMyApplicationBody {
    /// Default custom authorization URL for the app, if enabled.
    pub custom_install_url: Option<String>,
    /// Description of the app.
    pub description: Option<String>,
    /// Role connection verification URL for the app.
    pub role_connections_verification_url: Option<String>,
    /// Settings for the app's default in-app authorization link, if enabled.
    pub install_params: Option<ApiInstallParams>,
    /// Default scopes and permissions for each supported installation context. Value for each key is an [integration type configuration object](https://docs.discord.com/developers/resources/application#application-object-application-integration-type-configuration-object).
    pub integration_types_config:
        Option<HashMap<ApplicationIntegrationType, ApiApplicationIntegrationTypeConfig>>,
    /// App's public [flags](https://docs.discord.com/developers/resources/application#application-object-application-flags).
    ///
    /// Only limited intent flags (`GATEWAY_PRESENCE_LIMITED`, `GATEWAY_GUILD_MEMBERS_LIMITED`, and `GATEWAY_MESSAGE_CONTENT_LIMITED`) can be updated via the API.
    pub flags: Option<ApplicationFlags>,
    /// Icon for the app, as a [data URI](https://docs.discord.com/developers/reference#image-data).
    pub icon: Option<Option<String>>,
    /// Default rich presence invite cover image for the app, as a [data URI](https://docs.discord.com/developers/reference#image-data).
    pub cover_image: Option<Option<String>>,
    /// [Interactions endpoint URL](https://docs.discord.com/developers/interactions/receiving-and-responding#receiving-an-interaction) for the app.
    ///
    /// To update an Interactions endpoint URL via the API, the URL must be valid according to the [Receiving an Interaction](https://docs.discord.com/developers/interactions/receiving-and-responding#receiving-an-interaction) documentation.
    pub interactions_endpoint_url: Option<String>,
    /// List of tags describing the content and functionality of the app (max of 20 characters per tag). Max of 5 tags.
    pub tags: Option<Vec<String>>,
    /// [Event webhooks URL](https://docs.discord.com/developers/events/webhook-events#preparing-for-events) for the app to receive webhook events.
    pub event_webhooks_url: Option<String>,
    /// If [webhook events](https://docs.discord.com/developers/events/webhook-events) are enabled for the app. `1` to disable, and `2` to enable.
    pub event_webhooks_status: Option<ApplicationEventWebhookStatus>,
    /// List of [webhook event types](https://docs.discord.com/developers/events/webhook-events#event-types) to subscribe to.
    pub event_webhooks_types: Option<Vec<String>>,
}

/// Body of [`Route::UpdateApplication`](crate::v10::routes::Route::UpdateApplication), the same as [`RestUpdateMyApplicationBody`].
pub type RestUpdateApplicationBody = RestUpdateMyApplicationBody;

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

/// Response of [`Route::UploadApplicationAttachment`](crate::v10::routes::Route::UploadApplicationAttachment).
///
/// See <https://docs.discord.com/developers/activities/overview>
#[discord_type]
pub struct RestUploadApplicationAttachmentResponse {
    /// The uploaded file, it is ephemeral.
    pub attachment: ApiAttachment,
}
