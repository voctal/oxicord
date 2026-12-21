//! Invite types.

use jiff::Timestamp;
use oxicord_macros::{DiscordBuilder, discord_bitflags, discord_enum, discord_type};
use oxicord_snowflake::ScheduledEventId;

use crate::v10::{
    application::ApiPartialApplication, channel::ApiPartialChannel, guild::ApiPartialGuild,
    role::ApiPartialRole, user::ApiUser,
};

/// An invite, a code that adds a user to a guild or a group DM.
///
/// See <https://docs.discord.com/developers/resources/invite#invite-object-invite-structure>
#[discord_type]
pub struct ApiInvite {
    /// The [type of invite](https://docs.discord.com/developers/resources/invite#invite-object-invite-types).
    #[serde(rename = "type")]
    pub kind: InviteType,
    /// The invite code (unique ID).
    pub code: String,
    /// The guild this invite is for.
    pub guild: Option<ApiPartialGuild>,
    /// The channel this invite is for.
    #[nullable]
    pub channel: Option<ApiPartialChannel>,
    /// The user who created the invite.
    pub inviter: Option<ApiUser>,
    /// The [type of target](https://docs.discord.com/developers/resources/invite#invite-object-invite-target-types) for this voice channel invite.
    pub target_type: Option<InviteTargetType>,
    /// The user whose stream to display for this voice channel stream invite.
    pub target_user: Option<ApiUser>,
    /// The embedded application to open for this voice channel embedded application invite.
    pub target_application: Option<ApiPartialApplication>,
    /// Approximate count of online members, returned from the `GET /invites/<code>` endpoint when `with_counts` is `true`.
    pub approximate_presence_count: Option<u32>,
    /// Approximate count of total members, returned from the `GET /invites/<code>` endpoint when `with_counts` is `true`.
    pub approximate_member_count: Option<u32>,
    /// The expiration date of this invite.
    pub expires_at: Option<Timestamp>,
    // TODO: needs `guild_scheduled_event.rs`
    // /// Guild scheduled event data, only included if `guild_scheduled_event_id` contains a valid guild scheduled event id.
    // pub guild_scheduled_event: Option<ApiGuildScheduledEvent>,
    /// [Guild invite flags](https://docs.discord.com/developers/resources/invite#invite-object-guild-invite-flags) for guild invites.
    pub flags: Option<InviteFlags>,
    /// The roles assigned to the user upon accepting the invite.
    pub roles: Option<Vec<ApiPartialRole>>,
}

/// An invite with its metadata, as listed by the routes of the invites of a channel or a guild.
///
/// See <https://docs.discord.com/developers/resources/invite#invite-metadata-object-invite-metadata-structure>
#[discord_type]
pub struct ApiInviteWithMetadata {
    /// The invite.
    #[serde(flatten)]
    pub invite: ApiInvite,
    /// Number of times this invite has been used.
    pub uses: u32,
    /// Max number of times this invite can be used.
    pub max_uses: u32,
    /// Duration (in seconds) after which the invite expires.
    pub max_age: u32,
    /// Whether this invite only grants temporary membership.
    pub temporary: bool,
    /// When this invite was created.
    pub created_at: Timestamp,
}

/// What an invite is for.
///
/// See <https://docs.discord.com/developers/resources/invite#invite-object-invite-types>
#[discord_enum(u8)]
pub enum InviteType {
    Guild = 0,
    GroupDm = 1,
    Friend = 2,
}

/// What a voice channel invite opens.
///
/// See <https://docs.discord.com/developers/resources/invite#invite-object-invite-target-types>
#[discord_enum(u8)]
pub enum InviteTargetType {
    Stream = 1,
    EmbeddedApplication = 2,
}

discord_bitflags! {
    /// Flags of a guild invite.
    ///
    /// See <https://docs.discord.com/developers/resources/invite#invite-object-guild-invite-flags>
    pub struct InviteFlags: u64 {
        /// This invite is a guest invite for a voice channel.
        const IS_GUEST_INVITE = 1 << 0;
    }
}

/// Query string of [`Route::InviteResolve`](crate::v10::routes::Route::InviteResolve).
///
/// See <https://docs.discord.com/developers/resources/invite#get-invite-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestInviteResolveQuery {
    /// Whether the invite should contain approximate member counts.
    pub with_counts: Option<bool>,
    /// The guild scheduled event to include with the invite.
    pub guild_scheduled_event_id: Option<ScheduledEventId>,
}
