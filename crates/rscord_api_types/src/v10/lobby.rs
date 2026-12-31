//! Lobby types, used by the Discord Social SDK.

use std::collections::HashMap;

use rscord_macros::{DiscordBuilder, discord_bitflags, discord_type};
use rscord_snowflake::{ApplicationId, ChannelId, LobbyId, MessageId, UserId};

use crate::v10::{
    channel::{ApiChannel, MessageFlags, MessageType},
    user::ApiUser,
};

/// Key/value pairs attached to a lobby, a lobby member or a lobby message. The max total length is 1000.
pub type LobbyMetadata = HashMap<String, String>;

/// A group of users of an app, which can communicate via text and voice.
///
/// See <https://docs.discord.com/developers/resources/lobby#lobby-object-lobby-structure>
#[discord_type]
pub struct ApiLobby {
    /// The id of this lobby.
    pub id: LobbyId,
    /// Application that created the lobby.
    pub application_id: ApplicationId,
    /// Dictionary of string key/value pairs.
    #[nullable]
    pub metadata: Option<LobbyMetadata>,
    /// Members of the lobby.
    pub members: Vec<ApiLobbyMember>,
    /// The guild channel linked to the lobby.
    pub linked_channel: Option<ApiChannel>,
    /// Undocumented; Flags of the lobby.
    pub flags: Option<u32>,
    /// Undocumented; URL receiving the webhook events of this lobby instead of the one of the app.
    pub override_event_webhooks_url: Option<String>,
}

/// A member of a lobby.
///
/// See <https://docs.discord.com/developers/resources/lobby#lobby-member-object-lobby-member-structure>
#[discord_type]
pub struct ApiLobbyMember {
    /// The id of the user.
    pub id: UserId,
    /// Dictionary of string key/value pairs.
    pub metadata: Option<LobbyMetadata>,
    /// Lobby member flags.
    pub flags: Option<LobbyMemberFlags>,
    /// An additional display name for the member, such as an in-game character name (1-80 characters).
    pub additional_name: Option<String>,
}

discord_bitflags! {
    /// Flags of a lobby member.
    ///
    /// See <https://docs.discord.com/developers/resources/lobby#lobby-member-object-lobby-member-flags>
    pub struct LobbyMemberFlags: u64 {
        /// User can link a text channel to a lobby.
        const CAN_LINK_LOBBY = 1 << 0;
    }
}

/// A message sent in a lobby.
///
/// See <https://docs.discord.com/developers/resources/lobby#send-lobby-message>
#[discord_type]
pub struct ApiLobbyMessage {
    /// Id of the message.
    pub id: MessageId,
    /// Message type.
    #[serde(rename = "type")]
    pub kind: MessageType,
    /// Message content.
    pub content: String,
    /// Id of the lobby this message was sent to.
    pub lobby_id: LobbyId,
    /// Included for compatibility with the messages interface; equal to `lobby_id`.
    pub channel_id: ChannelId,
    /// The user who sent the message.
    pub author: ApiUser,
    /// The lobby member who sent the message, if they have an additional display name.
    pub lobby_member: Option<ApiLobbyMessageMember>,
    /// Dispatch-only metadata sent with the message.
    pub metadata: Option<LobbyMetadata>,
    /// Moderation metadata, see [`Route::UpdateLobbyMessageExternalModerationMetadata`](crate::v10::routes::Route::UpdateLobbyMessageExternalModerationMetadata).
    pub moderation_metadata: Option<HashMap<String, String>>,
    /// Message flags.
    pub flags: MessageFlags,
    /// The application that sent the message.
    pub application_id: Option<ApplicationId>,
}

/// The lobby member of an [`ApiLobbyMessage`].
///
/// See <https://docs.discord.com/developers/resources/lobby#send-lobby-message>
#[discord_type]
pub struct ApiLobbyMessageMember {
    /// The additional display name of the author, when the message was sent.
    pub additional_name: String,
}

/// A member to add to a lobby.
///
/// See <https://docs.discord.com/developers/resources/lobby#create-lobby-lobby-member-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestLobbyMember {
    /// Discord user id of the user to add to the lobby.
    pub id: UserId,
    /// Dictionary of string key/value pairs.
    pub metadata: Option<LobbyMetadata>,
    /// Lobby member flags.
    pub flags: Option<LobbyMemberFlags>,
    /// An additional display name for the member (1-80 characters). `null` clears it.
    pub additional_name: Option<Option<String>>,
}

/// Body of [`Route::CreateLobby`](crate::v10::routes::Route::CreateLobby).
///
/// See <https://docs.discord.com/developers/resources/lobby#create-lobby-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateLobbyBody {
    /// Dictionary of string key/value pairs.
    pub metadata: Option<LobbyMetadata>,
    /// Up to 25 users to be added to the lobby.
    pub members: Option<Vec<RestLobbyMember>>,
    /// Seconds to wait before shutting down a lobby after it becomes idle (5-604800).
    pub idle_timeout_seconds: Option<u32>,
    /// Undocumented; Name of the lobby (1-100 characters).
    pub name: Option<String>,
    /// Undocumented; Flags of the lobby.
    pub flags: Option<u32>,
    /// Undocumented; URL receiving the webhook events of this lobby instead of the one of the app.
    pub override_event_webhooks_url: Option<String>,
}

