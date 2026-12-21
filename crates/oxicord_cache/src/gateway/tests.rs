use oxicord_api_types::v10::{
    channel::{ApiChannel, ApiMessage},
    gateway::GatewayDispatchEvent,
    guild::ApiGuild,
    user::ApiUser,
};
use oxicord_snowflake::GuildId;

use crate::{CacheModel, CacheModels, GatewayApplyError, GuildAvailability, InMemoryCache};

#[derive(Debug, PartialEq, Eq)]
struct TestGuild {
    id: GuildId,
}

impl CacheModel for TestGuild {
    type Id = GuildId;

    fn id(&self) -> Self::Id {
        self.id
    }
}

impl From<ApiGuild> for TestGuild {
    fn from(guild: ApiGuild) -> Self {
        Self { id: guild.id }
    }
}

struct TestModels;

impl CacheModels for TestModels {
    type Guild = TestGuild;
    type Channel = ApiChannel;
    type User = ApiUser;
    type Message = ApiMessage;
}

#[tokio::test]
async fn unavailable_guild_event_preserves_cached_data() {
    let cache = InMemoryCache::<TestModels>::new();
    let id = GuildId::new(1);
    cache.guilds().insert(TestGuild { id }).await.unwrap();

    assert!(
        cache
            .apply_gateway_event(
                GatewayDispatchEvent::GuildDelete,
                r#"{"id":"1","unavailable":true}"#,
            )
            .await
            .is_ok_and(|handled| handled)
    );
    assert!(cache.guilds().get(id).await.unwrap().is_some());
    assert_eq!(
        cache.guilds().availability(id).await.unwrap(),
        Some(GuildAvailability::Unavailable)
    );
}

#[tokio::test]
async fn malformed_supported_payload_returns_decode_error() {
    let cache = InMemoryCache::<TestModels>::new();
    let result = cache
        .apply_gateway_event(GatewayDispatchEvent::ChannelCreate, r#"{"id":"bad"}"#)
        .await;

    assert!(matches!(result, Err(GatewayApplyError::Decode(_))));
}

#[tokio::test]
async fn channel_create_and_delete_dispatches_update_the_cache() {
    let cache = InMemoryCache::<TestModels>::new();
    let channel_id = oxicord_snowflake::ChannelId::new(2);
    let guild_id = GuildId::new(1);

    assert!(
        cache
            .apply_gateway_event(
                GatewayDispatchEvent::ChannelCreate,
                r#"{"id":"2","type":0,"guild_id":"1"}"#,
            )
            .await
            .unwrap()
    );
    assert_eq!(
        cache.channels().ids_in_guild(guild_id).await.unwrap(),
        vec![channel_id]
    );

    assert!(
        cache
            .apply_gateway_event(
                GatewayDispatchEvent::ChannelDelete,
                r#"{"id":"2","guild_id":"1"}"#,
            )
            .await
            .unwrap()
    );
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
async fn message_create_and_delete_dispatches_update_the_cache() {
    let cache = InMemoryCache::<TestModels>::new();
    let message_id = oxicord_snowflake::MessageId::new(2);
    let channel_id = oxicord_snowflake::ChannelId::new(3);
    let payload = r#"{
            "id":"2",
            "channel_id":"3",
            "author":{"id":"1","username":"bot","discriminator":"0","global_name":null,"avatar":null},
            "content":"hello",
            "timestamp":"2026-01-01T00:00:00Z",
            "edited_timestamp":null,
            "tts":false,
            "mention_everyone":false,
            "mentions":[],
            "mention_roles":[],
            "attachments":[],
            "embeds":[],
            "pinned":false,
            "type":0
        }"#;

    assert!(
        cache
            .apply_gateway_event(GatewayDispatchEvent::MessageCreate, payload)
            .await
            .unwrap()
    );
    assert!(cache.messages().get(message_id).await.unwrap().is_some());
    assert_eq!(
        cache.messages().in_channel(channel_id).await.unwrap().len(),
        1
    );

    assert!(
        cache
            .apply_gateway_event(
                GatewayDispatchEvent::MessageDelete,
                r#"{"id":"2","channel_id":"3"}"#,
            )
            .await
            .unwrap()
    );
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
async fn shard_invalidation_clears_gateway_channel_data() {
    let cache = InMemoryCache::<TestModels>::new();
    let channel_id = oxicord_snowflake::ChannelId::new(2);
    let guild_id = GuildId::new(1);
    cache
        .apply_gateway_event_from_shard(
            7,
            GatewayDispatchEvent::ChannelCreate,
            r#"{"id":"2","type":0,"guild_id":"1"}"#,
        )
        .await
        .unwrap();

    assert_eq!(cache.invalidate_shard(7).await.unwrap(), Some(1));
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
