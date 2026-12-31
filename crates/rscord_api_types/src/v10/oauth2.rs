//! OAuth2 types.

use jiff::Timestamp;
use rscord_macros::{discord_str_enum, discord_type};
use rscord_snowflake::UserId;

use crate::v10::{application::ApiPartialApplication, user::ApiUser};

/// An OAuth2 scope, a permission an application can ask a user for.
///
/// See <https://docs.discord.com/developers/topics/oauth2#shared-resources-oauth2-scopes>
#[discord_str_enum]
pub enum OAuth2Scope {
    /// Allows your app to fetch data from a user's "Now Playing/Recently Played" list. Not currently available for apps.
    #[value = "activities.read"]
    ActivitiesRead,
    /// Allows your app to update a user's activity. Not currently available for apps (NOT REQUIRED FOR GAMESDK ACTIVITY MANAGER).
    #[value = "activities.write"]
    ActivitiesWrite,
    /// Allows your app to read build data for a user's applications.
    #[value = "applications.builds.read"]
    ApplicationsBuildsRead,
    /// Allows your app to upload/update builds for a user's applications. Requires Discord approval.
    #[value = "applications.builds.upload"]
    ApplicationsBuildsUpload,
    /// Allows your app to add [commands](https://docs.discord.com/developers/interactions/application-commands) to a guild. Included by default with the `bot` scope.
    #[value = "applications.commands"]
    ApplicationsCommands,
    /// Allows your app to update its [commands](https://docs.discord.com/developers/interactions/application-commands) using a Bearer token ([client credentials grant](https://docs.discord.com/developers/topics/oauth2#client-credentials-grant) only).
    #[value = "applications.commands.update"]
    ApplicationsCommandsUpdate,
    /// Allows your app to update [permissions for its commands](https://docs.discord.com/developers/interactions/application-commands#permissions) in a guild a user has permissions to.
    #[value = "applications.commands.permissions.update"]
    ApplicationsCommandsPermissionsUpdate,
    /// Allows your app to read entitlements for a user's applications.
    #[value = "applications.entitlements"]
    ApplicationsEntitlements,
    /// Allows your app to read and update store data (SKUs, store listings, achievements, etc.) for a user's applications.
    #[value = "applications.store.update"]
    ApplicationsStoreUpdate,
    /// For OAuth2 bots, this puts the bot in the user's selected guild by default.
    Bot,
    /// Allows [/users/@me/connections](https://docs.discord.com/developers/resources/user#get-current-user-connections) to return linked third-party accounts.
    Connections,
    /// Allows your app to see information about the user's DMs and group DMs. Requires Discord approval.
    #[value = "dm_channels.read"]
    DmChannelsRead,
    /// Enables [/users/@me](https://docs.discord.com/developers/resources/user#get-current-user) to return an `email`.
    Email,
    /// Allows your app to [join users to a group dm](https://docs.discord.com/developers/resources/channel#group-dm-add-recipient).
    #[value = "gdm.join"]
    GdmJoin,
    /// Allows [/users/@me/guilds](https://docs.discord.com/developers/resources/user#get-current-user-guilds) to return basic information about all of a user's guilds.
    Guilds,
    /// Allows [/guilds/{guild.id}/members/{user.id}](https://docs.discord.com/developers/resources/guild#add-guild-member) to be used for joining users to a guild.
    #[value = "guilds.join"]
    GuildsJoin,
    /// Allows [/users/@me/guilds/{guild.id}/member](https://docs.discord.com/developers/resources/user#get-current-user-guild-member) to return a user's member information in a guild.
    #[value = "guilds.members.read"]
    GuildsMembersRead,
    /// Allows [/users/@me](https://docs.discord.com/developers/resources/user#get-current-user) without `email`.
    Identify,
    /// For local rpc server api access, this allows you to read messages from all client channels (otherwise restricted to channels/guilds your app creates).
    #[value = "messages.read"]
    MessagesRead,
    /// Allows your app to know a user's friends and implicit relationships. Requires Discord approval.
    #[value = "relationships.read"]
    RelationshipsRead,
    /// Allows your app to update a user's connection and metadata for the app.
    #[value = "role_connections.write"]
    RoleConnectionsWrite,
    /// For local rpc server access, this allows you to control a user's local Discord client. Requires Discord approval.
    Rpc,
    /// For local rpc server access, this allows you to update a user's activity. Requires Discord approval.
    #[value = "rpc.activities.write"]
    RpcActivitiesWrite,
    /// For local rpc server access, this allows you to receive notifications pushed out to the user. Requires Discord approval.
    #[value = "rpc.notifications.read"]
    RpcNotificationsRead,
    /// For local rpc server access, this allows you to read a user's voice settings and listen for voice events. Requires Discord approval.
    #[value = "rpc.voice.read"]
    RpcVoiceRead,
    /// For local rpc server access, this allows you to update a user's voice settings. Requires Discord approval.
    #[value = "rpc.voice.write"]
    RpcVoiceWrite,
    /// Allows your app to connect to voice on the user's behalf and see all the voice members. Requires Discord approval.
    Voice,
    /// This generates a webhook that is returned in the OAuth token response for authorization code grants.
    #[value = "webhook.incoming"]
    WebhookIncoming,
    /// Allows your app to use the [OpenID Connect](https://docs.discord.com/developers/topics/oauth2#openid-connect) flow.
    Openid,
    /// Allows your app to access the Social SDK features. Includes `openid`.
    #[value = "sdk.social_layer"]
    SdkSocialLayer,
    /// Allows your app to access the Social SDK features as a provisional account.
    #[value = "sdk.social_layer_presence"]
    SdkSocialLayerPresence,
    /// Allows your app to create and manage lobbies.
    #[value = "lobbies.write"]
    LobbiesWrite,
    /// Allows your app to read the messages of the DMs of the user.
    #[value = "dm_channels.messages.read"]
    DmChannelsMessagesRead,
    /// Allows your app to send messages in the DMs of the user.
    #[value = "dm_channels.messages.write"]
    DmChannelsMessagesWrite,
    /// Allows your app to send and accept friend requests on behalf of the user.
    #[value = "relationships.write"]
    RelationshipsWrite,
    /// Allows your app to read the presence of the friends of the user.
    #[value = "presences.read"]
    PresencesRead,
    /// Allows your app to update the presence of the user.
    #[value = "presences.write"]
    PresencesWrite,
    /// Allows your app to connect to the gateway on behalf of the user.
    #[value = "gateway.connect"]
    GatewayConnect,
    /// Allows your app to update the global name of the user.
    #[value = "account.global_name.update"]
    AccountGlobalNameUpdate,
    /// Allows your app to know the country of the payment sources of the user.
    #[value = "payment_sources.country_code"]
    PaymentSourcesCountryCode,
}

