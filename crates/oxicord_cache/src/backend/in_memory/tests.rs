use std::{sync::Arc, time::Duration};

use oxicord_api_types::v10::guild::ApiGuild;
use oxicord_api_types::v10::{
    channel::{ApiChannel, ApiMessage},
    user::ApiUser,
};
use oxicord_snowflake::{ChannelId, GuildId, MessageId, UserId};

use crate::{
    CacheConfig, CacheModel, CacheModels, DefaultCacheModels, InMemoryCache, ResourcePolicy,
};

#[derive(Debug, PartialEq, Eq)]
struct TestGuild {
    id: GuildId,
    name: String,
}

impl CacheModel for TestGuild {
    type Id = GuildId;

    fn id(&self) -> Self::Id {
        self.id
    }
}

impl From<ApiGuild> for TestGuild {
    fn from(guild: ApiGuild) -> Self {
        Self {
            id: guild.id,
            name: guild.name,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct TestChannel {
    id: ChannelId,
    name: String,
}

impl CacheModel for TestChannel {
    type Id = ChannelId;

    fn id(&self) -> Self::Id {
        self.id
    }
}

impl From<ApiChannel> for TestChannel {
    fn from(channel: ApiChannel) -> Self {
        Self {
            id: channel.id,
            name: channel.name.unwrap_or_default(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct TestUser {
    id: UserId,
    username: String,
}

impl CacheModel for TestUser {
    type Id = UserId;

    fn id(&self) -> Self::Id {
        self.id
    }
}

impl From<ApiUser> for TestUser {
    fn from(user: ApiUser) -> Self {
        Self {
            id: user.id,
            username: user.username,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct TestMessage {
    id: MessageId,
    content: String,
}

impl CacheModel for TestMessage {
    type Id = MessageId;

    fn id(&self) -> Self::Id {
        self.id
    }
}

impl From<ApiMessage> for TestMessage {
    fn from(message: ApiMessage) -> Self {
        Self {
            id: message.id,
            content: message.content,
        }
    }
}

struct TestModels;

impl CacheModels for TestModels {
    type Guild = TestGuild;
    type Channel = TestChannel;
    type User = TestUser;
    type Message = TestMessage;
}

fn guild(id: u64, name: &str) -> TestGuild {
    TestGuild {
        id: GuildId::new(id),
        name: name.to_owned(),
    }
}

fn channel(id: u64, name: &str) -> TestChannel {
    TestChannel {
        id: ChannelId::new(id),
        name: name.to_owned(),
    }
}

fn user(id: u64, username: &str) -> TestUser {
    TestUser {
        id: UserId::new(id),
        username: username.to_owned(),
    }
}

fn message(id: u64, content: &str) -> TestMessage {
    TestMessage {
        id: MessageId::new(id),
        content: content.to_owned(),
    }
}

#[tokio::test]
async fn cache_uses_backend_for_guild_operations() {
    let cache = InMemoryCache::<TestModels>::new();
    let guilds = cache.guilds();
    let id = GuildId::new(1);

    assert_eq!(guilds.insert(guild(1, "first")).await.unwrap(), None);
    let first = guilds.get(id).await.unwrap().unwrap();
    assert_eq!(first.as_ref(), &guild(1, "first"));
    let same = guilds.get(id).await.unwrap().unwrap();
    assert!(Arc::ptr_eq(&first, &same));

    let previous = guilds.insert(guild(1, "updated")).await.unwrap().unwrap();
    assert!(Arc::ptr_eq(&first, &previous));
    let updated = guilds.get(id).await.unwrap().unwrap();
    assert_eq!(updated.as_ref(), &guild(1, "updated"));

    let removed = guilds.remove(id).await.unwrap().unwrap();
    assert!(Arc::ptr_eq(&updated, &removed));
    assert!(guilds.get(id).await.unwrap().is_none());
}

#[tokio::test]
async fn commits_ordered_guild_mutations() {
    let cache = InMemoryCache::<TestModels>::new();
    let id = GuildId::new(1);
    let mut batch = cache.batch();

    assert!(batch.is_empty());
    batch
        .upsert_guild(guild(1, "first"))
        .upsert_guild(guild(1, "updated"))
        .remove_guild(id);

    let outcome = cache.commit(batch).await.unwrap();
    assert_eq!(outcome.mutations().len(), 3);
    assert!(matches!(
        outcome.mutations()[0],
        crate::MutationOutcome::Guild(None)
    ));
    assert_eq!(
        match &outcome.mutations()[1] {
            crate::MutationOutcome::Guild(Some(previous)) => previous.as_ref(),
            _ => panic!("expected a previous guild"),
        },
        &guild(1, "first")
    );
    assert_eq!(
        match &outcome.mutations()[2] {
            crate::MutationOutcome::Guild(Some(previous)) => previous.as_ref(),
            _ => panic!("expected a previous guild"),
        },
        &guild(1, "updated")
    );
    assert!(cache.guilds().get(id).await.unwrap().is_none());
}

#[tokio::test]
async fn caches_channels_independently_from_guilds() {
    let cache = InMemoryCache::<TestModels>::new();
    let id = ChannelId::new(9);
    let channels = cache.channels();

    assert!(
        channels
            .insert(None, channel(9, "general"))
            .await
            .unwrap()
            .is_none()
    );
    let cached = channels.get(id).await.unwrap().unwrap();
    assert_eq!(cached.as_ref(), &channel(9, "general"));
    assert_eq!(
        channels.remove(id).await.unwrap().unwrap().as_ref(),
        &channel(9, "general")
    );
    assert!(channels.get(id).await.unwrap().is_none());
}

#[tokio::test]
async fn caches_users_and_messages_by_model_id() {
    let cache = InMemoryCache::<TestModels>::new();
    let users = cache.users();
    let messages = cache.messages();
    let user_id = UserId::new(4);
    let message_id = MessageId::new(8);
    let channel_id = ChannelId::new(9);

    assert!(users.insert(user(4, "first")).await.unwrap().is_none());
    assert_eq!(
        users.get(user_id).await.unwrap().unwrap().as_ref(),
        &user(4, "first")
    );
    assert!(
        messages
            .insert(channel_id, message(8, "hello"))
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(
        messages.get(message_id).await.unwrap().unwrap().as_ref(),
        &message(8, "hello")
    );
    assert_eq!(
        messages.in_channel(channel_id).await.unwrap()[0].as_ref(),
        &message(8, "hello")
    );

    assert_eq!(
        users.remove(user_id).await.unwrap().unwrap().as_ref(),
        &user(4, "first")
    );
    assert_eq!(
        messages.remove(message_id).await.unwrap().unwrap().as_ref(),
        &message(8, "hello")
    );
    assert!(messages.in_channel(channel_id).await.unwrap().is_empty());
}

#[tokio::test]
async fn moving_a_message_between_channels_updates_the_ordered_index() {
    let cache = InMemoryCache::<TestModels>::new();
    let first = ChannelId::new(1);
    let second = ChannelId::new(2);
    let message_id = MessageId::new(7);

    cache
        .messages()
        .insert(first, message(7, "first"))
        .await
        .unwrap();
    cache
        .messages()
        .insert(second, message(7, "moved"))
        .await
        .unwrap();

    assert!(cache.messages().in_channel(first).await.unwrap().is_empty());
    let messages = cache.messages().in_channel(second).await.unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].id(), message_id);
}

#[tokio::test]
async fn message_capacity_keeps_only_the_newest_hundred_per_channel() {
    let cache = InMemoryCache::<TestModels>::new();
    let channel_id = ChannelId::new(1);

    for id in 1..=101 {
        cache
            .messages()
            .insert(channel_id, message(id, "message"))
            .await
            .unwrap();
    }

    let messages = cache.messages().in_channel(channel_id).await.unwrap();
    assert_eq!(messages.len(), 100);
    assert_eq!(messages.first().unwrap().id(), MessageId::new(2));
    assert_eq!(messages.last().unwrap().id(), MessageId::new(101));
}

#[tokio::test]
async fn rejected_message_update_removes_the_existing_message() {
    let config = CacheConfig::<TestModels>::new().with_messages(
        ResourcePolicy::new().with_filter(|message: &TestMessage| message.content != "reject"),
    );
    let cache = InMemoryCache::<TestModels>::with_config(config);
    let channel_id = ChannelId::new(1);
    let message_id = MessageId::new(7);

    cache
        .messages()
        .insert(channel_id, message(7, "keep"))
        .await
        .unwrap();
    cache
        .messages()
        .insert(channel_id, message(7, "reject"))
        .await
        .unwrap();

    assert!(cache.messages().get(message_id).await.unwrap().is_none());
    assert!(
        cache
            .messages()
            .in_channel(channel_id)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn user_capacity_and_message_expiration_apply_independently() {
    let config = CacheConfig::<TestModels>::new()
        .with_users(ResourcePolicy::new().with_capacity(1))
        .with_messages(ResourcePolicy::new().with_ttl(Duration::ZERO));
    let cache = InMemoryCache::<TestModels>::with_config(config);
    let channel_id = ChannelId::new(1);

    cache.users().insert(user(1, "old")).await.unwrap();
    cache.users().insert(user(2, "new")).await.unwrap();
    cache
        .messages()
        .insert(channel_id, message(8, "temporary"))
        .await
        .unwrap();

    assert!(cache.users().get(UserId::new(1)).await.unwrap().is_none());
    assert!(cache.users().get(UserId::new(2)).await.unwrap().is_some());
    assert!(
        cache
            .messages()
            .in_channel(channel_id)
            .await
            .unwrap()
            .is_empty()
    );
    let stats = cache.stats().await.unwrap().unwrap();
    assert_eq!(stats.users, 1);
    assert_eq!(stats.messages, 0);
}

#[tokio::test]
async fn removing_a_channel_cascades_to_its_messages() {
    let cache = InMemoryCache::<TestModels>::new();
    let channel_id = ChannelId::new(1);
    let message_id = MessageId::new(7);
    cache
        .channels()
        .insert(None, channel(1, "direct"))
        .await
        .unwrap();
    cache
        .messages()
        .insert(channel_id, message(7, "hello"))
        .await
        .unwrap();

    cache.channels().remove(channel_id).await.unwrap();

    assert!(cache.messages().get(message_id).await.unwrap().is_none());
    assert!(
        cache
            .messages()
            .in_channel(channel_id)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn maintains_guild_channel_index_and_cascades_guild_removal() {
    let cache = InMemoryCache::<TestModels>::new();
    let first_guild = GuildId::new(1);
    let second_guild = GuildId::new(2);
    let channel_id = ChannelId::new(9);
    let channels = cache.channels();

    channels
        .insert(Some(first_guild), channel(9, "general"))
        .await
        .unwrap();
    assert_eq!(
        channels.ids_in_guild(first_guild).await.unwrap(),
        vec![channel_id]
    );

    channels
        .insert(Some(second_guild), channel(9, "renamed"))
        .await
        .unwrap();
    assert!(channels.ids_in_guild(first_guild).await.unwrap().is_empty());
    assert_eq!(
        channels.ids_in_guild(second_guild).await.unwrap(),
        vec![channel_id]
    );

    channels
        .insert(Some(first_guild), channel(9, "general"))
        .await
        .unwrap();
    cache.guilds().insert(guild(1, "server")).await.unwrap();
    cache.guilds().remove(first_guild).await.unwrap();

    assert!(channels.get(channel_id).await.unwrap().is_none());
    assert!(channels.ids_in_guild(first_guild).await.unwrap().is_empty());
}

#[tokio::test]
async fn ttl_expiration_removes_channel_from_parent_index() {
    let config = CacheConfig::new().with_channels(ResourcePolicy::new().with_ttl(Duration::ZERO));
    let cache = InMemoryCache::<TestModels>::with_config(config);
    let guild_id = GuildId::new(1);
    let channel_id = ChannelId::new(9);

    cache
        .channels()
        .insert(Some(guild_id), channel(9, "temporary"))
        .await
        .unwrap();

    assert!(cache.channels().get(channel_id).await.unwrap().is_none());
    assert!(
        cache
            .channels()
            .ids_in_guild(guild_id)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn bounded_sweeper_expires_resources_and_cleans_indexes() {
    let config = CacheConfig::new().with_channels(ResourcePolicy::new().with_ttl(Duration::ZERO));
    let cache = InMemoryCache::<TestModels>::with_config(config);
    let guild_id = GuildId::new(1);
    let channel_id = ChannelId::new(9);

    cache
        .channels()
        .insert(Some(guild_id), channel(9, "temporary"))
        .await
        .unwrap();

    assert_eq!(cache.sweep_expired(1).await.unwrap(), 1);
    assert!(cache.channels().get(channel_id).await.unwrap().is_none());
    assert!(
        cache
            .channels()
            .ids_in_guild(guild_id)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn capacity_eviction_uses_fifo_and_maintains_indexes() {
    let config = CacheConfig::new().with_channels(ResourcePolicy::new().with_capacity(1));
    let cache = InMemoryCache::<TestModels>::with_config(config);
    let guild_id = GuildId::new(1);
    let first = ChannelId::new(9);
    let second = ChannelId::new(10);

    cache
        .channels()
        .insert(Some(guild_id), channel(9, "first"))
        .await
        .unwrap();
    cache
        .channels()
        .insert(Some(guild_id), channel(10, "second"))
        .await
        .unwrap();

    assert!(cache.channels().get(first).await.unwrap().is_none());
    assert!(cache.channels().get(second).await.unwrap().is_some());
    assert_eq!(
        cache.channels().ids_in_guild(guild_id).await.unwrap(),
        vec![second]
    );
}

#[tokio::test]
async fn stale_expiry_records_are_compacted_relative_to_ttl_entries() {
    let cache = InMemoryCache::<TestModels>::new();
    for id in 10..110 {
        cache
            .guilds()
            .insert(guild(id, "without ttl"))
            .await
            .unwrap();
    }

    for index in 0..100 {
        let mut batch = cache.batch();
        batch.upsert_guild_with_ttl(guild(1, &index.to_string()), Duration::from_secs(60));
        cache.commit(batch).await.unwrap();
    }

    let stats = cache.stats().await.unwrap().unwrap();
    assert!(stats.pending_expiry_records <= 34);
    assert_eq!(stats.ttl_entries, 1);
}

#[tokio::test]
async fn guild_expiration_cascades_when_reading_its_channel_index() {
    let config = CacheConfig::new().with_guilds(ResourcePolicy::new().with_ttl(Duration::ZERO));
    let cache = InMemoryCache::<TestModels>::with_config(config);
    let guild_id = GuildId::new(1);
    let channel_id = ChannelId::new(9);

    cache.guilds().insert(guild(1, "temporary")).await.unwrap();
    cache
        .channels()
        .insert(Some(guild_id), channel(9, "temporary"))
        .await
        .unwrap();

    assert!(
        cache
            .channels()
            .ids_in_guild(guild_id)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(cache.channels().get(channel_id).await.unwrap().is_none());
}

#[tokio::test]
async fn stats_report_resource_and_index_counts() {
    let cache = InMemoryCache::<TestModels>::new();
    let guild_id = GuildId::new(1);
    cache.guilds().insert(guild(1, "server")).await.unwrap();
    cache
        .channels()
        .insert(Some(guild_id), channel(9, "general"))
        .await
        .unwrap();

    let stats = cache.stats().await.unwrap().unwrap();
    assert_eq!(stats.guilds, 1);
    assert_eq!(stats.channels, 1);
    assert_eq!(stats.guilds_with_channels, 1);
    assert_eq!(stats.channel_guild_links, 1);
}

#[tokio::test]
async fn shard_invalidation_removes_its_guilds_and_channels_only() {
    let cache = InMemoryCache::<TestModels>::new();
    let first_guild = GuildId::new(1);
    let second_guild = GuildId::new(2);
    let first_channel = ChannelId::new(9);
    let second_channel = ChannelId::new(10);
    let mut batch = cache.batch();
    batch
        .upsert_guild(guild(1, "first"))
        .upsert_channel(Some(first_guild), channel(9, "first"))
        .set_guild_shard(first_guild, 3)
        .upsert_guild(guild(2, "second"))
        .upsert_channel(Some(second_guild), channel(10, "second"))
        .set_guild_shard(second_guild, 4);
    cache.commit(batch).await.unwrap();

    assert_eq!(cache.invalidate_shard(3).await.unwrap(), Some(1));
    assert!(cache.guilds().get(first_guild).await.unwrap().is_none());
    assert!(cache.channels().get(first_channel).await.unwrap().is_none());
    assert!(cache.guilds().get(second_guild).await.unwrap().is_some());
    assert!(
        cache
            .channels()
            .get(second_channel)
            .await
            .unwrap()
            .is_some()
    );
}

#[test]
fn uses_api_guild_as_the_default_model() {
    let _: InMemoryCache<DefaultCacheModels> = InMemoryCache::new();
}
