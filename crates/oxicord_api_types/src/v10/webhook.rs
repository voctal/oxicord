//! Webhook types.
//!
//! The original response and the followup messages of an interaction use the webhook routes too:
//! `GetOriginalWebhookMessage`, `UpdateOriginalWebhookMessage`, `ExecuteWebhook`...

use oxicord_macros::{DiscordBuilder, discord_enum, discord_type};
use oxicord_snowflake::{ApplicationId, ChannelId, ForumTagId, GuildId, WebhookId};

use crate::v10::{
    channel::{MessageFlags, RestAllowedMentions, RestAttachment},
    components::ApiComponent,
    embeds::ApiEmbed,
    guild::ApiPartialGuild,
    poll::RestPoll,
    user::ApiUser,
};

/// A webhook, a low-effort way to post messages to channels.
///
/// See <https://docs.discord.com/developers/resources/webhook#webhook-object-webhook-structure>
#[discord_type]
pub struct ApiWebhook {
    /// The id of the webhook.
    pub id: WebhookId,
    /// The [type](https://docs.discord.com/developers/resources/webhook#webhook-object-webhook-types) of the webhook.
    #[serde(rename = "type")]
    pub kind: WebhookType,
    /// The guild id this webhook is for, if any.
    pub guild_id: Option<GuildId>,
    /// The channel id this webhook is for, if any.
    #[nullable]
    pub channel_id: Option<ChannelId>,
    /// The user this webhook was created by (not returned when getting a webhook with its token).
    pub user: Option<ApiUser>,
    /// The default name of the webhook.
    #[nullable]
    pub name: Option<String>,
    /// The default user avatar [hash](https://docs.discord.com/developers/reference#image-formatting) of the webhook.
    #[nullable]
    pub avatar: Option<String>,
    /// The secure token of the webhook (returned for Incoming Webhooks).
    pub token: Option<String>,
    /// The bot/OAuth2 application that created this webhook.
    #[nullable]
    pub application_id: Option<ApplicationId>,
    /// The guild of the channel that this webhook is following (returned for Channel Follower Webhooks).
    pub source_guild: Option<ApiPartialGuild>,
    /// The channel that this webhook is following (returned for Channel Follower Webhooks).
    pub source_channel: Option<ApiWebhookSourceChannel>,
    /// The url used for executing the webhook (returned by the webhooks OAuth2 flow).
    pub url: Option<String>,
}

/// The type of a webhook.
///
/// See <https://docs.discord.com/developers/resources/webhook#webhook-object-webhook-types>
#[discord_enum(u8)]
pub enum WebhookType {
    /// Incoming Webhooks can post messages to channels with a generated token.
    Incoming = 1,
    /// Channel Follower Webhooks are internal webhooks used with Channel Following to post new messages into channels.
    ChannelFollower = 2,
    /// Application webhooks are webhooks used with Interactions.
    Application = 3,
}

/// The channel followed by a Channel Follower webhook.
///
/// See <https://docs.discord.com/developers/resources/webhook#webhook-object-webhook-structure>
#[discord_type]
pub struct ApiWebhookSourceChannel {
    /// The id of the channel.
    pub id: ChannelId,
    /// The name of the channel.
    pub name: Option<String>,
}

/// Body of [`Route::CreateWebhook`](crate::v10::routes::Route::CreateWebhook).
///
/// See <https://docs.discord.com/developers/resources/webhook#create-webhook-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateWebhookBody {
    /// Name of the webhook (1-80 characters).
    ///
    /// Webhook names cannot be: 'clyde' or 'discord' (case-insensitive).
    pub name: String,
    /// Image for the default webhook avatar, as a [data URI](https://docs.discord.com/developers/reference#image-data).
    pub avatar: Option<Option<String>>,
}