/// Response of [`Route::GetMyOauth2Authorization`](crate::v10::routes::Route::GetMyOauth2Authorization).
///
/// See <https://docs.discord.com/developers/topics/oauth2#get-current-authorization-information-response-structure>
#[discord_type]
pub struct RestGetMyOauth2AuthorizationResponse {
    /// The current application.
    pub application: ApiPartialApplication,
    /// The scopes the user has authorized the application for.
    pub scopes: Vec<OAuth2Scope>,
    /// When the access token expires.
    pub expires: Timestamp,
    /// The user who has authorized, if the user has authorized with the `identify` scope.
    pub user: Option<ApiUser>,
}

/// Response of [`Route::GetPublicKeys`](crate::v10::routes::Route::GetPublicKeys).
///
/// See <https://docs.discord.com/developers/topics/oauth2#openid-connect>
#[discord_type]
pub struct RestGetPublicKeysResponse {
    /// The keys verifying the id tokens signed by Discord.
    pub keys: Vec<ApiOAuth2Key>,
}

/// A public key of Discord, as a JSON Web Key.
///
/// See <https://docs.discord.com/developers/topics/oauth2#openid-connect>
#[discord_type]
pub struct ApiOAuth2Key {
    /// The key type.
    pub kty: String,
    /// What the key is used for.
    #[serde(rename = "use")]
    pub usage: String,
    /// The key id.
    pub kid: String,
    /// The modulus of the key.
    pub n: String,
    /// The exponent of the key.
    pub e: String,
    /// The algorithm of the key.
    pub alg: String,
}

/// Response of [`Route::GetOpenidConnectUserinfo`](crate::v10::routes::Route::GetOpenidConnectUserinfo).
///
/// See <https://docs.discord.com/developers/topics/oauth2#openid-connect>
#[discord_type]
pub struct RestGetOpenidConnectUserinfoResponse {
    /// The id of the user.
    pub sub: UserId,
    /// The email of the user. Requires the `email` scope.
    pub email: Option<String>,
    /// Whether the email is verified. Requires the `email` scope.
    pub email_verified: Option<bool>,
    /// The username of the user. Requires the `identify` scope.
    pub preferred_username: Option<String>,
    /// The display name of the user. Requires the `identify` scope.
    pub nickname: Option<String>,
    /// The URL of the avatar of the user. Requires the `identify` scope.
    pub picture: Option<String>,
    /// The locale of the user. Requires the `identify` scope.
    pub locale: Option<String>,
}
