use std::sync::Arc;

use rscord_api_types::v10::{
    channel::{RestCreateMessageBody, RestGuildSearchQuery},
    interactions::RestInteractionResponseMessage,
    user::RestListMyGuildsQuery,
    webhook::RestExecuteWebhookBody,
};
use rscord_cache::InMemoryCache;
use rscord_rest::Rest;
use rscord_snowflake::{ApplicationId, ChannelId, GuildId, MessageId, RoleId, UserId, WebhookId};

use super::*;
use crate::api::Api;

fn api() -> Api {
    Api::with_cache(
        Arc::new(Rest::without_token()),
        Arc::new(InMemoryCache::new()),
    )
}

fn is_send<T: Send>(_: &T) {}

#[test]
fn stores_the_settings() {
    let api = api();
    let pending = api
        .add_guild_member_role(GuildId::new(1), UserId::new(2), RoleId::new(3))
        .reason("because")
        .ratelimit(RatelimitPolicy::Fail)
        .retries(2);
    let (request, _) = pending.prepare();
    let request = request.as_request();

    assert_eq!(request.method.as_str(), "PUT");
    assert_eq!(request.path, "/guilds/1/members/2/roles/3");
    assert_eq!(request.audit_log_reason.as_deref(), Some("because"));
    assert_eq!(request.ratelimit_policy, Some(RatelimitPolicy::Fail));
    assert_eq!(request.max_retries, Some(2));
}

#[test]
fn accepts_borrowed_and_owned_queries() {
    let api = api();
    let query = RestListMyGuildsQuery::new().limit(5u8);

    for pending in [
        api.list_my_guilds().query(&query),
        api.list_my_guilds().query(query.clone()),
    ] {
        let (request, _) = pending.prepare();
        assert_eq!(
            request.as_request().query,
            [("limit".to_owned(), "5".to_owned())]
        );
    }
}

#[test]
fn files_are_added_to_the_body() {
    let api = api();
    let body = RestCreateMessageBody::new().content("hi");
    let files = MultipartForm::new().attachment(0, "a.txt", "a", None);
    let (request, _) = api
        .create_message(ChannelId::new(1), body)
        .files(files)
        .prepare();

    assert!(request.as_request().body.is_some());
    assert!(request.as_request().multipart.is_some());
}

#[test]
fn followups_always_wait_for_the_message() {
    let api = api();
    let (request, _) = api
        .create_interaction_followup(
            ApplicationId::new(1),
            "token",
            RestInteractionResponseMessage::new().content("hi"),
        )
        .prepare();

    assert_eq!(
        request.as_request().query,
        [("wait".to_owned(), "true".to_owned())]
    );
}

#[test]
fn required_queries_are_sent() {
    let api = api();
    let query = RestGuildSearchQuery::new().limit(5u8);
    let (request, _) = api.guild_search(GuildId::new(1), query).prepare();

    assert_eq!(
        request.as_request().query,
        [("limit".to_owned(), "5".to_owned())]
    );
}

/// Doesn't send anything, it only has to compile.
#[test]
fn futures_are_send() {
    let api = api();
    is_send(&api.get_channel(ChannelId::new(1)).into_future());
    is_send(
        &api.delete_message(ChannelId::new(1), MessageId::new(2))
            .discard(),
    );
    is_send(&api.get_channel(ChannelId::new(1)).uncached());
    is_send(&api.list_my_guilds().raw());

    // The token and the emoji are not borrowed by the request.
    let webhook = {
        let token = String::from("token");
        api.execute_webhook(WebhookId::new(1), &token, RestExecuteWebhookBody::new())
    };
    is_send(&webhook.into_future());
}

#[test]
fn debug_hides_the_token() {
    let api = api();
    let pending = api.get_webhook_by_token(WebhookId::new(1), "secret");
    assert!(!format!("{pending:?}").contains("secret"));
}

/// Answers every request with this JSON body.
fn api_with_response(body: &'static str) -> Api {
    use std::io::{Read, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let _ = stream.read(&mut [0; 4096]);
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });

    let rest = rscord_rest::RestBuilder::default()
        .api(format!("http://{address}"))
        .build();
    Api::with_cache(Arc::new(rest), Arc::new(InMemoryCache::new()))
}

const CHANNEL: &str = r#"{"id":"1","type":0,"guild_id":"2"}"#;

async fn is_cached(api: &Api) -> bool {
    let channel = api.cache().channels().get(ChannelId::new(1)).await;
    channel.unwrap().is_some()
}

#[tokio::test]
async fn only_awaiting_caches_the_response() {
    let api = api_with_response(CHANNEL);
    let id = ChannelId::new(1);

    api.get_channel(id).uncached().await.unwrap();
    api.get_channel(id).raw().await.unwrap();
    api.get_channel(id).discard().await.unwrap();
    assert!(!is_cached(&api).await);

    api.get_channel(id).await.unwrap();
    assert!(is_cached(&api).await);
}

#[tokio::test]
async fn deletes_always_update_the_cache() {
    let api = api_with_response(CHANNEL);
    let id = ChannelId::new(1);

    api.get_channel(id).await.unwrap();
    api.delete_channel(id).await.unwrap();
    assert!(!is_cached(&api).await);

    api.get_channel(id).await.unwrap();
    api.delete_channel(id).raw().await.unwrap();
    assert!(!is_cached(&api).await);

    api.get_channel(id).await.unwrap();
    api.delete_channel(id).discard().await.unwrap();
    assert!(!is_cached(&api).await);
}

#[tokio::test]
async fn deletes_update_the_cache_when_parsing_fails() {
    let api = api_with_response("{}");
    let channel = serde_json::from_str(CHANNEL).unwrap();
    api.cache_channel(&channel).await.unwrap();

    assert!(api.delete_channel(ChannelId::new(1)).await.is_err());
    assert!(!is_cached(&api).await);
}