/// Body of [`Route::UpdateWebhook`](crate::v10::routes::Route::UpdateWebhook).
///
/// See <https://docs.discord.com/developers/resources/webhook#modify-webhook-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateWebhookBody {
    /// The default name of the webhook.
    pub name: Option<String>,
    /// Image for the default webhook avatar, as a [data URI](https://docs.discord.com/developers/reference#image-data).
    pub avatar: Option<Option<String>>,
    /// The new channel id this webhook should be moved to.
    pub channel_id: Option<ChannelId>,
}

/// Body of [`Route::UpdateWebhookByToken`](crate::v10::routes::Route::UpdateWebhookByToken).
///
/// The channel of a webhook can not be changed with its token.
///
/// See <https://docs.discord.com/developers/resources/webhook#modify-webhook-with-token>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateWebhookByTokenBody {
    /// The default name of the webhook.
    pub name: Option<String>,
    /// Image for the default webhook avatar, as a [data URI](https://docs.discord.com/developers/reference#image-data).
    pub avatar: Option<Option<String>>,
}

/// Query string of [`Route::ExecuteWebhook`](crate::v10::routes::Route::ExecuteWebhook).
///
/// See <https://docs.discord.com/developers/resources/webhook#execute-webhook-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestExecuteWebhookQuery {
    /// Waits for server confirmation of message send before response, and returns the created message body (when `false` a message that is not saved does not return an error).
    ///
    /// Defaults to `false`.
    pub wait: Option<bool>,
    /// Send a message to the specified thread within a webhook's channel. The thread will automatically be unarchived.
    pub thread_id: Option<ChannelId>,
    /// Whether to respect the `components` field of the request. When enabled, allows application-owned webhooks to use all components and non-owned webhooks to use non-interactive components.
    ///
    /// Defaults to `false`.
    pub with_components: Option<bool>,
}

/// Body of [`Route::ExecuteWebhook`](crate::v10::routes::Route::ExecuteWebhook).
///
/// Files are sent next to this body, which is then the `payload_json` field of the form.
///
/// See <https://docs.discord.com/developers/resources/webhook#execute-webhook-jsonform-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestExecuteWebhookBody {
    /// The message contents (up to 2000 characters).
    ///
    /// At least one of `content`, `embeds`, `components`, `file[n]` or `poll` is required.
    pub content: Option<String>,
    /// Override the default username of the webhook.
    pub username: Option<String>,
    /// Override the default avatar of the webhook.
    pub avatar_url: Option<String>,
    /// `true` if this is a TTS message.
    pub tts: Option<bool>,
    /// Embedded `rich` content, up to 10 embeds.
    pub embeds: Option<Vec<ApiEmbed>>,
    /// Allowed mentions for the message.
    pub allowed_mentions: Option<RestAllowedMentions>,
    /// The components to include with the message.
    ///
    /// Application-owned webhooks can always send components. Non-application-owned webhooks cannot send interactive components, and the `with_components` query parameter must be set to `true` to send non-interactive components.
    pub components: Option<Vec<ApiComponent>>,
    /// Attachment objects with filename and description.
    pub attachments: Option<Vec<RestAttachment>>,
    /// [Message flags](https://docs.discord.com/developers/resources/message#message-object-message-flags) combined as a [bitfield](https://en.wikipedia.org/wiki/Bit_field) (only `SUPPRESS_EMBEDS`, `SUPPRESS_NOTIFICATIONS`, `IS_VOICE_MESSAGE`, and `IS_COMPONENTS_V2` can be set).
    pub flags: Option<MessageFlags>,
    /// Name of thread to create (requires the webhook channel to be a forum or media channel).
    pub thread_name: Option<String>,
    /// Array of tag ids to apply to the thread (requires the webhook channel to be a forum or media channel).
    pub applied_tags: Option<Vec<ForumTagId>>,
    /// A poll!
    pub poll: Option<RestPoll>,
}

impl_message_helpers!(RestExecuteWebhookBody);

