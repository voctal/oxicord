#![cfg(feature = "gateway")]

use std::{
    borrow::Cow,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use futures_util::FutureExt;
use rscord_api_types::v10::{
    components::ComponentType,
    gateway::{GatewayDispatchEvent, GatewayTypingStart},
    interactions::ApiInteraction,
};
use rscord_collectors::{Collect, Collectors, EndReason, Event, Outcome, Reaction};
use rscord_gateway::GatewayDispatchData as Data;
use rscord_snowflake::{ChannelId, GuildId, MessageId, UserId};
use serde_json::{Value, json};

const GUILD: u64 = 1;
const CHANNEL: u64 = 2;
const MESSAGE: u64 = 3;
const USER: u64 = 4;
const SECOND: Duration = Duration::from_secs(1);

fn user(id: u64) -> Value {
    json!({
        "id": id.to_string(), "username": "user", "discriminator": "0",
        "global_name": null, "avatar": null,
    })
}

fn message(channel: u64, author: Value, content: &str) -> Data {
    let message = json!({
        "id": MESSAGE.to_string(), "channel_id": channel.to_string(), "author": author,
        "content": content, "timestamp": "2026-01-01T00:00:00Z", "edited_timestamp": null,
        "tts": false, "mention_everyone": false, "mentions": [], "mention_roles": [],
        "attachments": [], "embeds": [], "pinned": false, "type": 0,
        "guild_id": GUILD.to_string(),
    });
    Data::MessageCreate(Box::new(serde_json::from_value(message).unwrap()))
}

fn interaction(kind: u8, user_id: u64, data: Value) -> ApiInteraction {
    let Data::MessageCreate(source) = message(CHANNEL, user(9), "") else {
        unreachable!()
    };
    serde_json::from_value(json!({
        "id": "10", "application_id": "11", "type": kind, "data": data,
        "guild_id": GUILD.to_string(), "channel_id": CHANNEL.to_string(),
        "user": user(user_id), "token": "token", "version": 1,
        "message": serde_json::to_value(source.message).unwrap(),
        "app_permissions": "0", "entitlements": [],
        "authorizing_integration_owners": {}, "attachment_size_limit": 0,
    }))
    .unwrap()
}

fn click(user_id: u64, custom_id: &str) -> ApiInteraction {
    interaction(
        3,
        user_id,
        json!({ "custom_id": custom_id, "component_type": 2 }),
    )
}

fn send(collectors: &Collectors, content: &str) -> Outcome {
    collectors.dispatch_data(
        GatewayDispatchEvent::MessageCreate,
        &message(CHANNEL, user(USER), content),
    )
}

#[tokio::test]
async fn scopes_and_filters_select_messages() {
    let collectors = Collectors::new();
    let mut collector = collectors
        .messages()
        .guild(GuildId::new(GUILD))
        .channel(ChannelId::new(CHANNEL))
        .user(UserId::new(USER))
        .user(UserId::new(5))
        .filter(|event| event.message.content.starts_with("yes"))
        .filter(|event| event.message.content.len() < 6)
        .exclude_bots()
        .start();

    let kind = GatewayDispatchEvent::MessageCreate;
    let mut bot = user(USER);
    bot["bot"] = json!(true);
    for ignored in [
        message(CHANNEL + 100, user(USER), "yes"),
        message(CHANNEL, user(99), "yes"),
        message(CHANNEL, user(USER), "no"),
        message(CHANNEL, user(USER), "yes but too long"),
        message(CHANNEL, bot, "yes"),
    ] {
        assert_eq!(collectors.dispatch_data(kind, &ignored).collected(), 0);
    }

    let outcome = send(&collectors, "yes 1");
    assert_eq!(outcome.collected(), 1);
    assert!(!outcome.is_claimed());
    let _ = collectors.dispatch_data(kind, &message(CHANNEL, user(5), "yes 2"));

    assert_eq!(collector.next().await.unwrap().message.content, "yes 1");
    assert_eq!(collector.next().await.unwrap().message.content, "yes 2");
    assert!(collector.next().now_or_never().is_none());
}

#[tokio::test]
async fn an_empty_list_of_users_accepts_nobody() {
    let collectors = Collectors::new();
    let _collector = collectors.messages().users([]).start();
    assert_eq!(send(&collectors, "hi").collected(), 0);
}

#[tokio::test]
async fn components_match_custom_ids_types_and_message() {
    let collectors = Collectors::new();
    let collector = collectors
        .components()
        .message(MessageId::new(MESSAGE))
        .custom_id("ok")
        .custom_ids(["yes", "no"])
        .custom_id_prefix("vote:")
        .component_type(ComponentType::Button)
        .start();

    for id in ["ok", "yes", "no", "vote:1"] {
        assert!(
            collectors.interaction(&click(USER, id)).is_claimed(),
            "{id}"
        );
    }
    assert!(!collectors.interaction(&click(USER, "okay")).is_claimed());

    let select = json!({ "custom_id": "ok", "component_type": 3, "values": [] });
    assert!(
        !collectors
            .interaction(&interaction(3, USER, select))
            .is_claimed()
    );
    let modal = json!({ "custom_id": "ok", "components": [] });
    assert!(
        !collectors
            .interaction(&interaction(5, USER, modal))
            .is_claimed()
    );
    assert_eq!(collector.collected(), 4);

    let other = collectors
        .components()
        .message(MessageId::new(MESSAGE + 1))
        .start();
    assert!(!collectors.interaction(&click(USER, "other")).is_claimed());
    drop(other);
}

#[tokio::test]
async fn gateway_interactions_reach_modal_collectors() {
    let collectors = Collectors::new();
    let modal = collectors.await_modal().custom_id("form").arm();
    let data = json!({ "custom_id": "form", "components": [] });

    let outcome = collectors.dispatch_data(
        GatewayDispatchEvent::InteractionCreate,
        &Data::InteractionCreate(Box::new(interaction(5, USER, data))),
    );
    assert!(outcome.is_claimed());
    assert!(modal.await.is_ok());
}

#[tokio::test]
async fn an_exclusive_event_goes_to_the_oldest_collector_and_the_shared_ones() {
    let collectors = Collectors::new();
    let first = collectors.components().max(1).start();
    let second = collectors.components().start();
    let shared = collectors.components().shared().start();

    let outcome = collectors.interaction(&click(USER, "a"));
    assert!(outcome.is_claimed());
    assert_eq!(outcome.collected(), 2);
    assert_eq!(
        [first.collected(), second.collected(), shared.collected()],
        [1, 0, 1]
    );

    // The first one ended, so the second one takes over.
    let _ = collectors.interaction(&click(USER, "b"));
    assert_eq!(
        [first.collected(), second.collected(), shared.collected()],
        [1, 1, 2]
    );

    drop(second);
    assert!(!collectors.interaction(&click(USER, "c")).is_claimed());
}

#[tokio::test]
async fn messages_can_be_claimed() {
    let collectors = Collectors::new();
    let _collector = collectors.messages().exclusive().start();
    assert!(send(&collectors, "hi").is_claimed());
}

#[tokio::test(start_paused = true)]
async fn an_armed_answer_is_not_missed() {
    let collectors = Collectors::new();
    let answer = collectors.await_message().arm();
    let _ = send(&collectors, "first");
    let _ = send(&collectors, "second");
    assert_eq!(answer.await.unwrap().message.content, "first");
    assert_eq!(collectors.active(), 0);

    let timeout = collectors.await_message().timeout(SECOND).await;
    assert_eq!(timeout.unwrap_err(), EndReason::Timeout);
}

#[tokio::test]
async fn a_waiting_task_is_woken_up() {
    let collectors = Collectors::new();
    let mut collector = collectors.messages().no_timeout().start();
    let task = tokio::spawn(async move { collector.next().await });
    tokio::task::yield_now().await;
    let _ = send(&collectors, "hi");
    assert_eq!(task.await.unwrap().unwrap().message.content, "hi");
}

#[tokio::test(start_paused = true)]
async fn idle_restarts_on_each_item_but_not_the_timeout() {
    let collectors = Collectors::new();
    let mut idle = collectors.messages().idle(SECOND * 10).start();
    let mut total = collectors
        .messages()
        .idle(SECOND * 10)
        .timeout(SECOND * 12)
        .start();

    tokio::time::advance(SECOND * 8).await;
    let _ = send(&collectors, "hi");
    assert!(idle.next().await.is_some());
    assert!(total.next().await.is_some());

    let start = tokio::time::Instant::now();
    assert!(total.next().await.is_none());
    assert_eq!(start.elapsed().as_secs(), 4);
    assert_eq!(total.end_reason(), Some(EndReason::Timeout));
    assert!(idle.next().await.is_none());
    assert_eq!(start.elapsed().as_secs(), 10);
    assert_eq!(idle.end_reason(), Some(EndReason::Idle));
}

#[tokio::test(start_paused = true)]
async fn nothing_is_collected_after_the_deadline_even_if_not_polled() {
    let collectors = Collectors::new();
    let mut collector = collectors.components().timeout(SECOND).start();
    assert!(collectors.interaction(&click(USER, "a")).is_claimed());

    tokio::time::advance(SECOND * 2).await;
    assert!(!collectors.interaction(&click(USER, "b")).is_claimed());
    assert_eq!(collectors.active(), 0);

    // What was collected in time is still there.
    assert!(collector.next().await.is_some());
    assert!(collector.next().await.is_none());
}

#[tokio::test]
async fn very_long_durations_do_not_overflow() {
    let collectors = Collectors::new();
    let mut collector = collectors
        .messages()
        .timeout(Duration::MAX)
        .idle(Duration::MAX)
        .start();
    let _ = send(&collectors, "hi");
    assert!(collector.next().await.is_some());
}

#[tokio::test]
async fn limits_end_the_collector() {
    let collectors = Collectors::new();
    let all = collectors.messages().max(2).collect_all();
    for content in ["a", "b", "c"] {
        let _ = send(&collectors, content);
    }
    let all = all.await;
    assert_eq!(all.items.len(), 2);
    assert_eq!(all.reason, EndReason::Limit);

    let mut none = collectors.messages().max(0).start();
    assert!(none.next().await.is_none());
}

#[tokio::test]
async fn a_full_buffer_drops_without_claiming() {
    let collectors = Collectors::new();
    let mut collector = collectors.components().buffer(1).start();
    assert!(collectors.interaction(&click(USER, "a")).is_claimed());
    assert!(!collectors.interaction(&click(USER, "b")).is_claimed());
    assert_eq!((collector.collected(), collector.dropped()), (1, 1));

    collector.next().await.unwrap();
    assert!(collectors.interaction(&click(USER, "c")).is_claimed());
}

#[tokio::test]
async fn stopping_dropping_and_closing_unregister() {
    let collectors = Collectors::new();
    let mut stopped = collectors.messages().start();
    let handle = stopped.handle();
    let _ = send(&collectors, "hi");
    handle.stop();
    assert_eq!(collectors.active(), 0);
    assert_eq!(send(&collectors, "late").collected(), 0);
    assert!(stopped.next().await.is_some());
    assert!(stopped.next().await.is_none());
    assert_eq!(handle.end_reason(), Some(EndReason::Stopped));

    drop(collectors.messages().start());
    assert_eq!(collectors.active(), 0);

    let closed = collectors.await_message().arm();
    collectors.close();
    assert_eq!(closed.await.unwrap_err(), EndReason::Closed);

    let orphan = collectors.await_message().arm();
    drop(collectors);
    assert_eq!(orphan.await.unwrap_err(), EndReason::Closed);
}

#[tokio::test]
async fn a_panicking_filter_only_ends_its_collector() {
    let collectors = Collectors::new();
    let broken = collectors
        .await_message()
        .filter(|_| panic!("expected"))
        .arm();
    let healthy = collectors.await_message().arm();

    assert_eq!(send(&collectors, "hi").collected(), 1);
    assert_eq!(broken.await.unwrap_err(), EndReason::FilterPanicked);
    assert!(healthy.await.is_ok());
}

#[tokio::test]
async fn filters_can_use_the_collectors() {
    let collectors = Collectors::new();
    let seen = Arc::new(AtomicUsize::new(0));
    let (inner, counter) = (collectors.clone(), Arc::clone(&seen));
    // The nested collector is owned by the filter, so ending one drops the other.
    let nested = collectors.reactions().start();
    let answer = collectors
        .await_message()
        .filter(move |_| {
            let _ = &nested;
            drop(inner.messages().start());
            counter.store(inner.active(), Ordering::Relaxed);
            true
        })
        .arm();

    let _ = send(&collectors, "hi");
    assert_eq!(seen.load(Ordering::Relaxed), 2);
    assert!(answer.await.is_ok());
    assert_eq!(collectors.active(), 0);
}

#[tokio::test]
async fn deleting_the_target_ends_the_collector() {
    let collectors = Collectors::new();
    let message = collectors
        .await_component()
        .message(MessageId::new(MESSAGE))
        .arm();
    let bulk = collectors
        .await_component()
        .message(MessageId::new(MESSAGE + 1))
        .arm();
    let channel = collectors
        .await_message()
        .channel(ChannelId::new(CHANNEL))
        .arm();
    let guild = collectors.await_message().guild(GuildId::new(GUILD)).arm();

    let dispatch = |name: &str, data: Value| {
        let kind = GatewayDispatchEvent::from_name(name);
        let data = match kind {
            GatewayDispatchEvent::MessageDelete => {
                Data::MessageDelete(serde_json::from_value(data).unwrap())
            }
            GatewayDispatchEvent::MessageDeleteBulk => {
                Data::MessageDeleteBulk(serde_json::from_value(data).unwrap())
            }
            GatewayDispatchEvent::ChannelDelete => {
                Data::ChannelDelete(serde_json::from_value(data).unwrap())
            }
            _ => Data::GuildDelete(serde_json::from_value(data).unwrap()),
        };
        let _ = collectors.dispatch_data(kind, &data);
        collectors.active()
    };

    assert_eq!(
        dispatch("MESSAGE_DELETE", json!({ "id": "3", "channel_id": "2" })),
        3
    );
    assert_eq!(
        dispatch(
            "MESSAGE_DELETE_BULK",
            json!({ "ids": ["4"], "channel_id": "2" })
        ),
        2
    );
    assert_eq!(
        dispatch("CHANNEL_DELETE", json!({ "id": "2", "type": 0 })),
        1
    );
    // An outage is not a deletion.
    assert_eq!(
        dispatch("GUILD_DELETE", json!({ "id": "1", "unavailable": true })),
        1
    );
    assert_eq!(dispatch("GUILD_DELETE", json!({ "id": "1" })), 0);

    for reason in [
        message.await.unwrap_err(),
        bulk.await.unwrap_err(),
        channel.await.unwrap_err(),
        guild.await.unwrap_err(),
    ] {
        assert_eq!(reason, EndReason::TargetDeleted);
    }
}

#[tokio::test]
async fn reactions_are_collected_when_added_and_removed() {
    let collectors = Collectors::new();
    let mut collector = collectors
        .reactions()
        .message(MessageId::new(MESSAGE))
        .start();
    let data = json!({
        "user_id": "4", "channel_id": "2", "message_id": "3",
        "emoji": { "id": null, "name": "🔥" }, "burst": false, "type": 0,
    });

    let _ = collectors.dispatch_data(
        GatewayDispatchEvent::MessageReactionAdd,
        &Data::MessageReactionAdd(serde_json::from_value(data.clone()).unwrap()),
    );
    let _ = collectors.dispatch_data(
        GatewayDispatchEvent::MessageReactionRemove,
        &Data::MessageReactionRemove(serde_json::from_value(data).unwrap()),
    );

    let added = collector.next().await.unwrap();
    assert!(added.is_added());
    assert_eq!(added.user_id(), UserId::new(USER));
    assert_eq!(added.emoji().name.as_deref(), Some("🔥"));
    assert!(matches!(collector.next().await, Some(Reaction::Removed(_))));
}

struct Typing;

impl Collect for Typing {
    type Item = GatewayTypingStart;
    const EVENTS: &'static [GatewayDispatchEvent] = &[GatewayDispatchEvent::TypingStart];

    fn extract(event: Event<'_>) -> Option<Cow<'_, Self::Item>> {
        match event {
            Event::Dispatch(Data::TypingStart(typing)) => Some(Cow::Borrowed(typing)),
            _ => None,
        }
    }
}

#[tokio::test]
async fn custom_kinds_are_scoped_too() {
    let collectors = Collectors::new();
    let typing = collectors
        .await_event::<Typing>()
        .user(UserId::new(USER))
        .arm();
    let _ = send(&collectors, "not typing");
    for user in ["99", "4"] {
        let data = json!({ "channel_id": "2", "user_id": user, "timestamp": 0 });
        let _ = collectors.dispatch_data(
            GatewayDispatchEvent::TypingStart,
            &Data::TypingStart(serde_json::from_value(data).unwrap()),
        );
    }
    assert_eq!(typing.await.unwrap().user_id, UserId::new(USER));
}

#[test]
fn everything_can_be_sent_to_a_task() {
    fn check<T: Send + 'static>(_: &T) {}
    let collectors = Collectors::new();
    let builder = collectors.messages();
    check(&builder);
    check(&builder.start());
    check(&collectors.await_component().arm());
    check(&collectors.await_component().into_future());
    check(&collectors.messages().collect_all());
    check(&collectors);
}