/// Body of [`Route::CreateOrJoinLobby`](crate::v10::routes::Route::CreateOrJoinLobby).
///
/// See <https://docs.discord.com/developers/resources/lobby#create-or-join-lobby-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateOrJoinLobbyBody {
    /// Secret used to identify the lobby (max 250 characters).
    pub secret: String,
    /// Seconds to wait before shutting down a lobby after it becomes idle (5-604800).
    pub idle_timeout_seconds: Option<u32>,
    /// Dictionary of string key/value pairs to set on the lobby.
    pub lobby_metadata: Option<LobbyMetadata>,
    /// Dictionary of string key/value pairs to set on the lobby member of the current user.
    pub member_metadata: Option<LobbyMetadata>,
    /// Undocumented; Name of the lobby (1-100 characters).
    pub name: Option<String>,
    /// Undocumented; Flags of the lobby.
    pub flags: Option<u32>,
}

/// Body of [`Route::EditLobby`](crate::v10::routes::Route::EditLobby).
///
/// See <https://docs.discord.com/developers/resources/lobby#modify-lobby-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestEditLobbyBody {
    /// Dictionary of string key/value pairs. Overwrites any existing metadata.
    pub metadata: Option<Option<LobbyMetadata>>,
    /// Up to 25 users to replace the lobby members with.
    ///
    /// Lobby members not in this list will be removed from the lobby.
    pub members: Option<Vec<RestLobbyMember>>,
    /// Seconds to wait before shutting down a lobby after it becomes idle (5-604800).
    pub idle_timeout_seconds: Option<u32>,
    /// Undocumented; Name of the lobby (1-100 characters).
    pub name: Option<Option<String>>,
    /// Undocumented; Flags of the lobby.
    pub flags: Option<u32>,
    /// Undocumented; URL receiving the webhook events of this lobby instead of the one of the app.
    pub override_event_webhooks_url: Option<Option<String>>,
}

/// Body of [`Route::AddLobbyMember`](crate::v10::routes::Route::AddLobbyMember).
///
/// See <https://docs.discord.com/developers/resources/lobby#add-a-member-to-a-lobby-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestAddLobbyMemberBody {
    /// Dictionary of string key/value pairs.
    pub metadata: Option<LobbyMetadata>,
    /// Lobby member flags.
    pub flags: Option<LobbyMemberFlags>,
    /// An additional display name for the member (1-80 characters). `null` clears it.
    pub additional_name: Option<Option<String>>,
}

/// Item of the body of [`Route::BulkUpdateLobbyMembers`](crate::v10::routes::Route::BulkUpdateLobbyMembers).
///
/// See <https://docs.discord.com/developers/resources/lobby#bulk-update-lobby-members-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestBulkUpdateLobbyMembersItem {
    /// Discord user id of the user to add, update, or remove.
    pub id: UserId,
    /// Dictionary of string key/value pairs.
    pub metadata: Option<LobbyMetadata>,
    /// Lobby member flags.
    pub flags: Option<LobbyMemberFlags>,
    /// An additional display name for the member (1-80 characters). `null` clears it.
    pub additional_name: Option<Option<String>>,
    /// If `true`, the user is removed from the lobby instead of upserted. Default `false`.
    pub remove_member: Option<bool>,
}

/// Body of [`Route::EditLobbyChannelLink`](crate::v10::routes::Route::EditLobbyChannelLink).
///
/// See <https://docs.discord.com/developers/resources/lobby#link-channel-to-lobby-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestEditLobbyChannelLinkBody {
    /// The id of the channel to link to the lobby. If not set, will unlink any currently linked channels from the lobby.
    pub channel_id: Option<ChannelId>,
}

/// Body of [`Route::CreateLobbyMessage`](crate::v10::routes::Route::CreateLobbyMessage).
///
/// See <https://docs.discord.com/developers/resources/lobby#send-lobby-message-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateLobbyMessageBody {
    /// Message content. Must be non-empty.
    pub content: String,
    /// Dictionary of string key/value pairs delivered alongside the message to active clients via the Social SDK.
    pub metadata: Option<LobbyMetadata>,
    /// Message flags. Only flags creatable by the Social SDK are accepted.
    pub flags: Option<MessageFlags>,
}

/// Query string of [`Route::GetLobbyMessages`](crate::v10::routes::Route::GetLobbyMessages).
///
/// See <https://docs.discord.com/developers/resources/lobby#get-lobby-messages-query-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestGetLobbyMessagesQuery {
    /// Max number of messages to return (1-200). Defaults to 50.
    pub limit: Option<u8>,
}

/// Body of [`Route::UpdateLobbyMessageExternalModerationMetadata`](crate::v10::routes::Route::UpdateLobbyMessageExternalModerationMetadata).
///
/// See <https://docs.discord.com/developers/resources/lobby#update-lobby-message-moderation-metadata>
pub type RestUpdateLobbyMessageExternalModerationMetadataBody = HashMap<String, String>;

/// Response of [`Route::CreateLinkedLobbyGuildInviteForSelf`](crate::v10::routes::Route::CreateLinkedLobbyGuildInviteForSelf)
/// and [`Route::CreateLinkedLobbyGuildInviteForUser`](crate::v10::routes::Route::CreateLinkedLobbyGuildInviteForUser).
///
/// See <https://docs.discord.com/developers/resources/lobby>
#[discord_type]
pub struct RestCreateLinkedLobbyGuildInviteResponse {
    /// The invite code (unique ID).
    pub code: String,
}