/// Query string of [`Route::ExecuteSlackCompatibleWebhook`](crate::v10::routes::Route::ExecuteSlackCompatibleWebhook)
/// and [`Route::ExecuteGithubCompatibleWebhook`](crate::v10::routes::Route::ExecuteGithubCompatibleWebhook).
///
/// Their bodies are the ones of Slack and GitHub, so they are not part of these types.
///
/// See <https://docs.discord.com/developers/resources/webhook#execute-slackcompatible-webhook-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestExecuteCompatibleWebhookQuery {
    /// Id of the thread to send the message in.
    pub thread_id: Option<ChannelId>,
    /// Waits for server confirmation of message send before response (defaults to `true`; when `false` a message that is not saved does not return an error).
    pub wait: Option<bool>,
}

/// Query string of [`Route::GetWebhookMessage`](crate::v10::routes::Route::GetWebhookMessage),
/// [`Route::GetOriginalWebhookMessage`](crate::v10::routes::Route::GetOriginalWebhookMessage),
/// [`Route::DeleteWebhookMessage`](crate::v10::routes::Route::DeleteWebhookMessage) and
/// [`Route::DeleteOriginalWebhookMessage`](crate::v10::routes::Route::DeleteOriginalWebhookMessage).
///
/// See <https://docs.discord.com/developers/resources/webhook#get-webhook-message-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestGetWebhookMessageQuery {
    /// Id of the thread the message is in.
    pub thread_id: Option<ChannelId>,
}

/// Query string of [`Route::DeleteWebhookMessage`](crate::v10::routes::Route::DeleteWebhookMessage), the same as [`RestGetWebhookMessageQuery`].
pub type RestDeleteWebhookMessageQuery = RestGetWebhookMessageQuery;

/// Query string of [`Route::UpdateWebhookMessage`](crate::v10::routes::Route::UpdateWebhookMessage)
/// and [`Route::UpdateOriginalWebhookMessage`](crate::v10::routes::Route::UpdateOriginalWebhookMessage).
///
/// See <https://docs.discord.com/developers/resources/webhook#edit-webhook-message-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateWebhookMessageQuery {
    /// Id of the thread the message is in.
    pub thread_id: Option<ChannelId>,
    /// Whether to respect the `components` field of the request. When enabled, allows application-owned webhooks to use all components and non-owned webhooks to use non-interactive components.
    ///
    /// Defaults to `false`.
    pub with_components: Option<bool>,
}

/// Body of [`Route::UpdateWebhookMessage`](crate::v10::routes::Route::UpdateWebhookMessage)
/// and [`Route::UpdateOriginalWebhookMessage`](crate::v10::routes::Route::UpdateOriginalWebhookMessage).
///
/// Files are sent next to this body, which is then the `payload_json` field of the form.
///
/// See <https://docs.discord.com/developers/resources/webhook#edit-webhook-message-jsonform-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateWebhookMessageBody {
    /// The message contents (up to 2000 characters).
    pub content: Option<Option<String>>,
    /// Embedded `rich` content, up to 10 embeds.
    pub embeds: Option<Option<Vec<ApiEmbed>>>,
    /// [Message flags](https://docs.discord.com/developers/resources/message#message-object-message-flags) combined as a [bitfield](https://en.wikipedia.org/wiki/Bit_field) (only `IS_COMPONENTS_V2` can be set, and it can't be removed once set).
    pub flags: Option<Option<MessageFlags>>,
    /// Allowed mentions for the message.
    pub allowed_mentions: Option<Option<RestAllowedMentions>>,
    /// The components to include with the message.
    pub components: Option<Option<Vec<ApiComponent>>>,
    /// Attached files to keep and possible descriptions for new files.
    pub attachments: Option<Option<Vec<RestAttachment>>>,
    /// A poll! Polls can only be added when editing a deferred interaction response.
    pub poll: Option<Option<RestPoll>>,
}

impl_message_helpers!(nullable RestUpdateWebhookMessageBody);
