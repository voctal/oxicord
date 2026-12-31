//! Guild scheduled event types.

use std::collections::HashMap;

use jiff::Timestamp;
use rscord_macros::{DiscordBuilder, discord_enum, discord_type};
use rscord_snowflake::{
    AnyId, ChannelId, GuildId, ScheduledEventExceptionId, ScheduledEventId, UserId,
};

use crate::v10::{guild::ApiGuildMember, user::ApiUser};

/// A scheduled event in a guild.
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event#guild-scheduled-event-object-guild-scheduled-event-structure>
#[discord_type]
pub struct ApiGuildScheduledEvent {
    /// The id of the scheduled event.
    pub id: ScheduledEventId,
    /// The guild id which the scheduled event belongs to.
    pub guild_id: GuildId,
    /// The channel id in which the scheduled event will be hosted, or `None` if the entity type is [`GuildScheduledEventEntityType::External`].
    #[nullable]
    pub channel_id: Option<ChannelId>,
    /// The id of the user that created the scheduled event, `None` for the events created before October 25th, 2021.
    pub creator_id: Option<UserId>,
    /// The name of the scheduled event (1-100 characters).
    pub name: String,
    /// The description of the scheduled event (1-1000 characters).
    pub description: Option<String>,
    /// The time the scheduled event will start.
    pub scheduled_start_time: Timestamp,
    /// The time the scheduled event will end, required if the entity type is [`GuildScheduledEventEntityType::External`].
    #[nullable]
    pub scheduled_end_time: Option<Timestamp>,
    /// The privacy level of the scheduled event.
    pub privacy_level: GuildScheduledEventPrivacyLevel,
    /// The status of the scheduled event.
    pub status: GuildScheduledEventStatus,
    /// The type of the scheduled event.
    pub entity_type: GuildScheduledEventEntityType,
    /// The id of an entity associated with a guild scheduled event.
    #[nullable]
    pub entity_id: Option<AnyId>,
    /// Additional metadata for the guild scheduled event.
    #[nullable]
    pub entity_metadata: Option<ApiGuildScheduledEventEntityMetadata>,
    /// The user that created the scheduled event.
    pub creator: Option<ApiUser>,
    /// The number of users subscribed to the scheduled event.
    pub user_count: Option<u32>,
    /// The [cover image hash](https://docs.discord.com/developers/reference#image-formatting) of the scheduled event.
    pub image: Option<String>,
    /// The definition for how often this event should recur.
    #[nullable]
    pub recurrence_rule: Option<ApiGuildScheduledEventRecurrenceRule>,
    /// The occurrences of a recurring event that were changed or canceled.
    #[serde(default)]
    pub guild_scheduled_event_exceptions: Vec<ApiGuildScheduledEventException>,
}

/// Who can see a scheduled event.
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event#guild-scheduled-event-object-guild-scheduled-event-privacy-level>
#[discord_enum(u8)]
pub enum GuildScheduledEventPrivacyLevel {
    /// The scheduled event is only accessible to guild members.
    GuildOnly = 2,
}

/// Where a scheduled event takes place.
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event#guild-scheduled-event-object-guild-scheduled-event-entity-types>
#[discord_enum(u8)]
pub enum GuildScheduledEventEntityType {
    /// Undocumented.
    None = 0,
    /// In a stage channel.
    StageInstance = 1,
    /// In a voice channel.
    Voice = 2,
    /// Somewhere else, see [`ApiGuildScheduledEventEntityMetadata::location`].
    External = 3,
}

/// The status of a scheduled event.
///
/// Once status is set to `Completed` or `Canceled`, the status can no longer be updated.
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event#guild-scheduled-event-object-guild-scheduled-event-status>
#[discord_enum(u8)]
pub enum GuildScheduledEventStatus {
    Scheduled = 1,
    Active = 2,
    Completed = 3,
    Canceled = 4,
}

/// Additional metadata of a scheduled event.
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event#guild-scheduled-event-object-guild-scheduled-event-entity-metadata>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiGuildScheduledEventEntityMetadata {
    /// Location of the event (1-100 characters), required for the events with the type [`GuildScheduledEventEntityType::External`].
    pub location: Option<String>,
}

/// How often a scheduled event recurs, a subset of the iCalendar recurrence rule.
///
/// Discord only accepts some combinations of these fields.
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event#guild-scheduled-event-recurrence-rule-object>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiGuildScheduledEventRecurrenceRule {
    /// Starting time of the recurrence interval.
    pub start: Timestamp,
    /// How often the event occurs.
    pub frequency: GuildScheduledEventRecurrenceFrequency,
    /// The spacing between the events, defined by `frequency`.
    ///
    /// For example, a `Weekly` frequency and an interval of `2` is "every other week".
    pub interval: u32,
    /// Ending time of the recurrence interval. It can't be set by apps.
    pub end: Option<Timestamp>,
    /// Set of specific days within a week for the event to recur on.
    pub by_weekday: Option<Vec<GuildScheduledEventRecurrenceWeekday>>,
    /// List of specific days within a specific week (1-5) to recur on.
    pub by_n_weekday: Option<Vec<ApiGuildScheduledEventRecurrenceNWeekday>>,
    /// Set of specific months to recur on (1-12).
    pub by_month: Option<Vec<u8>>,
    /// Set of specific dates within a month to recur on.
    pub by_month_day: Option<Vec<i8>>,
    /// Set of days within a year to recur on (1-364). It can't be set by apps.
    pub by_year_day: Option<Vec<i16>>,
    /// The total amount of times that the event is allowed to recur before stopping. It can't be set by apps.
    pub count: Option<u32>,
}

