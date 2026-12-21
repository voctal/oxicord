//! Poll types.

use jiff::Timestamp;
use oxicord_macros::{DiscordBuilder, discord_enum, discord_type};
use oxicord_snowflake::UserId;

use crate::v10::{emoji::ApiPartialEmoji, user::ApiUser};

/// A poll of a message.
///
/// See <https://docs.discord.com/developers/resources/poll#poll-object-poll-object-structure>
#[discord_type]
pub struct ApiPoll {
    /// The question of the poll. Only `text` is supported.
    pub question: ApiPollMedia,
    /// Each of the answers available in the poll.
    pub answers: Vec<ApiPollAnswer>,
    /// The time when the poll ends.
    ///
    /// `None` for non-expiring polls, which are not supported for now.
    #[nullable]
    pub expiry: Option<Timestamp>,
    /// Whether a user can select multiple answers.
    pub allow_multiselect: bool,
    /// The [layout type](https://docs.discord.com/developers/resources/poll#layout-type) of the poll.
    pub layout_type: PollLayoutType,
    /// The results of the poll.
    ///
    /// This value may not be sent: it means that the results are unknown, not that there are no results.
    pub results: Option<ApiPollResults>,
}

/// The content of a question or an answer of a poll.
///
/// `text` should always be sent. The question of a poll only supports `text` (max 300 characters),
/// and the answers support `text` (max 55 characters) and an optional `emoji`.
///
/// When creating a poll answer with an emoji, only send either the `id` (custom emoji) or `name` (default emoji).
///
/// See <https://docs.discord.com/developers/resources/poll#poll-media-object-poll-media-object-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiPollMedia {
    /// The text of the field.
    pub text: Option<String>,
    /// The emoji of the field.
    pub emoji: Option<ApiPartialEmoji>,
}

/// An answer of a poll.
///
/// See <https://docs.discord.com/developers/resources/poll#poll-answer-object-poll-answer-object-structure>
#[discord_type]
pub struct ApiPollAnswer {
    /// The id of the answer.
    ///
    /// Only sent as part of responses from Discord's API/Gateway. Ids are labels, they currently start at 1 and go up sequentially.
    pub answer_id: u32,
    /// The data of the answer.
    pub poll_media: ApiPollMedia,
}

/// The layout of a poll.
///
/// See <https://docs.discord.com/developers/resources/poll#layout-type>
#[discord_enum(u8)]
pub enum PollLayoutType {
    /// The default layout type.
    Default = 1,
}

/// The results of a poll.
///
/// While a poll is in progress, the results may not be perfectly accurate: they are
/// approximations, and the exact results are counted when the poll ends (`is_finalized`).
///
/// See <https://docs.discord.com/developers/resources/poll#poll-results-object-poll-results-object-structure>
#[discord_type]
pub struct ApiPollResults {
    /// Whether the votes have been precisely counted.
    pub is_finalized: bool,
    /// The counts for each answer.
    ///
    /// Answers without any vote may not be in this list.
    pub answer_counts: Vec<ApiPollAnswerCount>,
}

/// The number of votes for an answer of a poll.
///
/// See <https://docs.discord.com/developers/resources/poll#poll-results-object-poll-answer-count-object-structure>
#[discord_type]
pub struct ApiPollAnswerCount {
    /// The `answer_id`.
    pub id: u32,
    /// The number of votes for this answer.
    pub count: u32,
    /// Whether the current user voted for this answer.
    pub me_voted: bool,
}

/// A poll to create, sent in a message.
///
/// See <https://docs.discord.com/developers/resources/poll#poll-create-request-object-poll-create-request-object-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestPoll {
    /// The question of the poll. Only `text` is supported.
    pub question: ApiPollMedia,
    /// Each of the answers available in the poll, up to 10.
    pub answers: Vec<RestPollAnswer>,
    /// Number of hours the poll should be open for, up to 32 days.
    ///
    /// Defaults to `24`.
    pub duration: Option<u32>,
    /// Whether a user can select multiple answers.
    ///
    /// Defaults to `false`.
    pub allow_multiselect: Option<bool>,
    /// The [layout type](https://docs.discord.com/developers/resources/poll#layout-type) of the poll.
    ///
    /// Defaults to `DEFAULT`.
    pub layout_type: Option<PollLayoutType>,
}

/// An answer of a poll to create.
///
/// See <https://docs.discord.com/developers/resources/poll#poll-answer-object-poll-answer-object-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestPollAnswer {
    /// The data of the answer.
    pub poll_media: ApiPollMedia,
}

/// Query string of [`Route::GetAnswerVoters`](crate::v10::routes::Route::GetAnswerVoters).
///
/// See <https://docs.discord.com/developers/resources/poll#get-answer-voters-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestGetAnswerVotersQuery {
    /// Get users after this user id.
    pub after: Option<UserId>,
    /// Max number of users to return (1-100).
    ///
    /// Defaults to `25`.
    pub limit: Option<u8>,
}

/// Response of [`Route::GetAnswerVoters`](crate::v10::routes::Route::GetAnswerVoters).
///
/// See <https://docs.discord.com/developers/resources/poll#get-answer-voters-response-body>
#[discord_type]
pub struct RestGetAnswerVotersResponse {
    /// Users who voted for this answer.
    pub users: Vec<ApiUser>,
}
