//! AUTO-GENERATED, DO NOT EDIT MANUALLY

use std::fmt::{Display, Formatter, Result as FmtResult};

use rscord_snowflake::*;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum Route<'a> {
    /// `PATCH /guilds/{guild_id}/requests/{request_id}`
    ActionGuildJoinRequest {
        guild_id: GuildId,
        request_id: JoinRequestId,
    },
    /// `PUT /channels/{channel_id}/recipients/{user_id}`
    AddGroupDmUser {
        channel_id: ChannelId,
        user_id: UserId,
    },
    /// `PUT /guilds/{guild_id}/members/{user_id}`
    AddGuildMember {
        guild_id: GuildId,
        user_id: UserId,
    },
    /// `PUT /guilds/{guild_id}/members/{user_id}/roles/{role_id}`
    AddGuildMemberRole {
        guild_id: GuildId,
        user_id: UserId,
        role_id: RoleId,
    },
    /// `PUT /invites/{code}/target-users/{user_id}`
    AddInviteTargetUser {
        code: &'a str,
        user_id: UserId,
    },
    /// `PUT /lobbies/{lobby_id}/members/{user_id}`
    AddLobbyMember {
        lobby_id: LobbyId,
        user_id: UserId,
    },
    /// `PUT /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/@me`
    AddMyMessageReaction {
        channel_id: ChannelId,
        message_id: MessageId,
        emoji_name: &'a str,
    },
    /// `PUT /channels/{channel_id}/thread-members/{user_id}`
    AddThreadMember {
        channel_id: ChannelId,
        user_id: UserId,
    },
    /// `GET /applications/{application_id}/activity-instances/{instance_id}`
    ApplicationsGetActivityInstance {
        application_id: ApplicationId,
        instance_id: &'a str,
    },
    /// `PUT /guilds/{guild_id}/bans/{user_id}`
    BanUserFromGuild {
        guild_id: GuildId,
        user_id: UserId,
    },
    /// `POST /invites/{code}/target-users/bulk-add`
    BulkAddInviteTargetUsers {
        code: &'a str,
    },
    /// `POST /guilds/{guild_id}/bulk-ban`
    BulkBanUsersFromGuild {
        guild_id: GuildId,
    },
    /// `POST /channels/{channel_id}/messages/bulk-delete`
    BulkDeleteMessages {
        channel_id: ChannelId,
    },
    /// `POST /invites/{code}/target-users/bulk-delete`
    BulkRemoveInviteTargetUsers {
        code: &'a str,
    },
    /// `PUT /applications/{application_id}/commands`
    BulkSetApplicationCommands {
        application_id: ApplicationId,
    },
    /// `PUT /applications/{application_id}/guilds/{guild_id}/commands`
    BulkSetGuildApplicationCommands {
        application_id: ApplicationId,
        guild_id: GuildId,
    },
    /// `PATCH /guilds/{guild_id}/channels`
    BulkUpdateGuildChannels {
        guild_id: GuildId,
    },
    /// `PATCH /guilds/{guild_id}/roles`
    BulkUpdateGuildRoles {
        guild_id: GuildId,
    },
    /// `POST /lobbies/{lobby_id}/members/bulk`
    BulkUpdateLobbyMembers {
        lobby_id: LobbyId,
    },
    /// `POST /applications/{application_id}/entitlements/{entitlement_id}/consume`
    ConsumeEntitlement {
        application_id: ApplicationId,
        entitlement_id: EntitlementId,
    },
    /// `GET /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/users/counts`
    CountGuildScheduledEventUsers {
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
    },
    /// `POST /applications/{application_id}/commands`
    CreateApplicationCommand {
        application_id: ApplicationId,
    },
    /// `POST /applications/{application_id}/emojis`
    CreateApplicationEmoji {
        application_id: ApplicationId,
    },
    /// `POST /guilds/{guild_id}/auto-moderation/rules`
    CreateAutoModerationRule {
        guild_id: GuildId,
    },
    /// `POST /channels/{channel_id}/invites`
    CreateChannelInvite {
        channel_id: ChannelId,
    },
    /// `POST /users/@me/channels`
    CreateDm,
    /// `POST /applications/{application_id}/entitlements`
    CreateEntitlement {
        application_id: ApplicationId,
    },
    /// `POST /applications/{application_id}/guilds/{guild_id}/commands`
    CreateGuildApplicationCommand {
        application_id: ApplicationId,
        guild_id: GuildId,
    },
    /// `POST /guilds/{guild_id}/channels`
    CreateGuildChannel {
        guild_id: GuildId,
    },
    /// `POST /guilds/{guild_id}/emojis`
    CreateGuildEmoji {
        guild_id: GuildId,
    },
    /// `POST /guilds/{guild_id}/roles`
    CreateGuildRole {
        guild_id: GuildId,
    },
    /// `POST /guilds/{guild_id}/scheduled-events`
    CreateGuildScheduledEvent {
        guild_id: GuildId,
    },
    /// `POST /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/exceptions`
    CreateGuildScheduledEventException {
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
    },
    /// `POST /guilds/{guild_id}/soundboard-sounds`
    CreateGuildSoundboardSound {
        guild_id: GuildId,
    },
    /// `POST /guilds/{guild_id}/stickers`
    CreateGuildSticker {
        guild_id: GuildId,
    },
    /// `POST /guilds/{guild_id}/templates`
    CreateGuildTemplate {
        guild_id: GuildId,
    },
    /// `POST /interactions/{interaction_id}/{interaction_token}/callback`
    CreateInteractionResponse {
        interaction_id: InteractionId,
        interaction_token: &'a str,
    },
    /// `POST /lobbies/{lobby_id}/members/@me/invites`
    CreateLinkedLobbyGuildInviteForSelf {
        lobby_id: LobbyId,
    },
    /// `POST /lobbies/{lobby_id}/members/{user_id}/invites`
    CreateLinkedLobbyGuildInviteForUser {
        lobby_id: LobbyId,
        user_id: UserId,
    },
    /// `POST /lobbies`
    CreateLobby,
    /// `POST /lobbies/{lobby_id}/messages`
    CreateLobbyMessage {
        lobby_id: LobbyId,
    },
    /// `POST /channels/{channel_id}/messages`
    CreateMessage {
        channel_id: ChannelId,
    },
    /// `PUT /lobbies`
    CreateOrJoinLobby,
    /// `PUT /channels/{channel_id}/messages/pins/{message_id}`
    CreatePin {
        channel_id: ChannelId,
        message_id: MessageId,
    },
    /// `POST /stage-instances`
    CreateStageInstance,
    /// `POST /channels/{channel_id}/threads`
    CreateThread {
        channel_id: ChannelId,
    },
    /// `POST /channels/{channel_id}/messages/{message_id}/threads`
    CreateThreadFromMessage {
        channel_id: ChannelId,
        message_id: MessageId,
    },
    /// `POST /channels/{channel_id}/webhooks`
    CreateWebhook {
        channel_id: ChannelId,
    },
    /// `POST /channels/{channel_id}/messages/{message_id}/crosspost`
    CrosspostMessage {
        channel_id: ChannelId,
        message_id: MessageId,
    },
    /// `DELETE /channels/{channel_id}/messages/{message_id}/reactions`
    DeleteAllMessageReactions {
        channel_id: ChannelId,
        message_id: MessageId,
    },
    /// `DELETE /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}`
    DeleteAllMessageReactionsByEmoji {
        channel_id: ChannelId,
        message_id: MessageId,
        emoji_name: &'a str,
    },
    /// `DELETE /applications/{application_id}/commands/{command_id}`
    DeleteApplicationCommand {
        application_id: ApplicationId,
        command_id: CommandId,
    },
    /// `DELETE /applications/{application_id}/emojis/{emoji_id}`
    DeleteApplicationEmoji {
        application_id: ApplicationId,
        emoji_id: EmojiId,
    },
    /// `DELETE /users/@me/applications/{application_id}/role-connection`
    DeleteApplicationUserRoleConnection {
        application_id: ApplicationId,
    },
    /// `DELETE /guilds/{guild_id}/auto-moderation/rules/{rule_id}`
    DeleteAutoModerationRule {
        guild_id: GuildId,
        rule_id: AutoModerationRuleId,
    },
    /// `DELETE /channels/{channel_id}`
    DeleteChannel {
        channel_id: ChannelId,
    },
    /// `DELETE /channels/{channel_id}/permissions/{overwrite_id}`
    DeleteChannelPermissionOverwrite {
        channel_id: ChannelId,
        overwrite_id: AnyId,
    },
    /// `DELETE /applications/{application_id}/entitlements/{entitlement_id}`
    DeleteEntitlement {
        application_id: ApplicationId,
        entitlement_id: EntitlementId,
    },
    /// `DELETE /channels/{channel_id}/recipients/{user_id}`
    DeleteGroupDmUser {
        channel_id: ChannelId,
        user_id: UserId,
    },
    /// `DELETE /applications/{application_id}/guilds/{guild_id}/commands/{command_id}`
    DeleteGuildApplicationCommand {
        application_id: ApplicationId,
        guild_id: GuildId,
        command_id: CommandId,
    },
    /// `DELETE /guilds/{guild_id}/emojis/{emoji_id}`
    DeleteGuildEmoji {
        guild_id: GuildId,
        emoji_id: EmojiId,
    },
    /// `DELETE /guilds/{guild_id}/integrations/{integration_id}`
    DeleteGuildIntegration {
        guild_id: GuildId,
        integration_id: IntegrationId,
    },
    /// `DELETE /guilds/{guild_id}/members/{user_id}`
    DeleteGuildMember {
        guild_id: GuildId,
        user_id: UserId,
    },
    /// `DELETE /guilds/{guild_id}/members/{user_id}/roles/{role_id}`
    DeleteGuildMemberRole {
        guild_id: GuildId,
        user_id: UserId,
        role_id: RoleId,
    },
    /// `DELETE /guilds/{guild_id}/roles/{role_id}`
    DeleteGuildRole {
        guild_id: GuildId,
        role_id: RoleId,
    },
    /// `DELETE /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}`
    DeleteGuildScheduledEvent {
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
    },
    /// `DELETE /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/exceptions/{exception_id}`
    DeleteGuildScheduledEventException {
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
        exception_id: ScheduledEventExceptionId,
    },
    /// `DELETE /guilds/{guild_id}/soundboard-sounds/{sound_id}`
    DeleteGuildSoundboardSound {
        guild_id: GuildId,
        sound_id: SoundboardSoundId,
    },
    /// `DELETE /guilds/{guild_id}/stickers/{sticker_id}`
    DeleteGuildSticker {
        guild_id: GuildId,
        sticker_id: StickerId,
    },
    /// `DELETE /guilds/{guild_id}/templates/{code}`
    DeleteGuildTemplate {
        guild_id: GuildId,
        code: &'a str,
    },
    /// `DELETE /lobbies/{lobby_id}`
    DeleteLobby {
        lobby_id: LobbyId,
    },
    /// `DELETE /lobbies/{lobby_id}/members/{user_id}`
    DeleteLobbyMember {
        lobby_id: LobbyId,
        user_id: UserId,
    },
    /// `DELETE /channels/{channel_id}/messages/{message_id}`
    DeleteMessage {
        channel_id: ChannelId,
        message_id: MessageId,
    },
    /// `DELETE /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/@me`
    DeleteMyMessageReaction {
        channel_id: ChannelId,
        message_id: MessageId,
        emoji_name: &'a str,
    },
    /// `DELETE /webhooks/{webhook_id}/{webhook_token}/messages/@original`
    DeleteOriginalWebhookMessage {
        webhook_id: WebhookId,
        webhook_token: &'a str,
    },
    /// `DELETE /channels/{channel_id}/messages/pins/{message_id}`
    DeletePin {
        channel_id: ChannelId,
        message_id: MessageId,
    },
    /// `DELETE /stage-instances/{channel_id}`
    DeleteStageInstance {
        channel_id: ChannelId,
    },
    /// `DELETE /channels/{channel_id}/thread-members/{user_id}`
    DeleteThreadMember {
        channel_id: ChannelId,
        user_id: UserId,
    },
    /// `DELETE /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/{user_id}`
    DeleteUserMessageReaction {
        channel_id: ChannelId,
        message_id: MessageId,
        emoji_name: &'a str,
        user_id: UserId,
    },
    /// `DELETE /webhooks/{webhook_id}`
    DeleteWebhook {
        webhook_id: WebhookId,
    },
    /// `DELETE /webhooks/{webhook_id}/{webhook_token}`
    DeleteWebhookByToken {
        webhook_id: WebhookId,
        webhook_token: &'a str,
    },
    /// `DELETE /webhooks/{webhook_id}/{webhook_token}/messages/{message_id}`
    DeleteWebhookMessage {
        webhook_id: WebhookId,
        webhook_token: &'a str,
        message_id: MessageId,
    },
    /// `PUT /channels/{channel_id}/pins/{message_id}`
    DeprecatedCreatePin {
        channel_id: ChannelId,
        message_id: MessageId,
    },
    /// `DELETE /channels/{channel_id}/pins/{message_id}`
    DeprecatedDeletePin {
        channel_id: ChannelId,
        message_id: MessageId,
    },
    /// `GET /channels/{channel_id}/pins`
    DeprecatedListPins {
        channel_id: ChannelId,
    },
    /// `PATCH /lobbies/{lobby_id}`
    EditLobby {
        lobby_id: LobbyId,
    },
    /// `PATCH /lobbies/{lobby_id}/channel-linking`
    EditLobbyChannelLink {
        lobby_id: LobbyId,
    },
    /// `POST /webhooks/{webhook_id}/{webhook_token}/github`
    ExecuteGithubCompatibleWebhook {
        webhook_id: WebhookId,
        webhook_token: &'a str,
    },
    /// `POST /webhooks/{webhook_id}/{webhook_token}/slack`
    ExecuteSlackCompatibleWebhook {
        webhook_id: WebhookId,
        webhook_token: &'a str,
    },
    /// `POST /webhooks/{webhook_id}/{webhook_token}`
    ExecuteWebhook {
        webhook_id: WebhookId,
        webhook_token: &'a str,
    },
    /// `POST /channels/{channel_id}/followers`
    FollowChannel {
        channel_id: ChannelId,
    },
    /// `GET /guilds/{guild_id}/threads/active`
    GetActiveGuildThreads {
        guild_id: GuildId,
    },
    /// `GET /channels/{channel_id}/polls/{message_id}/answers/{answer_id}`
    GetAnswerVoters {
        channel_id: ChannelId,
        message_id: MessageId,
        answer_id: u8,
    },
    /// `GET /applications/{application_id}`
    GetApplication {
        application_id: ApplicationId,
    },
    /// `GET /applications/{application_id}/commands/{command_id}`
    GetApplicationCommand {
        application_id: ApplicationId,
        command_id: CommandId,
    },
    /// `GET /applications/{application_id}/emojis/{emoji_id}`
    GetApplicationEmoji {
        application_id: ApplicationId,
        emoji_id: EmojiId,
    },
    /// `GET /applications/{application_id}/role-connections/metadata`
    GetApplicationRoleConnectionsMetadata {
        application_id: ApplicationId,
    },
    /// `GET /users/@me/applications/{application_id}/role-connection`
    GetApplicationUserRoleConnection {
        application_id: ApplicationId,
    },
    /// `GET /guilds/{guild_id}/auto-moderation/rules/{rule_id}`
    GetAutoModerationRule {
        guild_id: GuildId,
        rule_id: AutoModerationRuleId,
    },
    /// `GET /gateway/bot`
    GetBotGateway,
    /// `GET /channels/{channel_id}`
    GetChannel {
        channel_id: ChannelId,
    },
    /// `GET /channels/{channel_id}/permissions/member/{user_id}`
    GetChannelMemberPermissions {
        channel_id: ChannelId,
        user_id: UserId,
    },
    /// `GET /channels/{channel_id}/permissions/role/{role_id}`
    GetChannelRolePermissions {
        channel_id: ChannelId,
        role_id: RoleId,
    },
    /// `GET /users/@me/applications/{application_id}/entitlements`
    GetCurrentUserApplicationEntitlements {
        application_id: ApplicationId,
    },
    /// `GET /applications/{application_id}/entitlements/{entitlement_id}`
    GetEntitlement {
        application_id: ApplicationId,
        entitlement_id: EntitlementId,
    },
    /// `GET /applications/{application_id}/entitlements`
    GetEntitlements {
        application_id: ApplicationId,
    },
    /// `GET /gateway`
    GetGateway,
    /// `GET /guilds/{guild_id}`
    GetGuild {
        guild_id: GuildId,
    },
    /// `GET /applications/{application_id}/guilds/{guild_id}/commands/{command_id}`
    GetGuildApplicationCommand {
        application_id: ApplicationId,
        guild_id: GuildId,
        command_id: CommandId,
    },
    /// `GET /applications/{application_id}/guilds/{guild_id}/commands/{command_id}/permissions`
    GetGuildApplicationCommandPermissions {
        application_id: ApplicationId,
        guild_id: GuildId,
        command_id: CommandId,
    },
    /// `GET /guilds/{guild_id}/bans/{user_id}`
    GetGuildBan {
        guild_id: GuildId,
        user_id: UserId,
    },
    /// `GET /guilds/{guild_id}/emojis/{emoji_id}`
    GetGuildEmoji {
        guild_id: GuildId,
        emoji_id: EmojiId,
    },
    /// `GET /guilds/{guild_id}/requests`
    GetGuildJoinRequests {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/members/{user_id}`
    GetGuildMember {
        guild_id: GuildId,
        user_id: UserId,
    },
    /// `GET /guilds/{guild_id}/permissions/member/{user_id}`
    GetGuildMemberPermissions {
        guild_id: GuildId,
        user_id: UserId,
    },
    /// `GET /guilds/{guild_id}/new-member-welcome`
    GetGuildNewMemberWelcome {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/preview`
    GetGuildPreview {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/roles/{role_id}`
    GetGuildRole {
        guild_id: GuildId,
        role_id: RoleId,
    },
    /// `GET /guilds/{guild_id}/permissions/role/{role_id}`
    GetGuildRolePermissions {
        guild_id: GuildId,
        role_id: RoleId,
    },
    /// `GET /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}`
    GetGuildScheduledEvent {
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
    },
    /// `GET /guilds/{guild_id}/soundboard-sounds/{sound_id}`
    GetGuildSoundboardSound {
        guild_id: GuildId,
        sound_id: SoundboardSoundId,
    },
    /// `GET /guilds/{guild_id}/stickers/{sticker_id}`
    GetGuildSticker {
        guild_id: GuildId,
        sticker_id: StickerId,
    },
    /// `GET /guilds/templates/{code}`
    GetGuildTemplate {
        code: &'a str,
    },
    /// `GET /guilds/{guild_id}/vanity-url`
    GetGuildVanityUrl {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/webhooks`
    GetGuildWebhooks {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/welcome-screen`
    GetGuildWelcomeScreen {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/widget.json`
    GetGuildWidget {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/widget.png`
    GetGuildWidgetPng {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/widget`
    GetGuildWidgetSettings {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/onboarding`
    GetGuildsOnboarding {
        guild_id: GuildId,
    },
    /// `GET /invites/{code}/target-users`
    GetInviteTargetUsers {
        code: &'a str,
    },
    /// `GET /invites/{code}/target-users/job-status`
    GetInviteTargetUsersJobStatus {
        code: &'a str,
    },
    /// `GET /lobbies/{lobby_id}`
    GetLobby {
        lobby_id: LobbyId,
    },
    /// `GET /lobbies/{lobby_id}/messages`
    GetLobbyMessages {
        lobby_id: LobbyId,
    },
    /// `GET /channels/{channel_id}/messages/{message_id}`
    GetMessage {
        channel_id: ChannelId,
        message_id: MessageId,
    },
    /// `GET /applications/@me`
    GetMyApplication,
    /// `GET /users/@me/guilds/{guild_id}/member`
    GetMyGuildMember {
        guild_id: GuildId,
    },
    /// `GET /oauth2/applications/@me`
    GetMyOauth2Application,
    /// `GET /oauth2/@me`
    GetMyOauth2Authorization,
    /// `GET /users/@me`
    GetMyUser,
    /// `GET /oauth2/userinfo`
    GetOpenidConnectUserinfo,
    /// `GET /webhooks/{webhook_id}/{webhook_token}/messages/@original`
    GetOriginalWebhookMessage {
        webhook_id: WebhookId,
        webhook_token: &'a str,
    },
    /// `GET /oauth2/keys`
    GetPublicKeys,
    /// `GET /guilds/{guild_id}/voice-states/@me`
    GetSelfVoiceState {
        guild_id: GuildId,
    },
    /// `GET /skus/{sku_id}/subscriptions/{subscription_id}`
    GetSkuSubscription {
        sku_id: SkuId,
        subscription_id: SubscriptionId,
    },
    /// `GET /skus/{sku_id}/subscriptions`
    GetSkuSubscriptions {
        sku_id: SkuId,
    },
    /// `GET /soundboard-default-sounds`
    GetSoundboardDefaultSounds,
    /// `GET /stage-instances/{channel_id}`
    GetStageInstance {
        channel_id: ChannelId,
    },
    /// `GET /stickers/{sticker_id}`
    GetSticker {
        sticker_id: StickerId,
    },
    /// `GET /sticker-packs/{pack_id}`
    GetStickerPack {
        pack_id: StickerPackId,
    },
    /// `GET /channels/{channel_id}/thread-members/{user_id}`
    GetThreadMember {
        channel_id: ChannelId,
        user_id: UserId,
    },
    /// `GET /users/{user_id}`
    GetUser {
        user_id: UserId,
    },
    /// `GET /guilds/{guild_id}/voice-states/{user_id}`
    GetVoiceState {
        guild_id: GuildId,
        user_id: UserId,
    },
    /// `GET /webhooks/{webhook_id}`
    GetWebhook {
        webhook_id: WebhookId,
    },
    /// `GET /webhooks/{webhook_id}/{webhook_token}`
    GetWebhookByToken {
        webhook_id: WebhookId,
        webhook_token: &'a str,
    },
    /// `GET /webhooks/{webhook_id}/{webhook_token}/messages/{message_id}`
    GetWebhookMessage {
        webhook_id: WebhookId,
        webhook_token: &'a str,
        message_id: MessageId,
    },
    /// `GET /guilds/{guild_id}/roles/member-counts`
    GuildRoleMemberCounts {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/messages/search`
    GuildSearch {
        guild_id: GuildId,
    },
    /// `GET /invites/{code}`
    InviteResolve {
        code: &'a str,
    },
    /// `DELETE /invites/{code}`
    InviteRevoke {
        code: &'a str,
    },
    /// `PUT /channels/{channel_id}/thread-members/@me`
    JoinThread {
        channel_id: ChannelId,
    },
    /// `DELETE /users/@me/guilds/{guild_id}`
    LeaveGuild {
        guild_id: GuildId,
    },
    /// `DELETE /lobbies/{lobby_id}/members/@me`
    LeaveLobby {
        lobby_id: LobbyId,
    },
    /// `DELETE /channels/{channel_id}/thread-members/@me`
    LeaveThread {
        channel_id: ChannelId,
    },
    /// `GET /applications/{application_id}/commands`
    ListApplicationCommands {
        application_id: ApplicationId,
    },
    /// `GET /applications/{application_id}/emojis`
    ListApplicationEmojis {
        application_id: ApplicationId,
    },
    /// `GET /guilds/{guild_id}/auto-moderation/rules`
    ListAutoModerationRules {
        guild_id: GuildId,
    },
    /// `GET /channels/{channel_id}/invites`
    ListChannelInvites {
        channel_id: ChannelId,
    },
    /// `GET /channels/{channel_id}/webhooks`
    ListChannelWebhooks {
        channel_id: ChannelId,
    },
    /// `GET /applications/{application_id}/guilds/{guild_id}/commands/permissions`
    ListGuildApplicationCommandPermissions {
        application_id: ApplicationId,
        guild_id: GuildId,
    },
    /// `GET /applications/{application_id}/guilds/{guild_id}/commands`
    ListGuildApplicationCommands {
        application_id: ApplicationId,
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/audit-logs`
    ListGuildAuditLogEntries {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/bans`
    ListGuildBans {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/channels`
    ListGuildChannels {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/emojis`
    ListGuildEmojis {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/integrations`
    ListGuildIntegrations {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/invites`
    ListGuildInvites {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/members`
    ListGuildMembers {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/roles`
    ListGuildRoles {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/{guild_scheduled_event_exception_id}/users`
    ListGuildScheduledEventExceptionUsers {
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
        guild_scheduled_event_exception_id: ScheduledEventExceptionId,
    },
    /// `GET /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/users`
    ListGuildScheduledEventUsers {
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
    },
    /// `GET /guilds/{guild_id}/scheduled-events`
    ListGuildScheduledEvents {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/soundboard-sounds`
    ListGuildSoundboardSounds {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/stickers`
    ListGuildStickers {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/templates`
    ListGuildTemplates {
        guild_id: GuildId,
    },
    /// `GET /guilds/{guild_id}/regions`
    ListGuildVoiceRegions {
        guild_id: GuildId,
    },
    /// `GET /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}`
    ListMessageReactionsByEmoji {
        channel_id: ChannelId,
        message_id: MessageId,
        emoji_name: &'a str,
    },
    /// `GET /channels/{channel_id}/messages`
    ListMessages {
        channel_id: ChannelId,
    },
    /// `GET /users/@me/connections`
    ListMyConnections,
    /// `GET /users/@me/guilds`
    ListMyGuilds,
    /// `GET /channels/{channel_id}/users/@me/threads/archived/private`
    ListMyPrivateArchivedThreads {
        channel_id: ChannelId,
    },
    /// `GET /channels/{channel_id}/messages/pins`
    ListPins {
        channel_id: ChannelId,
    },
    /// `GET /channels/{channel_id}/threads/archived/private`
    ListPrivateArchivedThreads {
        channel_id: ChannelId,
    },
    /// `GET /channels/{channel_id}/threads/archived/public`
    ListPublicArchivedThreads {
        channel_id: ChannelId,
    },
    /// `GET /sticker-packs`
    ListStickerPacks,
    /// `GET /channels/{channel_id}/thread-members`
    ListThreadMembers {
        channel_id: ChannelId,
    },
    /// `GET /voice/regions`
    ListVoiceRegions,
    /// `POST /channels/{channel_id}/polls/{message_id}/expire`
    PollExpire {
        channel_id: ChannelId,
        message_id: MessageId,
    },
    /// `GET /guilds/{guild_id}/prune`
    PreviewPruneGuild {
        guild_id: GuildId,
    },
    /// `POST /guilds/{guild_id}/prune`
    PruneGuild {
        guild_id: GuildId,
    },
    /// `PUT /guilds/{guild_id}/onboarding`
    PutGuildsOnboarding {
        guild_id: GuildId,
    },
    /// `DELETE /invites/{code}/target-users/{user_id}`
    RemoveInviteTargetUser {
        code: &'a str,
        user_id: UserId,
    },
    /// `GET /guilds/{guild_id}/members/search`
    SearchGuildMembers {
        guild_id: GuildId,
    },
    /// `POST /channels/{channel_id}/send-soundboard-sound`
    SendSoundboardSound {
        channel_id: ChannelId,
    },
    /// `PUT /channels/{channel_id}/permissions/{overwrite_id}`
    SetChannelPermissionOverwrite {
        channel_id: ChannelId,
        overwrite_id: AnyId,
    },
    /// `PUT /applications/{application_id}/guilds/{guild_id}/commands/{command_id}/permissions`
    SetGuildApplicationCommandPermissions {
        application_id: ApplicationId,
        guild_id: GuildId,
        command_id: CommandId,
    },
    /// `PUT /guilds/{guild_id}/templates/{code}`
    SyncGuildTemplate {
        guild_id: GuildId,
        code: &'a str,
    },
    /// `GET /channels/{channel_id}/threads/search`
    ThreadSearch {
        channel_id: ChannelId,
    },
    /// `POST /channels/{channel_id}/typing`
    TriggerTypingIndicator {
        channel_id: ChannelId,
    },
    /// `DELETE /guilds/{guild_id}/bans/{user_id}`
    UnbanUserFromGuild {
        guild_id: GuildId,
        user_id: UserId,
    },
    /// `PATCH /applications/{application_id}`
    UpdateApplication {
        application_id: ApplicationId,
    },
    /// `PATCH /applications/{application_id}/commands/{command_id}`
    UpdateApplicationCommand {
        application_id: ApplicationId,
        command_id: CommandId,
    },
    /// `PATCH /applications/{application_id}/emojis/{emoji_id}`
    UpdateApplicationEmoji {
        application_id: ApplicationId,
        emoji_id: EmojiId,
    },
    /// `PUT /applications/{application_id}/role-connections/metadata`
    UpdateApplicationRoleConnectionsMetadata {
        application_id: ApplicationId,
    },
    /// `PUT /users/@me/applications/{application_id}/role-connection`
    UpdateApplicationUserRoleConnection {
        application_id: ApplicationId,
    },
    /// `PATCH /guilds/{guild_id}/auto-moderation/rules/{rule_id}`
    UpdateAutoModerationRule {
        guild_id: GuildId,
        rule_id: AutoModerationRuleId,
    },
    /// `PATCH /channels/{channel_id}`
    UpdateChannel {
        channel_id: ChannelId,
    },
    /// `PATCH /guilds/{guild_id}`
    UpdateGuild {
        guild_id: GuildId,
    },
    /// `PATCH /applications/{application_id}/guilds/{guild_id}/commands/{command_id}`
    UpdateGuildApplicationCommand {
        application_id: ApplicationId,
        guild_id: GuildId,
        command_id: CommandId,
    },
    /// `PATCH /guilds/{guild_id}/emojis/{emoji_id}`
    UpdateGuildEmoji {
        guild_id: GuildId,
        emoji_id: EmojiId,
    },
    /// `PUT /guilds/{guild_id}/incident-actions`
    UpdateGuildIncidentActions {
        guild_id: GuildId,
    },
    /// `PATCH /guilds/{guild_id}/members/{user_id}`
    UpdateGuildMember {
        guild_id: GuildId,
        user_id: UserId,
    },
    /// `PATCH /guilds/{guild_id}/roles/{role_id}`
    UpdateGuildRole {
        guild_id: GuildId,
        role_id: RoleId,
    },
    /// `PATCH /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}`
    UpdateGuildScheduledEvent {
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
    },
    /// `PATCH /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/exceptions/{exception_id}`
    UpdateGuildScheduledEventException {
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
        exception_id: ScheduledEventExceptionId,
    },
    /// `PATCH /guilds/{guild_id}/soundboard-sounds/{sound_id}`
    UpdateGuildSoundboardSound {
        guild_id: GuildId,
        sound_id: SoundboardSoundId,
    },
    /// `PATCH /guilds/{guild_id}/stickers/{sticker_id}`
    UpdateGuildSticker {
        guild_id: GuildId,
        sticker_id: StickerId,
    },
    /// `PATCH /guilds/{guild_id}/templates/{code}`
    UpdateGuildTemplate {
        guild_id: GuildId,
        code: &'a str,
    },
    /// `PATCH /guilds/{guild_id}/welcome-screen`
    UpdateGuildWelcomeScreen {
        guild_id: GuildId,
    },
    /// `PATCH /guilds/{guild_id}/widget`
    UpdateGuildWidgetSettings {
        guild_id: GuildId,
    },
    /// `PUT /invites/{code}/target-users`
    UpdateInviteTargetUsers {
        code: &'a str,
    },
    /// `PUT /lobbies/{lobby_id}/messages/{message_id}/moderation-metadata`
    UpdateLobbyMessageExternalModerationMetadata {
        lobby_id: LobbyId,
        message_id: MessageId,
    },
    /// `PATCH /channels/{channel_id}/messages/{message_id}`
    UpdateMessage {
        channel_id: ChannelId,
        message_id: MessageId,
    },
    /// `PATCH /applications/@me`
    UpdateMyApplication,
    /// `PATCH /guilds/{guild_id}/members/@me`
    UpdateMyGuildMember {
        guild_id: GuildId,
    },
    /// `PATCH /users/@me`
    UpdateMyUser,
    /// `PATCH /webhooks/{webhook_id}/{webhook_token}/messages/@original`
    UpdateOriginalWebhookMessage {
        webhook_id: WebhookId,
        webhook_token: &'a str,
    },
    /// `PATCH /guilds/{guild_id}/voice-states/@me`
    UpdateSelfVoiceState {
        guild_id: GuildId,
    },
    /// `PATCH /stage-instances/{channel_id}`
    UpdateStageInstance {
        channel_id: ChannelId,
    },
    /// `PUT /channels/{channel_id}/voice-status`
    UpdateVoiceChannelStatus {
        channel_id: ChannelId,
    },
    /// `PATCH /guilds/{guild_id}/voice-states/{user_id}`
    UpdateVoiceState {
        guild_id: GuildId,
        user_id: UserId,
    },
    /// `PATCH /webhooks/{webhook_id}`
    UpdateWebhook {
        webhook_id: WebhookId,
    },
    /// `PATCH /webhooks/{webhook_id}/{webhook_token}`
    UpdateWebhookByToken {
        webhook_id: WebhookId,
        webhook_token: &'a str,
    },
    /// `PATCH /webhooks/{webhook_id}/{webhook_token}/messages/{message_id}`
    UpdateWebhookMessage {
        webhook_id: WebhookId,
        webhook_token: &'a str,
        message_id: MessageId,
    },
    /// `POST /applications/{application_id}/attachment`
    UploadApplicationAttachment {
        application_id: ApplicationId,
    },

}

impl Display for Route<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::ActionGuildJoinRequest {guild_id, request_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/requests/")?;
                Display::fmt(request_id, f)
            },
            Self::AddGroupDmUser {channel_id, user_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/recipients/")?;
                Display::fmt(user_id, f)
            },
            Self::AddGuildMember {guild_id, user_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/members/")?;
                Display::fmt(user_id, f)
            },
            Self::AddGuildMemberRole {guild_id, user_id, role_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/members/")?;
                Display::fmt(user_id, f)?;
                f.write_str("/roles/")?;
                Display::fmt(role_id, f)
            },
            Self::AddInviteTargetUser {code, user_id} => {
                f.write_str("/")?;
                f.write_str("invites/")?;
                Display::fmt(code, f)?;
                f.write_str("/target-users/")?;
                Display::fmt(user_id, f)
            },
            Self::AddLobbyMember {lobby_id, user_id} => {
                f.write_str("/")?;
                f.write_str("lobbies/")?;
                Display::fmt(lobby_id, f)?;
                f.write_str("/members/")?;
                Display::fmt(user_id, f)
            },
            Self::AddMyMessageReaction {channel_id, message_id, emoji_name} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages/")?;
                Display::fmt(message_id, f)?;
                f.write_str("/reactions/")?;
                f.write_str(&urlencoding::encode(emoji_name))?;
                f.write_str("/@me")
            },
            Self::AddThreadMember {channel_id, user_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/thread-members/")?;
                Display::fmt(user_id, f)
            },
            Self::ApplicationsGetActivityInstance {application_id, instance_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/activity-instances/")?;
                Display::fmt(instance_id, f)
            },
            Self::BanUserFromGuild {guild_id, user_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/bans/")?;
                Display::fmt(user_id, f)
            },
            Self::BulkAddInviteTargetUsers {code} => {
                f.write_str("/")?;
                f.write_str("invites/")?;
                Display::fmt(code, f)?;
                f.write_str("/target-users/bulk-add")
            },
            Self::BulkBanUsersFromGuild {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/bulk-ban")
            },
            Self::BulkDeleteMessages {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages/bulk-delete")
            },
            Self::BulkRemoveInviteTargetUsers {code} => {
                f.write_str("/")?;
                f.write_str("invites/")?;
                Display::fmt(code, f)?;
                f.write_str("/target-users/bulk-delete")
            },
            Self::BulkSetApplicationCommands {application_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/commands")
            },
            Self::BulkSetGuildApplicationCommands {application_id, guild_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/commands")
            },
            Self::BulkUpdateGuildChannels {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/channels")
            },
            Self::BulkUpdateGuildRoles {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/roles")
            },
            Self::BulkUpdateLobbyMembers {lobby_id} => {
                f.write_str("/")?;
                f.write_str("lobbies/")?;
                Display::fmt(lobby_id, f)?;
                f.write_str("/members/bulk")
            },
            Self::ConsumeEntitlement {application_id, entitlement_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/entitlements/")?;
                Display::fmt(entitlement_id, f)?;
                f.write_str("/consume")
            },
            Self::CountGuildScheduledEventUsers {guild_id, guild_scheduled_event_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/scheduled-events/")?;
                Display::fmt(guild_scheduled_event_id, f)?;
                f.write_str("/users/counts")
            },
            Self::CreateApplicationCommand {application_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/commands")
            },
            Self::CreateApplicationEmoji {application_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/emojis")
            },
            Self::CreateAutoModerationRule {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/auto-moderation/rules")
            },
            Self::CreateChannelInvite {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/invites")
            },
            Self::CreateDm => {
                f.write_str("/")?;
                f.write_str("users/@me/channels")
            },
            Self::CreateEntitlement {application_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/entitlements")
            },
            Self::CreateGuildApplicationCommand {application_id, guild_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/commands")
            },
            Self::CreateGuildChannel {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/channels")
            },
            Self::CreateGuildEmoji {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/emojis")
            },
            Self::CreateGuildRole {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/roles")
            },
            Self::CreateGuildScheduledEvent {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/scheduled-events")
            },
            Self::CreateGuildScheduledEventException {guild_id, guild_scheduled_event_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/scheduled-events/")?;
                Display::fmt(guild_scheduled_event_id, f)?;
                f.write_str("/exceptions")
            },
            Self::CreateGuildSoundboardSound {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/soundboard-sounds")
            },
            Self::CreateGuildSticker {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/stickers")
            },
            Self::CreateGuildTemplate {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/templates")
            },
            Self::CreateInteractionResponse {interaction_id, interaction_token} => {
                f.write_str("/")?;
                f.write_str("interactions/")?;
                Display::fmt(interaction_id, f)?;
                f.write_str("/")?;
                Display::fmt(interaction_token, f)?;
                f.write_str("/callback")
            },
            Self::CreateLinkedLobbyGuildInviteForSelf {lobby_id} => {
                f.write_str("/")?;
                f.write_str("lobbies/")?;
                Display::fmt(lobby_id, f)?;
                f.write_str("/members/@me/invites")
            },
            Self::CreateLinkedLobbyGuildInviteForUser {lobby_id, user_id} => {
                f.write_str("/")?;
                f.write_str("lobbies/")?;
                Display::fmt(lobby_id, f)?;
                f.write_str("/members/")?;
                Display::fmt(user_id, f)?;
                f.write_str("/invites")
            },
            Self::CreateLobby => {
                f.write_str("/")?;
                f.write_str("lobbies")
            },
            Self::CreateLobbyMessage {lobby_id} => {
                f.write_str("/")?;
                f.write_str("lobbies/")?;
                Display::fmt(lobby_id, f)?;
                f.write_str("/messages")
            },
            Self::CreateMessage {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages")
            },
            Self::CreateOrJoinLobby => {
                f.write_str("/")?;
                f.write_str("lobbies")
            },
            Self::CreatePin {channel_id, message_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages/pins/")?;
                Display::fmt(message_id, f)
            },
            Self::CreateStageInstance => {
                f.write_str("/")?;
                f.write_str("stage-instances")
            },
            Self::CreateThread {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/threads")
            },
            Self::CreateThreadFromMessage {channel_id, message_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages/")?;
                Display::fmt(message_id, f)?;
                f.write_str("/threads")
            },
            Self::CreateWebhook {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/webhooks")
            },
            Self::CrosspostMessage {channel_id, message_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages/")?;
                Display::fmt(message_id, f)?;
                f.write_str("/crosspost")
            },
            Self::DeleteAllMessageReactions {channel_id, message_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages/")?;
                Display::fmt(message_id, f)?;
                f.write_str("/reactions")
            },
            Self::DeleteAllMessageReactionsByEmoji {channel_id, message_id, emoji_name} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages/")?;
                Display::fmt(message_id, f)?;
                f.write_str("/reactions/")?;
                f.write_str(&urlencoding::encode(emoji_name))
            },
            Self::DeleteApplicationCommand {application_id, command_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/commands/")?;
                Display::fmt(command_id, f)
            },
            Self::DeleteApplicationEmoji {application_id, emoji_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/emojis/")?;
                Display::fmt(emoji_id, f)
            },
            Self::DeleteApplicationUserRoleConnection {application_id} => {
                f.write_str("/")?;
                f.write_str("users/@me/applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/role-connection")
            },
            Self::DeleteAutoModerationRule {guild_id, rule_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/auto-moderation/rules/")?;
                Display::fmt(rule_id, f)
            },
            Self::DeleteChannel {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)
            },
            Self::DeleteChannelPermissionOverwrite {channel_id, overwrite_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/permissions/")?;
                Display::fmt(overwrite_id, f)
            },
            Self::DeleteEntitlement {application_id, entitlement_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/entitlements/")?;
                Display::fmt(entitlement_id, f)
            },
            Self::DeleteGroupDmUser {channel_id, user_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/recipients/")?;
                Display::fmt(user_id, f)
            },
            Self::DeleteGuildApplicationCommand {application_id, guild_id, command_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/commands/")?;
                Display::fmt(command_id, f)
            },
            Self::DeleteGuildEmoji {guild_id, emoji_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/emojis/")?;
                Display::fmt(emoji_id, f)
            },
            Self::DeleteGuildIntegration {guild_id, integration_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/integrations/")?;
                Display::fmt(integration_id, f)
            },
            Self::DeleteGuildMember {guild_id, user_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/members/")?;
                Display::fmt(user_id, f)
            },
            Self::DeleteGuildMemberRole {guild_id, user_id, role_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/members/")?;
                Display::fmt(user_id, f)?;
                f.write_str("/roles/")?;
                Display::fmt(role_id, f)
            },
            Self::DeleteGuildRole {guild_id, role_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/roles/")?;
                Display::fmt(role_id, f)
            },
            Self::DeleteGuildScheduledEvent {guild_id, guild_scheduled_event_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/scheduled-events/")?;
                Display::fmt(guild_scheduled_event_id, f)
            },
            Self::DeleteGuildScheduledEventException {guild_id, guild_scheduled_event_id, exception_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/scheduled-events/")?;
                Display::fmt(guild_scheduled_event_id, f)?;
                f.write_str("/exceptions/")?;
                Display::fmt(exception_id, f)
            },
            Self::DeleteGuildSoundboardSound {guild_id, sound_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/soundboard-sounds/")?;
                Display::fmt(sound_id, f)
            },
            Self::DeleteGuildSticker {guild_id, sticker_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/stickers/")?;
                Display::fmt(sticker_id, f)
            },
            Self::DeleteGuildTemplate {guild_id, code} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/templates/")?;
                Display::fmt(code, f)
            },
            Self::DeleteLobby {lobby_id} => {
                f.write_str("/")?;
                f.write_str("lobbies/")?;
                Display::fmt(lobby_id, f)
            },
            Self::DeleteLobbyMember {lobby_id, user_id} => {
                f.write_str("/")?;
                f.write_str("lobbies/")?;
                Display::fmt(lobby_id, f)?;
                f.write_str("/members/")?;
                Display::fmt(user_id, f)
            },
            Self::DeleteMessage {channel_id, message_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages/")?;
                Display::fmt(message_id, f)
            },
            Self::DeleteMyMessageReaction {channel_id, message_id, emoji_name} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages/")?;
                Display::fmt(message_id, f)?;
                f.write_str("/reactions/")?;
                f.write_str(&urlencoding::encode(emoji_name))?;
                f.write_str("/@me")
            },
            Self::DeleteOriginalWebhookMessage {webhook_id, webhook_token} => {
                f.write_str("/")?;
                f.write_str("webhooks/")?;
                Display::fmt(webhook_id, f)?;
                f.write_str("/")?;
                Display::fmt(webhook_token, f)?;
                f.write_str("/messages/@original")
            },
            Self::DeletePin {channel_id, message_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages/pins/")?;
                Display::fmt(message_id, f)
            },
            Self::DeleteStageInstance {channel_id} => {
                f.write_str("/")?;
                f.write_str("stage-instances/")?;
                Display::fmt(channel_id, f)
            },
            Self::DeleteThreadMember {channel_id, user_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/thread-members/")?;
                Display::fmt(user_id, f)
            },
            Self::DeleteUserMessageReaction {channel_id, message_id, emoji_name, user_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages/")?;
                Display::fmt(message_id, f)?;
                f.write_str("/reactions/")?;
                f.write_str(&urlencoding::encode(emoji_name))?;
                f.write_str("/")?;
                Display::fmt(user_id, f)
            },
            Self::DeleteWebhook {webhook_id} => {
                f.write_str("/")?;
                f.write_str("webhooks/")?;
                Display::fmt(webhook_id, f)
            },
            Self::DeleteWebhookByToken {webhook_id, webhook_token} => {
                f.write_str("/")?;
                f.write_str("webhooks/")?;
                Display::fmt(webhook_id, f)?;
                f.write_str("/")?;
                Display::fmt(webhook_token, f)
            },
            Self::DeleteWebhookMessage {webhook_id, webhook_token, message_id} => {
                f.write_str("/")?;
                f.write_str("webhooks/")?;
                Display::fmt(webhook_id, f)?;
                f.write_str("/")?;
                Display::fmt(webhook_token, f)?;
                f.write_str("/messages/")?;
                Display::fmt(message_id, f)
            },
            Self::DeprecatedCreatePin {channel_id, message_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/pins/")?;
                Display::fmt(message_id, f)
            },
            Self::DeprecatedDeletePin {channel_id, message_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/pins/")?;
                Display::fmt(message_id, f)
            },
            Self::DeprecatedListPins {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/pins")
            },
            Self::EditLobby {lobby_id} => {
                f.write_str("/")?;
                f.write_str("lobbies/")?;
                Display::fmt(lobby_id, f)
            },
            Self::EditLobbyChannelLink {lobby_id} => {
                f.write_str("/")?;
                f.write_str("lobbies/")?;
                Display::fmt(lobby_id, f)?;
                f.write_str("/channel-linking")
            },
            Self::ExecuteGithubCompatibleWebhook {webhook_id, webhook_token} => {
                f.write_str("/")?;
                f.write_str("webhooks/")?;
                Display::fmt(webhook_id, f)?;
                f.write_str("/")?;
                Display::fmt(webhook_token, f)?;
                f.write_str("/github")
            },
            Self::ExecuteSlackCompatibleWebhook {webhook_id, webhook_token} => {
                f.write_str("/")?;
                f.write_str("webhooks/")?;
                Display::fmt(webhook_id, f)?;
                f.write_str("/")?;
                Display::fmt(webhook_token, f)?;
                f.write_str("/slack")
            },
            Self::ExecuteWebhook {webhook_id, webhook_token} => {
                f.write_str("/")?;
                f.write_str("webhooks/")?;
                Display::fmt(webhook_id, f)?;
                f.write_str("/")?;
                Display::fmt(webhook_token, f)
            },
            Self::FollowChannel {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/followers")
            },
            Self::GetActiveGuildThreads {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/threads/active")
            },
            Self::GetAnswerVoters {channel_id, message_id, answer_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/polls/")?;
                Display::fmt(message_id, f)?;
                f.write_str("/answers/")?;
                Display::fmt(answer_id, f)
            },
            Self::GetApplication {application_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)
            },
            Self::GetApplicationCommand {application_id, command_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/commands/")?;
                Display::fmt(command_id, f)
            },
            Self::GetApplicationEmoji {application_id, emoji_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/emojis/")?;
                Display::fmt(emoji_id, f)
            },
            Self::GetApplicationRoleConnectionsMetadata {application_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/role-connections/metadata")
            },
            Self::GetApplicationUserRoleConnection {application_id} => {
                f.write_str("/")?;
                f.write_str("users/@me/applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/role-connection")
            },
            Self::GetAutoModerationRule {guild_id, rule_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/auto-moderation/rules/")?;
                Display::fmt(rule_id, f)
            },
            Self::GetBotGateway => {
                f.write_str("/")?;
                f.write_str("gateway/bot")
            },
            Self::GetChannel {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)
            },
            Self::GetChannelMemberPermissions {channel_id, user_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/permissions/member/")?;
                Display::fmt(user_id, f)
            },
            Self::GetChannelRolePermissions {channel_id, role_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/permissions/role/")?;
                Display::fmt(role_id, f)
            },
            Self::GetCurrentUserApplicationEntitlements {application_id} => {
                f.write_str("/")?;
                f.write_str("users/@me/applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/entitlements")
            },
            Self::GetEntitlement {application_id, entitlement_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/entitlements/")?;
                Display::fmt(entitlement_id, f)
            },
            Self::GetEntitlements {application_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/entitlements")
            },
            Self::GetGateway => {
                f.write_str("/")?;
                f.write_str("gateway")
            },
            Self::GetGuild {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)
            },
            Self::GetGuildApplicationCommand {application_id, guild_id, command_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/commands/")?;
                Display::fmt(command_id, f)
            },
            Self::GetGuildApplicationCommandPermissions {application_id, guild_id, command_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/commands/")?;
                Display::fmt(command_id, f)?;
                f.write_str("/permissions")
            },
            Self::GetGuildBan {guild_id, user_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/bans/")?;
                Display::fmt(user_id, f)
            },
            Self::GetGuildEmoji {guild_id, emoji_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/emojis/")?;
                Display::fmt(emoji_id, f)
            },
            Self::GetGuildJoinRequests {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/requests")
            },
            Self::GetGuildMember {guild_id, user_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/members/")?;
                Display::fmt(user_id, f)
            },
            Self::GetGuildMemberPermissions {guild_id, user_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/permissions/member/")?;
                Display::fmt(user_id, f)
            },
            Self::GetGuildNewMemberWelcome {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/new-member-welcome")
            },
            Self::GetGuildPreview {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/preview")
            },
            Self::GetGuildRole {guild_id, role_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/roles/")?;
                Display::fmt(role_id, f)
            },
            Self::GetGuildRolePermissions {guild_id, role_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/permissions/role/")?;
                Display::fmt(role_id, f)
            },
            Self::GetGuildScheduledEvent {guild_id, guild_scheduled_event_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/scheduled-events/")?;
                Display::fmt(guild_scheduled_event_id, f)
            },
            Self::GetGuildSoundboardSound {guild_id, sound_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/soundboard-sounds/")?;
                Display::fmt(sound_id, f)
            },
            Self::GetGuildSticker {guild_id, sticker_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/stickers/")?;
                Display::fmt(sticker_id, f)
            },
            Self::GetGuildTemplate {code} => {
                f.write_str("/")?;
                f.write_str("guilds/templates/")?;
                Display::fmt(code, f)
            },
            Self::GetGuildVanityUrl {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/vanity-url")
            },
            Self::GetGuildWebhooks {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/webhooks")
            },
            Self::GetGuildWelcomeScreen {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/welcome-screen")
            },
            Self::GetGuildWidget {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/widget.json")
            },
            Self::GetGuildWidgetPng {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/widget.png")
            },
            Self::GetGuildWidgetSettings {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/widget")
            },
            Self::GetGuildsOnboarding {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/onboarding")
            },
            Self::GetInviteTargetUsers {code} => {
                f.write_str("/")?;
                f.write_str("invites/")?;
                Display::fmt(code, f)?;
                f.write_str("/target-users")
            },
            Self::GetInviteTargetUsersJobStatus {code} => {
                f.write_str("/")?;
                f.write_str("invites/")?;
                Display::fmt(code, f)?;
                f.write_str("/target-users/job-status")
            },
            Self::GetLobby {lobby_id} => {
                f.write_str("/")?;
                f.write_str("lobbies/")?;
                Display::fmt(lobby_id, f)
            },
            Self::GetLobbyMessages {lobby_id} => {
                f.write_str("/")?;
                f.write_str("lobbies/")?;
                Display::fmt(lobby_id, f)?;
                f.write_str("/messages")
            },
            Self::GetMessage {channel_id, message_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages/")?;
                Display::fmt(message_id, f)
            },
            Self::GetMyApplication => {
                f.write_str("/")?;
                f.write_str("applications/@me")
            },
            Self::GetMyGuildMember {guild_id} => {
                f.write_str("/")?;
                f.write_str("users/@me/guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/member")
            },
            Self::GetMyOauth2Application => {
                f.write_str("/")?;
                f.write_str("oauth2/applications/@me")
            },
            Self::GetMyOauth2Authorization => {
                f.write_str("/")?;
                f.write_str("oauth2/@me")
            },
            Self::GetMyUser => {
                f.write_str("/")?;
                f.write_str("users/@me")
            },
            Self::GetOpenidConnectUserinfo => {
                f.write_str("/")?;
                f.write_str("oauth2/userinfo")
            },
            Self::GetOriginalWebhookMessage {webhook_id, webhook_token} => {
                f.write_str("/")?;
                f.write_str("webhooks/")?;
                Display::fmt(webhook_id, f)?;
                f.write_str("/")?;
                Display::fmt(webhook_token, f)?;
                f.write_str("/messages/@original")
            },
            Self::GetPublicKeys => {
                f.write_str("/")?;
                f.write_str("oauth2/keys")
            },
            Self::GetSelfVoiceState {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/voice-states/@me")
            },
            Self::GetSkuSubscription {sku_id, subscription_id} => {
                f.write_str("/")?;
                f.write_str("skus/")?;
                Display::fmt(sku_id, f)?;
                f.write_str("/subscriptions/")?;
                Display::fmt(subscription_id, f)
            },
            Self::GetSkuSubscriptions {sku_id} => {
                f.write_str("/")?;
                f.write_str("skus/")?;
                Display::fmt(sku_id, f)?;
                f.write_str("/subscriptions")
            },
            Self::GetSoundboardDefaultSounds => {
                f.write_str("/")?;
                f.write_str("soundboard-default-sounds")
            },
            Self::GetStageInstance {channel_id} => {
                f.write_str("/")?;
                f.write_str("stage-instances/")?;
                Display::fmt(channel_id, f)
            },
            Self::GetSticker {sticker_id} => {
                f.write_str("/")?;
                f.write_str("stickers/")?;
                Display::fmt(sticker_id, f)
            },
            Self::GetStickerPack {pack_id} => {
                f.write_str("/")?;
                f.write_str("sticker-packs/")?;
                Display::fmt(pack_id, f)
            },
            Self::GetThreadMember {channel_id, user_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/thread-members/")?;
                Display::fmt(user_id, f)
            },
            Self::GetUser {user_id} => {
                f.write_str("/")?;
                f.write_str("users/")?;
                Display::fmt(user_id, f)
            },
            Self::GetVoiceState {guild_id, user_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/voice-states/")?;
                Display::fmt(user_id, f)
            },
            Self::GetWebhook {webhook_id} => {
                f.write_str("/")?;
                f.write_str("webhooks/")?;
                Display::fmt(webhook_id, f)
            },
            Self::GetWebhookByToken {webhook_id, webhook_token} => {
                f.write_str("/")?;
                f.write_str("webhooks/")?;
                Display::fmt(webhook_id, f)?;
                f.write_str("/")?;
                Display::fmt(webhook_token, f)
            },
            Self::GetWebhookMessage {webhook_id, webhook_token, message_id} => {
                f.write_str("/")?;
                f.write_str("webhooks/")?;
                Display::fmt(webhook_id, f)?;
                f.write_str("/")?;
                Display::fmt(webhook_token, f)?;
                f.write_str("/messages/")?;
                Display::fmt(message_id, f)
            },
            Self::GuildRoleMemberCounts {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/roles/member-counts")
            },
            Self::GuildSearch {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/messages/search")
            },
            Self::InviteResolve {code} => {
                f.write_str("/")?;
                f.write_str("invites/")?;
                Display::fmt(code, f)
            },
            Self::InviteRevoke {code} => {
                f.write_str("/")?;
                f.write_str("invites/")?;
                Display::fmt(code, f)
            },
            Self::JoinThread {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/thread-members/@me")
            },
            Self::LeaveGuild {guild_id} => {
                f.write_str("/")?;
                f.write_str("users/@me/guilds/")?;
                Display::fmt(guild_id, f)
            },
            Self::LeaveLobby {lobby_id} => {
                f.write_str("/")?;
                f.write_str("lobbies/")?;
                Display::fmt(lobby_id, f)?;
                f.write_str("/members/@me")
            },
            Self::LeaveThread {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/thread-members/@me")
            },
            Self::ListApplicationCommands {application_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/commands")
            },
            Self::ListApplicationEmojis {application_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/emojis")
            },
            Self::ListAutoModerationRules {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/auto-moderation/rules")
            },
            Self::ListChannelInvites {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/invites")
            },
            Self::ListChannelWebhooks {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/webhooks")
            },
            Self::ListGuildApplicationCommandPermissions {application_id, guild_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/commands/permissions")
            },
            Self::ListGuildApplicationCommands {application_id, guild_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/commands")
            },
            Self::ListGuildAuditLogEntries {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/audit-logs")
            },
            Self::ListGuildBans {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/bans")
            },
            Self::ListGuildChannels {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/channels")
            },
            Self::ListGuildEmojis {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/emojis")
            },
            Self::ListGuildIntegrations {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/integrations")
            },
            Self::ListGuildInvites {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/invites")
            },
            Self::ListGuildMembers {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/members")
            },
            Self::ListGuildRoles {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/roles")
            },
            Self::ListGuildScheduledEventExceptionUsers {guild_id, guild_scheduled_event_id, guild_scheduled_event_exception_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/scheduled-events/")?;
                Display::fmt(guild_scheduled_event_id, f)?;
                f.write_str("/")?;
                Display::fmt(guild_scheduled_event_exception_id, f)?;
                f.write_str("/users")
            },
            Self::ListGuildScheduledEventUsers {guild_id, guild_scheduled_event_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/scheduled-events/")?;
                Display::fmt(guild_scheduled_event_id, f)?;
                f.write_str("/users")
            },
            Self::ListGuildScheduledEvents {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/scheduled-events")
            },
            Self::ListGuildSoundboardSounds {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/soundboard-sounds")
            },
            Self::ListGuildStickers {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/stickers")
            },
            Self::ListGuildTemplates {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/templates")
            },
            Self::ListGuildVoiceRegions {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/regions")
            },
            Self::ListMessageReactionsByEmoji {channel_id, message_id, emoji_name} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages/")?;
                Display::fmt(message_id, f)?;
                f.write_str("/reactions/")?;
                f.write_str(&urlencoding::encode(emoji_name))
            },
            Self::ListMessages {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages")
            },
            Self::ListMyConnections => {
                f.write_str("/")?;
                f.write_str("users/@me/connections")
            },
            Self::ListMyGuilds => {
                f.write_str("/")?;
                f.write_str("users/@me/guilds")
            },
            Self::ListMyPrivateArchivedThreads {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/users/@me/threads/archived/private")
            },
            Self::ListPins {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages/pins")
            },
            Self::ListPrivateArchivedThreads {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/threads/archived/private")
            },
            Self::ListPublicArchivedThreads {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/threads/archived/public")
            },
            Self::ListStickerPacks => {
                f.write_str("/")?;
                f.write_str("sticker-packs")
            },
            Self::ListThreadMembers {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/thread-members")
            },
            Self::ListVoiceRegions => {
                f.write_str("/")?;
                f.write_str("voice/regions")
            },
            Self::PollExpire {channel_id, message_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/polls/")?;
                Display::fmt(message_id, f)?;
                f.write_str("/expire")
            },
            Self::PreviewPruneGuild {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/prune")
            },
            Self::PruneGuild {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/prune")
            },
            Self::PutGuildsOnboarding {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/onboarding")
            },
            Self::RemoveInviteTargetUser {code, user_id} => {
                f.write_str("/")?;
                f.write_str("invites/")?;
                Display::fmt(code, f)?;
                f.write_str("/target-users/")?;
                Display::fmt(user_id, f)
            },
            Self::SearchGuildMembers {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/members/search")
            },
            Self::SendSoundboardSound {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/send-soundboard-sound")
            },
            Self::SetChannelPermissionOverwrite {channel_id, overwrite_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/permissions/")?;
                Display::fmt(overwrite_id, f)
            },
            Self::SetGuildApplicationCommandPermissions {application_id, guild_id, command_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/commands/")?;
                Display::fmt(command_id, f)?;
                f.write_str("/permissions")
            },
            Self::SyncGuildTemplate {guild_id, code} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/templates/")?;
                Display::fmt(code, f)
            },
            Self::ThreadSearch {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/threads/search")
            },
            Self::TriggerTypingIndicator {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/typing")
            },
            Self::UnbanUserFromGuild {guild_id, user_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/bans/")?;
                Display::fmt(user_id, f)
            },
            Self::UpdateApplication {application_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)
            },
            Self::UpdateApplicationCommand {application_id, command_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/commands/")?;
                Display::fmt(command_id, f)
            },
            Self::UpdateApplicationEmoji {application_id, emoji_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/emojis/")?;
                Display::fmt(emoji_id, f)
            },
            Self::UpdateApplicationRoleConnectionsMetadata {application_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/role-connections/metadata")
            },
            Self::UpdateApplicationUserRoleConnection {application_id} => {
                f.write_str("/")?;
                f.write_str("users/@me/applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/role-connection")
            },
            Self::UpdateAutoModerationRule {guild_id, rule_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/auto-moderation/rules/")?;
                Display::fmt(rule_id, f)
            },
            Self::UpdateChannel {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)
            },
            Self::UpdateGuild {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)
            },
            Self::UpdateGuildApplicationCommand {application_id, guild_id, command_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/commands/")?;
                Display::fmt(command_id, f)
            },
            Self::UpdateGuildEmoji {guild_id, emoji_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/emojis/")?;
                Display::fmt(emoji_id, f)
            },
            Self::UpdateGuildIncidentActions {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/incident-actions")
            },
            Self::UpdateGuildMember {guild_id, user_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/members/")?;
                Display::fmt(user_id, f)
            },
            Self::UpdateGuildRole {guild_id, role_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/roles/")?;
                Display::fmt(role_id, f)
            },
            Self::UpdateGuildScheduledEvent {guild_id, guild_scheduled_event_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/scheduled-events/")?;
                Display::fmt(guild_scheduled_event_id, f)
            },
            Self::UpdateGuildScheduledEventException {guild_id, guild_scheduled_event_id, exception_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/scheduled-events/")?;
                Display::fmt(guild_scheduled_event_id, f)?;
                f.write_str("/exceptions/")?;
                Display::fmt(exception_id, f)
            },
            Self::UpdateGuildSoundboardSound {guild_id, sound_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/soundboard-sounds/")?;
                Display::fmt(sound_id, f)
            },
            Self::UpdateGuildSticker {guild_id, sticker_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/stickers/")?;
                Display::fmt(sticker_id, f)
            },
            Self::UpdateGuildTemplate {guild_id, code} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/templates/")?;
                Display::fmt(code, f)
            },
            Self::UpdateGuildWelcomeScreen {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/welcome-screen")
            },
            Self::UpdateGuildWidgetSettings {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/widget")
            },
            Self::UpdateInviteTargetUsers {code} => {
                f.write_str("/")?;
                f.write_str("invites/")?;
                Display::fmt(code, f)?;
                f.write_str("/target-users")
            },
            Self::UpdateLobbyMessageExternalModerationMetadata {lobby_id, message_id} => {
                f.write_str("/")?;
                f.write_str("lobbies/")?;
                Display::fmt(lobby_id, f)?;
                f.write_str("/messages/")?;
                Display::fmt(message_id, f)?;
                f.write_str("/moderation-metadata")
            },
            Self::UpdateMessage {channel_id, message_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/messages/")?;
                Display::fmt(message_id, f)
            },
            Self::UpdateMyApplication => {
                f.write_str("/")?;
                f.write_str("applications/@me")
            },
            Self::UpdateMyGuildMember {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/members/@me")
            },
            Self::UpdateMyUser => {
                f.write_str("/")?;
                f.write_str("users/@me")
            },
            Self::UpdateOriginalWebhookMessage {webhook_id, webhook_token} => {
                f.write_str("/")?;
                f.write_str("webhooks/")?;
                Display::fmt(webhook_id, f)?;
                f.write_str("/")?;
                Display::fmt(webhook_token, f)?;
                f.write_str("/messages/@original")
            },
            Self::UpdateSelfVoiceState {guild_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/voice-states/@me")
            },
            Self::UpdateStageInstance {channel_id} => {
                f.write_str("/")?;
                f.write_str("stage-instances/")?;
                Display::fmt(channel_id, f)
            },
            Self::UpdateVoiceChannelStatus {channel_id} => {
                f.write_str("/")?;
                f.write_str("channels/")?;
                Display::fmt(channel_id, f)?;
                f.write_str("/voice-status")
            },
            Self::UpdateVoiceState {guild_id, user_id} => {
                f.write_str("/")?;
                f.write_str("guilds/")?;
                Display::fmt(guild_id, f)?;
                f.write_str("/voice-states/")?;
                Display::fmt(user_id, f)
            },
            Self::UpdateWebhook {webhook_id} => {
                f.write_str("/")?;
                f.write_str("webhooks/")?;
                Display::fmt(webhook_id, f)
            },
            Self::UpdateWebhookByToken {webhook_id, webhook_token} => {
                f.write_str("/")?;
                f.write_str("webhooks/")?;
                Display::fmt(webhook_id, f)?;
                f.write_str("/")?;
                Display::fmt(webhook_token, f)
            },
            Self::UpdateWebhookMessage {webhook_id, webhook_token, message_id} => {
                f.write_str("/")?;
                f.write_str("webhooks/")?;
                Display::fmt(webhook_id, f)?;
                f.write_str("/")?;
                Display::fmt(webhook_token, f)?;
                f.write_str("/messages/")?;
                Display::fmt(message_id, f)
            },
            Self::UploadApplicationAttachment {application_id} => {
                f.write_str("/")?;
                f.write_str("applications/")?;
                Display::fmt(application_id, f)?;
                f.write_str("/attachment")
            },

        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CountGuildScheduledEventUsersQuery<'a> {
    pub guild_scheduled_event_exception_ids: Option<&'a [ScheduledEventExceptionId]>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateInteractionResponseQuery {
    pub with_response: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeleteOriginalWebhookMessageQuery {
    pub thread_id: Option<ChannelId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeleteWebhookMessageQuery {
    pub thread_id: Option<ChannelId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExecuteGithubCompatibleWebhookQuery {
    pub wait: Option<bool>,
    pub thread_id: Option<ChannelId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExecuteSlackCompatibleWebhookQuery {
    pub wait: Option<bool>,
    pub thread_id: Option<ChannelId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExecuteWebhookQuery {
    pub wait: Option<bool>,
    pub thread_id: Option<ChannelId>,
    pub with_components: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GetAnswerVotersQuery {
    pub after: Option<AnyId>,
    pub limit: Option<u8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GetChannelMemberPermissionsQuery {
    pub implicit: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GetChannelRolePermissionsQuery {
    pub implicit: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GetCurrentUserApplicationEntitlementsQuery<'a> {
    pub sku_ids: Option<&'a str>,
    pub exclude_consumed: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GetEntitlementsQuery<'a> {
    pub user_id: Option<UserId>,
    pub sku_ids: Option<&'a str>,
    pub guild_id: Option<GuildId>,
    pub before: Option<AnyId>,
    pub after: Option<AnyId>,
    pub limit: Option<u8>,
    pub exclude_ended: Option<bool>,
    pub exclude_deleted: Option<bool>,
    pub only_active: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GetGuildQuery {
    pub with_counts: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GetGuildJoinRequestsQuery<'a> {
    pub status: Option<&'a str>,
    pub limit: Option<u8>,
    pub before: Option<AnyId>,
    pub after: Option<AnyId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GetGuildScheduledEventQuery {
    pub with_user_count: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GetGuildWidgetPngQuery<'a> {
    pub style: Option<&'a str>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GetLobbyMessagesQuery {
    pub limit: Option<u8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GetOriginalWebhookMessageQuery {
    pub thread_id: Option<ChannelId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GetSkuSubscriptionQuery {
    pub user_id: Option<UserId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GetSkuSubscriptionsQuery {
    pub before: Option<AnyId>,
    pub after: Option<AnyId>,
    pub limit: Option<u8>,
    pub user_id: Option<UserId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GetThreadMemberQuery {
    pub with_member: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GetWebhookMessageQuery {
    pub thread_id: Option<ChannelId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuildSearchQuery<'a> {
    pub sort_by: Option<&'a str>,
    pub sort_order: Option<&'a str>,
    pub content: Option<&'a str>,
    pub slop: Option<u8>,
    pub author_id: Option<&'a [UserId]>,
    pub author_type: Option<&'a [&'a str]>,
    pub mentions: Option<&'a [UserId]>,
    pub mentions_role_id: Option<&'a [RoleId]>,
    pub replied_to_user_id: Option<&'a [UserId]>,
    pub replied_to_message_id: Option<&'a [MessageId]>,
    pub mention_everyone: Option<bool>,
    pub min_id: Option<AnyId>,
    pub max_id: Option<AnyId>,
    pub limit: Option<u8>,
    pub offset: Option<u16>,
    pub has: Option<&'a [&'a str]>,
    pub link_hostname: Option<&'a [&'a str]>,
    pub embed_provider: Option<&'a [&'a str]>,
    pub embed_type: Option<&'a [&'a str]>,
    pub attachment_extension: Option<&'a [&'a str]>,
    pub attachment_filename: Option<&'a [&'a str]>,
    pub pinned: Option<bool>,
    pub include_nsfw: Option<bool>,
    pub channel_id: Option<&'a [ChannelId]>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InviteResolveQuery {
    pub with_counts: Option<bool>,
    pub guild_scheduled_event_id: Option<ScheduledEventId>,
    pub target_channel_id: Option<ChannelId>,
    pub target_message_id: Option<MessageId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListApplicationCommandsQuery {
    pub with_localizations: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListGuildApplicationCommandsQuery {
    pub with_localizations: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListGuildAuditLogEntriesQuery<'a> {
    pub user_id: Option<UserId>,
    pub target_id: Option<AnyId>,
    pub action_type: Option<&'a str>,
    pub before: Option<AnyId>,
    pub after: Option<AnyId>,
    pub limit: Option<u8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListGuildBansQuery {
    pub limit: Option<u16>,
    pub before: Option<AnyId>,
    pub after: Option<AnyId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListGuildMembersQuery {
    pub limit: Option<u16>,
    pub after: Option<AnyId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListGuildScheduledEventExceptionUsersQuery {
    pub with_member: Option<bool>,
    pub limit: Option<u8>,
    pub before: Option<AnyId>,
    pub after: Option<AnyId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListGuildScheduledEventUsersQuery {
    pub with_member: Option<bool>,
    pub limit: Option<u8>,
    pub before: Option<AnyId>,
    pub after: Option<AnyId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListGuildScheduledEventsQuery {
    pub with_user_count: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListMessageReactionsByEmojiQuery<'a> {
    pub after: Option<AnyId>,
    pub limit: Option<u8>,
    pub kind: Option<&'a str>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListMessagesQuery {
    pub around: Option<AnyId>,
    pub before: Option<AnyId>,
    pub after: Option<AnyId>,
    pub limit: Option<u8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListMyGuildsQuery {
    pub before: Option<AnyId>,
    pub after: Option<AnyId>,
    pub limit: Option<u8>,
    pub shard: Option<u64>,
    pub with_counts: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListMyPrivateArchivedThreadsQuery {
    pub before: Option<AnyId>,
    pub limit: Option<u8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListPinsQuery<'a> {
    pub before: Option<&'a str>,
    pub limit: Option<u8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListPrivateArchivedThreadsQuery<'a> {
    pub before: Option<&'a str>,
    pub limit: Option<u8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListPublicArchivedThreadsQuery<'a> {
    pub before: Option<&'a str>,
    pub limit: Option<u8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListThreadMembersQuery {
    pub with_member: Option<bool>,
    pub limit: Option<u8>,
    pub after: Option<AnyId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreviewPruneGuildQuery<'a> {
    pub days: Option<u8>,
    pub include_roles: Option<&'a str>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchGuildMembersQuery<'a> {
    pub limit: Option<u16>,
    pub query: Option<&'a str>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThreadSearchQuery<'a> {
    pub name: Option<&'a str>,
    pub slop: Option<u8>,
    pub min_id: Option<AnyId>,
    pub max_id: Option<AnyId>,
    pub tag: Option<&'a str>,
    pub tag_setting: Option<&'a str>,
    pub archived: Option<bool>,
    pub sort_by: Option<&'a str>,
    pub sort_order: Option<&'a str>,
    pub limit: Option<u8>,
    pub offset: Option<u16>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateOriginalWebhookMessageQuery {
    pub thread_id: Option<ChannelId>,
    pub with_components: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateWebhookMessageQuery {
    pub thread_id: Option<ChannelId>,
    pub with_components: Option<bool>,
}