/// The frequency of an [`ApiGuildScheduledEventRecurrenceRule`].
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event#guild-scheduled-event-recurrence-rule-object-guild-scheduled-event-recurrence-rule-frequency>
#[discord_enum(u8)]
pub enum GuildScheduledEventRecurrenceFrequency {
    Yearly = 0,
    Monthly = 1,
    Weekly = 2,
    Daily = 3,
}

/// A day of an [`ApiGuildScheduledEventRecurrenceRule`].
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event#guild-scheduled-event-recurrence-rule-object-guild-scheduled-event-recurrence-rule-weekday>
#[discord_enum(u8)]
pub enum GuildScheduledEventRecurrenceWeekday {
    Monday = 0,
    Tuesday = 1,
    Wednesday = 2,
    Thursday = 3,
    Friday = 4,
    Saturday = 5,
    Sunday = 6,
}

/// A day of a specific week of a month.
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event#guild-scheduled-event-recurrence-rule-object-guild-scheduled-event-recurrence-rule-nweekday-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiGuildScheduledEventRecurrenceNWeekday {
    /// The week to reoccur on (1-5).
    pub n: u8,
    /// The day within the week to reoccur on.
    pub day: GuildScheduledEventRecurrenceWeekday,
}

/// A change to a single occurrence of a recurring scheduled event.
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event>
#[discord_type]
pub struct ApiGuildScheduledEventException {
    /// The id of the scheduled event this exception belongs to.
    pub event_id: ScheduledEventId,
    /// The id of the exception.
    pub event_exception_id: ScheduledEventExceptionId,
    /// The overridden start time of this occurrence.
    #[nullable]
    pub scheduled_start_time: Option<Timestamp>,
    /// The overridden end time of this occurrence.
    #[nullable]
    pub scheduled_end_time: Option<Timestamp>,
    /// Whether this occurrence is canceled.
    pub is_canceled: bool,
}

/// A user subscribed to a scheduled event.
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event#guild-scheduled-event-user-object-guild-scheduled-event-user-structure>
#[discord_type]
pub struct ApiGuildScheduledEventUser {
    /// The scheduled event id which the user subscribed to.
    pub guild_scheduled_event_id: ScheduledEventId,
    /// The occurrence the user responded to, if it isn't for the whole event.
    pub guild_scheduled_event_exception_id: Option<ScheduledEventExceptionId>,
    /// The id of the user. Undocumented.
    pub user_id: Option<UserId>,
    /// The user which subscribed to an event.
    pub user: Option<ApiUser>,
    /// The guild member data for this user, if any and if it was requested.
    pub member: Option<ApiGuildMember>,
    /// The response of the user. Undocumented.
    pub response: Option<GuildScheduledEventUserResponse>,
}

/// What a user answered to a scheduled event. Undocumented.
#[discord_enum(u8)]
pub enum GuildScheduledEventUserResponse {
    Uninterested = 0,
    Interested = 1,
}

/// Query string of [`Route::ListGuildScheduledEvents`](crate::v10::routes::Route::ListGuildScheduledEvents).
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event#list-scheduled-events-for-guild-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestListGuildScheduledEventsQuery {
    /// Include the number of users subscribed to each event.
    pub with_user_count: Option<bool>,
}

/// Query string of [`Route::GetGuildScheduledEvent`](crate::v10::routes::Route::GetGuildScheduledEvent).
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event#get-guild-scheduled-event-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestGetGuildScheduledEventQuery {
    /// Include the number of users subscribed to this event.
    pub with_user_count: Option<bool>,
}

/// Body of [`Route::CreateGuildScheduledEvent`](crate::v10::routes::Route::CreateGuildScheduledEvent).
///
/// A guild can have a maximum of 100 events with `Scheduled` or `Active` status at any time.
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event#create-guild-scheduled-event-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateGuildScheduledEventBody {
    /// The name of the scheduled event.
    pub name: String,
    /// The privacy level of the scheduled event.
    pub privacy_level: GuildScheduledEventPrivacyLevel,
    /// The time to schedule the scheduled event.
    pub scheduled_start_time: Timestamp,
    /// The entity type of the scheduled event.
    pub entity_type: GuildScheduledEventEntityType,
    /// The channel id of the scheduled event. Required unless the entity type is [`GuildScheduledEventEntityType::External`].
    pub channel_id: Option<ChannelId>,
    /// The entity metadata of the scheduled event. Required if the entity type is [`GuildScheduledEventEntityType::External`].
    pub entity_metadata: Option<ApiGuildScheduledEventEntityMetadata>,
    /// The time when the scheduled event is scheduled to end. Required if the entity type is [`GuildScheduledEventEntityType::External`].
    pub scheduled_end_time: Option<Timestamp>,
    /// The description of the scheduled event.
    pub description: Option<String>,
    /// The cover image of the scheduled event, as [image data](https://docs.discord.com/developers/reference#image-data).
    pub image: Option<String>,
    /// The definition for how often this event should recur.
    pub recurrence_rule: Option<ApiGuildScheduledEventRecurrenceRule>,
}

/// Body of [`Route::UpdateGuildScheduledEvent`](crate::v10::routes::Route::UpdateGuildScheduledEvent).
///
/// To start or end an event, use this with a `status`.
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event#modify-guild-scheduled-event-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateGuildScheduledEventBody {
    /// The channel id of the scheduled event, `null` if changing the entity type to [`GuildScheduledEventEntityType::External`].
    pub channel_id: Option<Option<ChannelId>>,
    /// The entity metadata of the scheduled event.
    pub entity_metadata: Option<Option<ApiGuildScheduledEventEntityMetadata>>,
    /// The name of the scheduled event.
    pub name: Option<String>,
    /// The privacy level of the scheduled event.
    pub privacy_level: Option<GuildScheduledEventPrivacyLevel>,
    /// The time to schedule the scheduled event.
    pub scheduled_start_time: Option<Timestamp>,
    /// The time when the scheduled event is scheduled to end.
    pub scheduled_end_time: Option<Timestamp>,
    /// The description of the scheduled event.
    pub description: Option<Option<String>>,
    /// The entity type of the scheduled event.
    pub entity_type: Option<GuildScheduledEventEntityType>,
    /// The status of the scheduled event.
    pub status: Option<GuildScheduledEventStatus>,
    /// The cover image of the scheduled event, as [image data](https://docs.discord.com/developers/reference#image-data).
    pub image: Option<Option<String>>,
    /// The definition for how often this event should recur.
    pub recurrence_rule: Option<Option<ApiGuildScheduledEventRecurrenceRule>>,
}

/// Body of [`Route::CreateGuildScheduledEventException`](crate::v10::routes::Route::CreateGuildScheduledEventException).
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateGuildScheduledEventExceptionBody {
    /// The original start time of the occurrence to change.
    pub original_scheduled_start_time: Timestamp,
    /// The new start time of this occurrence.
    pub scheduled_start_time: Option<Timestamp>,
    /// The new end time of this occurrence.
    pub scheduled_end_time: Option<Timestamp>,
    /// Whether this occurrence is canceled.
    pub is_canceled: Option<bool>,
}

/// Body of [`Route::UpdateGuildScheduledEventException`](crate::v10::routes::Route::UpdateGuildScheduledEventException).
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateGuildScheduledEventExceptionBody {
    /// The new start time of this occurrence.
    pub scheduled_start_time: Option<Option<Timestamp>>,
    /// The new end time of this occurrence.
    pub scheduled_end_time: Option<Option<Timestamp>>,
    /// Whether this occurrence is canceled.
    pub is_canceled: Option<bool>,
}

/// Query string of [`Route::ListGuildScheduledEventUsers`](crate::v10::routes::Route::ListGuildScheduledEventUsers)
/// and [`Route::ListGuildScheduledEventExceptionUsers`](crate::v10::routes::Route::ListGuildScheduledEventExceptionUsers).
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event#get-guild-scheduled-event-users-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestListGuildScheduledEventUsersQuery {
    /// Number of users to return (up to maximum 100, defaults to 100).
    pub limit: Option<u8>,
    /// Include guild member data if it exists.
    pub with_member: Option<bool>,
    /// Consider only users before the given user id.
    pub before: Option<UserId>,
    /// Consider only users after the given user id.
    pub after: Option<UserId>,
}

/// Query string of [`Route::ListGuildScheduledEventExceptionUsers`](crate::v10::routes::Route::ListGuildScheduledEventExceptionUsers),
/// the same as [`RestListGuildScheduledEventUsersQuery`].
pub type RestListGuildScheduledEventExceptionUsersQuery = RestListGuildScheduledEventUsersQuery;

/// Query string of [`Route::CountGuildScheduledEventUsers`](crate::v10::routes::Route::CountGuildScheduledEventUsers).
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCountGuildScheduledEventUsersQuery {
    /// The occurrences to count the users of.
    pub guild_scheduled_event_exception_ids: Option<Vec<ScheduledEventExceptionId>>,
}

/// Response of [`Route::CountGuildScheduledEventUsers`](crate::v10::routes::Route::CountGuildScheduledEventUsers).
///
/// See <https://docs.discord.com/developers/resources/guild-scheduled-event>
#[discord_type]
pub struct RestCountGuildScheduledEventUsersResponse {
    /// The number of users subscribed to the event.
    pub guild_scheduled_event_count: u32,
    /// The number of users subscribed to each requested occurrence.
    #[serde(default)]
    pub guild_scheduled_event_exception_counts: HashMap<ScheduledEventExceptionId, u32>,
}
