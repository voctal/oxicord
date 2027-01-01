//! Runs shards against a scripted gateway on localhost.

use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

use futures_util::{SinkExt, StreamExt};
use rscord_api_types::v10::gateway::{
    ApiGatewayBotInfo, GatewayActivity, GatewayCapabilities, GatewayCloseCode,
    GatewayDispatchEvent, GatewayIntents, GatewayUpdatePresence,
};
use rscord_api_types::v10::user::PresenceStatus;
use rscord_gateway::{
    BoxError, BoxFuture, CloseMode, Compression, Dispatch, EventFilter, GatewayBuilder,
    GatewayDispatchData, GatewayError, GatewayEvent, IdentifyQueue, IdentifyRequest,
    InMemorySessionStore, RawGatewayEvent, Session, SessionStore, Shard, ShardId, ShardState,
};
use serde_json::{Value, json};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::Semaphore,
    time::timeout,
};
use tokio_tungstenite::{
    WebSocketStream, accept_hdr_async,
    tungstenite::{
        Message,
        handshake::server::{Request, Response},
        protocol::{CloseFrame, frame::coding::CloseCode},
    },
};

const WAIT: Duration = Duration::from_secs(10);
const TOKEN: &str = "test-token";

struct Server {
    listener: TcpListener,
}

impl Server {
    async fn bind() -> Self {
        Self {
            listener: TcpListener::bind("127.0.0.1:0").await.unwrap(),
        }
    }

    fn url(&self) -> String {
        format!("ws://{}", self.listener.local_addr().unwrap())
    }

    #[allow(clippy::result_large_err)]
    async fn accept(&self) -> Peer {
        let (stream, _) = timeout(WAIT, self.listener.accept())
            .await
            .expect("no client connected")
            .unwrap();

        let mut query = String::new();
        let ws = accept_hdr_async(stream, |request: &Request, response: Response| {
            query = request.uri().query().unwrap_or_default().to_owned();
            Ok(response)
        })
        .await
        .unwrap();

        let encoder = Encoder::from_query(&query);
        Peer { ws, query, encoder }
    }
}

enum Encoder {
    Plain,
    #[cfg(feature = "zlib")]
    Zlib(flate2::Compress),
    #[cfg(feature = "zstd")]
    Zstd(zstd::stream::write::Encoder<'static, Vec<u8>>),
}

impl Encoder {
    fn from_query(query: &str) -> Self {
        match query {
            #[cfg(feature = "zlib")]
            q if q.contains("compress=zlib-stream") => {
                Self::Zlib(flate2::Compress::new(flate2::Compression::default(), true))
            }
            #[cfg(feature = "zstd")]
            q if q.contains("compress=zstd-stream") => {
                Self::Zstd(zstd::stream::write::Encoder::new(Vec::new(), 3).unwrap())
            }
            _ => Self::Plain,
        }
    }

    fn encode(&mut self, json: String) -> Message {
        match self {
            Self::Plain => Message::text(json),
            #[cfg(feature = "zlib")]
            Self::Zlib(compress) => {
                let mut out = Vec::with_capacity(json.len() + 64);
                compress
                    .compress_vec(json.as_bytes(), &mut out, flate2::FlushCompress::Sync)
                    .unwrap();
                Message::binary(out)
            }
            #[cfg(feature = "zstd")]
            Self::Zstd(encoder) => {
                use std::io::Write;

                encoder.write_all(json.as_bytes()).unwrap();
                encoder.flush().unwrap();
                Message::binary(std::mem::take(encoder.get_mut()))
            }
        }
    }
}

enum Received {
    Json(Value),
    Close(Option<u16>),
}

struct Peer {
    ws: WebSocketStream<TcpStream>,
    query: String,
    encoder: Encoder,
}

impl Peer {
    async fn send(&mut self, payload: Value) {
        let message = self.encoder.encode(payload.to_string());
        self.ws.send(message).await.unwrap();
    }

    async fn send_hello(&mut self, interval_ms: u64) {
        self.send(json!({"op": 10, "d": {"heartbeat_interval": interval_ms}}))
            .await;
    }

    async fn send_ready(&mut self, session_id: &str, resume_url: &str) {
        self.send(json!({
            "op": 0, "s": 1, "t": "READY",
            "d": {
                "v": 10,
                "user": {"id": "1", "username": "bot", "discriminator": "0", "global_name": null, "avatar": null, "bot": true},
                "guilds": [{"id": "2", "unavailable": true}],
                "session_id": session_id,
                "resume_gateway_url": resume_url,
                "application": {"id": "1", "flags": 0}
            }
        }))
        .await;
    }

    async fn send_dispatch(&mut self, name: &str, sequence: u64, data: Value) {
        self.send(json!({"op": 0, "s": sequence, "t": name, "d": data}))
            .await;
    }

    /// The next payload, heartbeats (which it acknowledges) aside.
    async fn recv(&mut self) -> Received {
        loop {
            match self.recv_raw().await {
                Received::Json(payload) if payload["op"] == 1 => {
                    self.send(json!({"op": 11})).await;
                }
                other => return other,
            }
        }
    }

    async fn recv_raw(&mut self) -> Received {
        loop {
            let message = timeout(WAIT, self.ws.next())
                .await
                .expect("the client sent nothing")
                .expect("the connection ended")
                .unwrap();

            match message {
                Message::Text(text) => return Received::Json(serde_json::from_str(&text).unwrap()),
                Message::Close(frame) => return Received::Close(frame.map(|f| u16::from(f.code))),
                _ => {}
            }
        }
    }

    async fn recv_json(&mut self) -> Value {
        match self.recv().await {
            Received::Json(value) => value,
            Received::Close(code) => panic!("unexpected close {code:?}"),
        }
    }

    async fn expect_identify(&mut self, shard: (u32, u32)) -> Value {
        let identify = self.recv_json().await;
        assert_eq!(identify["op"], 2);
        assert_eq!(identify["d"]["token"], TOKEN);
        assert_eq!(identify["d"]["shard"], json!([shard.0, shard.1]));
        identify
    }

    async fn close(&mut self, code: u16) {
        let frame = CloseFrame {
            code: CloseCode::from(code),
            reason: "".into(),
        };
        let _ = self.ws.close(Some(frame)).await;
    }
}

fn builder(server: &Server, compression: Compression) -> GatewayBuilder {
    GatewayBuilder::new(
        TOKEN,
        GatewayIntents::GUILDS | GatewayIntents::GUILD_MESSAGES,
    )
    .url(server.url())
    .compression(compression)
}

fn shard(builder: GatewayBuilder) -> Shard {
    Shard::new(ShardId::new(0, 1), Arc::new(builder.into_config().unwrap()))
}

async fn next(shard: &mut Shard) -> RawGatewayEvent {
    timeout(WAIT, shard.next_event())
        .await
        .expect("no event")
        .expect("unexpected error")
}

async fn next_dispatch(shard: &mut Shard) -> Dispatch {
    loop {
        if let RawGatewayEvent::Dispatch(dispatch) = next(shard).await {
            return dispatch;
        }
    }
}

async fn handshake(server: &Server, compression: Compression) {
    let mut shard = shard(builder(server, compression));
    let mut peer = None;

    let script = async {
        let mut p = server.accept().await;
        p.send_hello(60_000).await;
        p.expect_identify((0, 1)).await;
        p.send_ready("session", &server.url()).await;
        p.send_dispatch("MESSAGE_CREATE", 2, json!({"content": "hello"}))
            .await;
        peer = Some(p);
    };

    let drive = async {
        assert!(matches!(next(&mut shard).await, RawGatewayEvent::Connected));
        assert_eq!(
            next_dispatch(&mut shard).await.kind(),
            GatewayDispatchEvent::Ready
        );
        let message = next_dispatch(&mut shard).await;
        assert_eq!(message.kind(), GatewayDispatchEvent::MessageCreate);
        assert_eq!(message.sequence(), 2);
        assert_eq!(shard.state(), ShardState::Ready);
        assert_eq!(shard.session().unwrap().sequence, 2);
        assert_eq!(message.decode::<Value>().unwrap()["content"], "hello");
    };

    tokio::join!(script, drive);
    let query = peer.unwrap().query;
    assert!(query.contains("v=10") && query.contains("encoding=json"));
}

#[tokio::test]
async fn identifies_and_yields_dispatches() {
    let server = Server::bind().await;
    handshake(&server, Compression::None).await;
}

#[cfg(feature = "zlib")]
#[tokio::test]
async fn reads_a_zlib_stream() {
    let server = Server::bind().await;
    handshake(&server, Compression::Zlib).await;
}

#[cfg(feature = "zstd")]
#[tokio::test]
async fn reads_a_zstd_stream() {
    let server = Server::bind().await;
    handshake(&server, Compression::Zstd).await;
}

#[tokio::test]
async fn identify_carries_the_configuration() {
    let server = Server::bind().await;
    let mut shard = shard(
        builder(&server, Compression::None)
            .large_threshold(100)
            .capabilities(GatewayCapabilities::CHANNEL_OBFUSCATION)
            .presence(
                GatewayUpdatePresence::new(PresenceStatus::Idle)
                    .with_activity(GatewayActivity::playing("tests")),
            ),
    );

    let script = async {
        let mut peer = server.accept().await;
        peer.send_hello(60_000).await;
        let identify = peer.expect_identify((0, 1)).await;

        assert_eq!(identify["d"]["intents"], 513);
        assert_eq!(identify["d"]["large_threshold"], 100);
        assert_eq!(identify["d"]["capabilities"], 1 << 15);
        assert_eq!(identify["d"]["presence"]["status"], "idle");
        assert_eq!(identify["d"]["presence"]["activities"][0]["name"], "tests");
        assert_eq!(identify["d"]["properties"]["browser"], "rscord");
        assert!(identify["d"].get("compress").is_none());
        peer.send_ready("s", &server.url()).await;
    };

    tokio::join!(script, async { next_dispatch(&mut shard).await });
}

#[tokio::test]
async fn heartbeats_carry_the_sequence_and_measure_latency() {
    let server = Server::bind().await;
    let mut shard = shard(builder(&server, Compression::None));
    let handle = shard.handle();

    let script = async {
        let mut peer = server.accept().await;
        peer.send_hello(100).await;
        peer.expect_identify((0, 1)).await;
        peer.send_ready("s", &server.url()).await;
        peer.send_dispatch("MESSAGE_CREATE", 2, json!({})).await;

        let mut sequences = Vec::new();
        while sequences.len() < 3 {
            if let Received::Json(payload) = peer.recv_raw().await {
                assert_eq!(payload["op"], 1);
                sequences.push(payload["d"].as_u64().expect("a sequence once ready"));
                peer.send(json!({"op": 11})).await;
            }
        }

        // The first heartbeat can come before the second event is read.
        assert!(matches!(sequences[0], 1 | 2));
        assert!(sequences[1..].iter().all(|&s| s == 2));
    };

    tokio::select! {
        () = script => {}
        _ = async { loop { let _ = shard.next_event().await; } } => unreachable!(),
    }

    assert!(handle.latency().expect("latency was measured") < Duration::from_secs(1));
}

#[tokio::test]
async fn heartbeats_before_ready_are_null() {
    let server = Server::bind().await;
    let mut shard = shard(builder(&server, Compression::None));

    let script = async {
        let mut peer = server.accept().await;
        peer.send_hello(50).await;
        peer.expect_identify((0, 1)).await;

        match peer.recv_raw().await {
            Received::Json(payload) => {
                assert_eq!(payload["op"], 1);
                assert!(payload["d"].is_null());
            }
            Received::Close(code) => panic!("closed with {code:?}"),
        }
    };

    tokio::select! {
        () = script => {}
        _ = async { loop { let _ = shard.next_event().await; } } => unreachable!(),
    }
}

#[tokio::test]
async fn reconnects_when_heartbeats_are_not_acknowledged() {
    let server = Server::bind().await;
    let mut shard = shard(builder(&server, Compression::None));

    let script = async {
        let mut peer = server.accept().await;
        peer.send_hello(100).await;
        peer.expect_identify((0, 1)).await;
        peer.send_ready("s", &server.url()).await;

        // The first heartbeat is never acknowledged, so the next tick reconnects instead of sending another.
        let mut heartbeats = 0;
        loop {
            match peer.recv_raw().await {
                Received::Json(payload) => {
                    assert_eq!(payload["op"], 1);
                    heartbeats += 1;
                }
                Received::Close(code) => {
                    assert_eq!(code, Some(4000));
                    break;
                }
            }
        }
        assert_eq!(heartbeats, 1);

        let mut second = server.accept().await;
        second.send_hello(60_000).await;
        let resume = second.recv_json().await;
        assert_eq!(resume["op"], 6);
        assert_eq!(resume["d"]["session_id"], "s");
        second.send_dispatch("RESUMED", 2, json!({})).await;
    };

    let drive = async {
        loop {
            if let Some(code) = disconnect_code(next(&mut shard).await) {
                assert_eq!(code, Some(4000));
                break;
            }
        }
        assert_eq!(
            next_dispatch(&mut shard).await.kind(),
            GatewayDispatchEvent::Resumed
        );
    };

    tokio::join!(script, drive);
}

fn disconnect_code(event: RawGatewayEvent) -> Option<Option<u16>> {
    match event {
        RawGatewayEvent::Disconnected { code, .. } => Some(code),
        _ => None,
    }
}

#[tokio::test]
async fn resumes_after_the_connection_is_closed() {
    let server = Server::bind().await;
    let mut shard = shard(builder(&server, Compression::None));

    let script = async {
        let mut first = server.accept().await;
        first.send_hello(60_000).await;
        first.expect_identify((0, 1)).await;
        first.send_ready("session-1", &server.url()).await;
        first.send_dispatch("MESSAGE_CREATE", 2, json!({})).await;
        first.send_dispatch("MESSAGE_CREATE", 3, json!({})).await;
        first.close(1001).await;

        let mut second = server.accept().await;
        second.send_hello(60_000).await;
        let resume = second.recv_json().await;
        assert_eq!(resume["op"], 6);
        assert_eq!(resume["d"]["token"], TOKEN);
        assert_eq!(resume["d"]["session_id"], "session-1");
        assert_eq!(resume["d"]["seq"], 3);
        second.send_dispatch("MESSAGE_CREATE", 4, json!({})).await;
        second.send_dispatch("RESUMED", 5, json!({})).await;
    };

    let drive = async {
        for _ in 0..3 {
            next_dispatch(&mut shard).await;
        }
        loop {
            match next(&mut shard).await {
                RawGatewayEvent::Disconnected { will_resume, .. } => {
                    assert!(will_resume);
                    break;
                }
                RawGatewayEvent::Dispatch(_) => panic!("events after the disconnect"),
                _ => {}
            }
        }
        assert_eq!(next_dispatch(&mut shard).await.sequence(), 4);
        assert_eq!(
            next_dispatch(&mut shard).await.kind(),
            GatewayDispatchEvent::Resumed
        );
        assert_eq!(shard.state(), ShardState::Ready);
    };

    tokio::join!(script, drive);
}

#[tokio::test]
async fn identifies_again_after_an_invalid_session() {
    let server = Server::bind().await;
    let store = InMemorySessionStore::new();
    let mut shard = shard(builder(&server, Compression::None).session_store(store.clone()));

    let script = async {
        let mut first = server.accept().await;
        first.send_hello(60_000).await;
        first.expect_identify((0, 1)).await;
        first.send_ready("old", &server.url()).await;
        first.send_dispatch("MESSAGE_CREATE", 2, json!({})).await;
        first.close(4000).await;

        let mut second = server.accept().await;
        second.send_hello(60_000).await;
        assert_eq!(second.recv_json().await["op"], 6);
        second.send(json!({"op": 9, "d": false})).await;
        match second.recv().await {
            Received::Close(code) => assert_eq!(code, Some(1000)),
            Received::Json(payload) => panic!("unexpected payload {payload}"),
        }

        let mut third = server.accept().await;
        third.send_hello(60_000).await;
        third.expect_identify((0, 1)).await;
        third.send_ready("new", &server.url()).await;
    };

    let drive = async {
        loop {
            if next_dispatch(&mut shard).await.kind() == GatewayDispatchEvent::Ready
                && shard.session().is_some_and(|s| s.id == "new")
            {
                break;
            }
        }
    };

    // Discord asks for a 1 to 5 seconds pause before identifying again.
    timeout(Duration::from_secs(20), async {
        tokio::join!(script, drive)
    })
    .await
    .expect("the shard did not recover");

    let stored = store.load(shard.id()).await.unwrap().unwrap();
    assert_eq!(stored.id, "new");
}

#[tokio::test]
async fn a_fatal_close_code_stops_the_shard() {
    let server = Server::bind().await;
    let mut shard = shard(builder(&server, Compression::None));

    let script = async {
        let mut peer = server.accept().await;
        peer.send_hello(60_000).await;
        peer.expect_identify((0, 1)).await;
        peer.close(4004).await;
    };

    let drive = async {
        loop {
            match timeout(WAIT, shard.next_event()).await.unwrap() {
                Ok(RawGatewayEvent::Disconnected { code, will_resume }) => {
                    assert_eq!(code, Some(4004));
                    assert!(!will_resume);
                }
                Ok(_) => {}
                Err(error) => {
                    assert!(error.is_fatal());
                    assert!(matches!(
                        error,
                        GatewayError::Fatal {
                            code: GatewayCloseCode::AuthenticationFailed
                        }
                    ));
                    break;
                }
            }
        }
        assert_eq!(shard.state(), ShardState::Fatal);
        assert!(shard.next_event().await.unwrap_err().is_fatal());
    };

    tokio::join!(script, drive);
}

#[tokio::test]
async fn sends_commands_once_ready() {
    let server = Server::bind().await;
    let mut shard = shard(builder(&server, Compression::None));
    let sender = shard.sender();

    // Queued before the session exists.
    let presence = GatewayUpdatePresence::new(PresenceStatus::Dnd)
        .with_activity(GatewayActivity::watching("the tests"));
    sender.send(&presence).await.unwrap();

    let script = async {
        let mut peer = server.accept().await;
        peer.send_hello(60_000).await;
        peer.expect_identify((0, 1)).await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        peer.send_ready("s", &server.url()).await;

        let command = peer.recv_json().await;
        assert_eq!(command["op"], 3);
        assert_eq!(command["d"]["status"], "dnd");
        assert_eq!(command["d"]["activities"][0]["type"], 3);
    };

    tokio::select! {
        () = script => {}
        _ = async { loop { let _ = shard.next_event().await; } } => unreachable!(),
    }
}

#[tokio::test]
async fn filters_events_but_keeps_handling_ready() {
    let server = Server::bind().await;
    let filter = EventFilter::of(&[GatewayDispatchEvent::MessageCreate]);
    let mut shard = shard(builder(&server, Compression::None).event_filter(filter));

    let script = async {
        let mut peer = server.accept().await;
        peer.send_hello(60_000).await;
        peer.expect_identify((0, 1)).await;
        peer.send_ready("s", &server.url()).await;
        peer.send_dispatch("TYPING_START", 2, json!({})).await;
        peer.send_dispatch("SOMETHING_NEW", 3, json!({})).await;
        peer.send_dispatch("MESSAGE_CREATE", 4, json!({})).await;
    };

    let drive = async {
        assert!(matches!(next(&mut shard).await, RawGatewayEvent::Connected));
        assert!(matches!(
            next(&mut shard).await,
            RawGatewayEvent::Ready { resumed: false }
        ));
        let first = next_dispatch(&mut shard).await;
        assert_eq!(first.kind(), GatewayDispatchEvent::MessageCreate);
        assert_eq!(first.sequence(), 4);
        assert_eq!(shard.session().unwrap().id, "s");
        assert_eq!(shard.session().unwrap().sequence, 4);
    };

    tokio::join!(script, drive);
}

#[tokio::test]
async fn unknown_events_keep_their_name() {
    let server = Server::bind().await;
    let mut shard = shard(builder(&server, Compression::None));

    let script = async {
        let mut peer = server.accept().await;
        peer.send_hello(60_000).await;
        peer.expect_identify((0, 1)).await;
        peer.send_ready("s", &server.url()).await;
        peer.send_dispatch("SOMETHING_NEW", 2, json!({"a": 1}))
            .await;
    };

    let drive = async {
        next_dispatch(&mut shard).await;
        let unknown = next_dispatch(&mut shard).await;
        assert_eq!(unknown.kind(), GatewayDispatchEvent::Unknown);
        assert_eq!(unknown.name(), "SOMETHING_NEW");
        assert_eq!(unknown.raw().get(), r#"{"a":1}"#);
    };

    tokio::join!(script, drive);
}

#[derive(Debug, Clone)]
struct GatedQueue {
    permits: Arc<Semaphore>,
    requests: Arc<AtomicUsize>,
}

impl IdentifyQueue for GatedQueue {
    fn acquire(&self, _request: IdentifyRequest) -> BoxFuture<'static, Result<(), BoxError>> {
        self.requests.fetch_add(1, Ordering::SeqCst);
        let permits = Arc::clone(&self.permits);

        Box::pin(async move {
            permits.acquire().await?.forget();
            Ok(())
        })
    }
}

#[tokio::test]
async fn waits_for_the_identify_queue_while_heartbeating() {
    let server = Server::bind().await;
    let queue = GatedQueue {
        permits: Arc::new(Semaphore::new(0)),
        requests: Arc::default(),
    };
    let mut shard = shard(builder(&server, Compression::None).identify_queue(queue.clone()));

    let script = async {
        let mut peer = server.accept().await;
        peer.send_hello(50).await;

        // Only heartbeats until the queue releases the shard.
        for _ in 0..2 {
            match peer.recv_raw().await {
                Received::Json(payload) => assert_eq!(payload["op"], 1),
                Received::Close(code) => panic!("closed with {code:?}"),
            }
            peer.send(json!({"op": 11})).await;
        }
        assert_eq!(queue.requests.load(Ordering::SeqCst), 1);

        queue.permits.add_permits(1);
        peer.expect_identify((0, 1)).await;
        peer.send_ready("s", &server.url()).await;
    };

    let drive = async { next_dispatch(&mut shard).await };

    let (_, ready) = tokio::join!(script, drive);
    assert_eq!(ready.kind(), GatewayDispatchEvent::Ready);
}

#[tokio::test]
async fn does_not_identify_over_the_session_start_limit() {
    let server = Server::bind().await;
    let info: ApiGatewayBotInfo = serde_json::from_value(json!({
        "url": server.url(),
        "shards": 1,
        "session_start_limit": {
            "total": 1000, "remaining": 0, "reset_after": 300, "max_concurrency": 1
        }
    }))
    .unwrap();
    let started = Instant::now();
    let mut shard = shard(builder(&server, Compression::None).bot_info(&info));

    let script = async {
        let mut peer = server.accept().await;
        peer.send_hello(60_000).await;
        let identify = peer.expect_identify((0, 1)).await;
        assert!(started.elapsed() >= Duration::from_millis(300));
        assert!(identify["d"].get("capabilities").is_none());
        peer.send_ready("s", &server.url()).await;
    };

    tokio::join!(script, async { next_dispatch(&mut shard).await });
}

#[tokio::test]
async fn resumes_a_session_found_in_the_store() {
    let server = Server::bind().await;
    let store = InMemorySessionStore::new();
    store
        .save(
            ShardId::new(0, 1),
            &Session {
                id: "stored".into(),
                resume_url: server.url(),
                sequence: 9,
            },
        )
        .await
        .unwrap();

    let mut shard = shard(builder(&server, Compression::None).session_store(store.clone()));

    let script = async {
        let mut peer = server.accept().await;
        peer.send_hello(60_000).await;
        let resume = peer.recv_json().await;
        assert_eq!(resume["op"], 6);
        assert_eq!(resume["d"]["session_id"], "stored");
        assert_eq!(resume["d"]["seq"], 9);
        peer.send_dispatch("MESSAGE_CREATE", 10, json!({})).await;
        peer.send_dispatch("RESUMED", 11, json!({})).await;
    };

    let drive = async {
        assert!(matches!(next(&mut shard).await, RawGatewayEvent::Connected));
        assert_eq!(next_dispatch(&mut shard).await.sequence(), 10);
        assert!(matches!(
            next(&mut shard).await,
            RawGatewayEvent::Ready { resumed: true }
        ));
        assert_eq!(
            next_dispatch(&mut shard).await.kind(),
            GatewayDispatchEvent::Resumed
        );
    };

    tokio::join!(script, drive);

    // The progress is stored once the session is active, and when closing.
    shard.close(CloseMode::Resumable).await;
    assert_eq!(store.load(shard.id()).await.unwrap().unwrap().sequence, 11);
}

#[tokio::test]
async fn closing_modes() {
    for (mode, expected_code, keeps_session) in [
        (CloseMode::Resumable, 4000, true),
        (CloseMode::Invalidate, 1000, false),
    ] {
        let server = Server::bind().await;
        let store = InMemorySessionStore::new();
        let mut shard = shard(builder(&server, Compression::None).session_store(store.clone()));

        let script = async {
            let mut peer = server.accept().await;
            peer.send_hello(60_000).await;
            peer.expect_identify((0, 1)).await;
            peer.send_ready("s", &server.url()).await;
            peer
        };
        let (mut peer, _) = tokio::join!(script, next_dispatch(&mut shard));

        let close = shard.close(mode);
        let observe = async {
            match peer.recv().await {
                Received::Close(code) => assert_eq!(code, Some(expected_code)),
                Received::Json(payload) => panic!("unexpected payload {payload}"),
            }
        };
        tokio::join!(close, observe);

        assert_eq!(shard.state(), ShardState::Closed);
        assert_eq!(
            store.load(shard.id()).await.unwrap().is_some(),
            keeps_session
        );
        assert!(matches!(
            shard.next_event().await,
            Err(GatewayError::Closed)
        ));
    }
}

#[tokio::test]
async fn gateway_runs_several_shards() {
    let server = Server::bind().await;
    let mut gateway = builder(&server, Compression::None)
        .shards(0..2, 2)
        .max_concurrency(2)
        .build()
        .unwrap();

    assert_eq!(gateway.shards().len(), 2);
    gateway.start().unwrap();

    let mut peers = Vec::new();
    for _ in 0..2 {
        let mut peer = server.accept().await;
        peer.send_hello(60_000).await;
        let identify = peer.recv_json().await;
        let number = identify["d"]["shard"][0].as_u64().unwrap() as u32;
        assert_eq!(identify["d"]["shard"][1], 2);
        peer.send_ready(&format!("session-{number}"), &server.url())
            .await;
        peers.push((number, peer));
    }

    let mut ready = [false; 2];
    while !ready.iter().all(|&r| r) {
        let (shard, event) = timeout(WAIT, gateway.next()).await.unwrap().unwrap();
        if let GatewayEvent::Dispatch(dispatch) = event.unwrap() {
            assert_eq!(dispatch.kind(), GatewayDispatchEvent::Ready);
            assert!(matches!(dispatch.data(), GatewayDispatchData::Ready(_)));
            ready[shard.number() as usize] = true;
        }
    }

    for handle in gateway.shards() {
        assert_eq!(handle.state(), ShardState::Ready);
    }
    assert!(gateway.shard(ShardId::new(1, 2)).is_some());
    assert!(gateway.shard(ShardId::new(0, 3)).is_none());

    let presence = GatewayUpdatePresence::new(PresenceStatus::Online);
    gateway
        .shard(ShardId::new(1, 2))
        .unwrap()
        .sender()
        .send(&presence)
        .await
        .unwrap();
    let (_, peer_one) = peers.iter_mut().find(|(n, _)| *n == 1).unwrap();
    assert_eq!(peer_one.recv_json().await["op"], 3);

    let observers = async {
        for (_, mut peer) in peers {
            match peer.recv().await {
                Received::Close(code) => assert_eq!(code, Some(1000)),
                Received::Json(payload) => panic!("unexpected payload {payload}"),
            }
        }
    };
    tokio::join!(gateway.shutdown(CloseMode::Invalidate), observers);
}

#[tokio::test]
async fn gateway_reports_fatal_errors_and_ends() {
    let server = Server::bind().await;
    let mut gateway = builder(&server, Compression::None).build().unwrap();
    gateway.start().unwrap();

    let mut peer = server.accept().await;
    peer.send_hello(60_000).await;
    peer.recv_json().await;
    peer.close(4014).await;

    let fatal = loop {
        let (shard, item) = timeout(WAIT, gateway.next())
            .await
            .unwrap()
            .expect("ended early");
        assert_eq!(shard, ShardId::new(0, 1));
        if let Err(error) = item {
            break error;
        }
    };

    assert!(matches!(
        fatal,
        GatewayError::Fatal {
            code: GatewayCloseCode::DisallowedIntents
        }
    ));
    assert!(timeout(WAIT, gateway.next()).await.unwrap().is_none());
}

#[tokio::test]
async fn gateway_next_raw_keeps_unmodeled_dispatch_data() {
    let server = Server::bind().await;
    let mut gateway = builder(&server, Compression::None).build().unwrap();
    gateway.start().unwrap();

    let mut peer = server.accept().await;
    peer.send_hello(60_000).await;
    peer.recv_json().await;
    peer.send_ready("session", &server.url()).await;
    peer.send_dispatch("SOMETHING_NEW", 2, json!({"value": 1}))
        .await;

    loop {
        let (_, event) = timeout(WAIT, gateway.next_raw())
            .await
            .unwrap()
            .expect("gateway ended early");
        if let Ok(RawGatewayEvent::Dispatch(dispatch)) = event
            && dispatch.kind() == GatewayDispatchEvent::Unknown
        {
            assert_eq!(dispatch.name(), "SOMETHING_NEW");
            assert_eq!(dispatch.raw().get(), r#"{"value":1}"#);
            break;
        }
    }

    let observer = async {
        match peer.recv().await {
            Received::Close(code) => assert_eq!(code, Some(1000)),
            Received::Json(payload) => panic!("unexpected payload {payload}"),
        }
    };
    tokio::join!(gateway.shutdown(CloseMode::Invalidate), observer);
}

#[tokio::test]
async fn gateway_rejects_commands_before_start_and_starting_twice() {
    let server = Server::bind().await;
    let mut gateway = builder(&server, Compression::None).build().unwrap();

    let presence = GatewayUpdatePresence::new(PresenceStatus::Online);
    assert!(matches!(
        gateway.update_presence(presence).await,
        Err(GatewayError::NotStarted)
    ));

    gateway.start().unwrap();
    assert!(matches!(gateway.start(), Err(GatewayError::AlreadyStarted)));
    gateway.shutdown(CloseMode::Invalidate).await;
}

#[tokio::test]
async fn starting_requires_a_runtime() {
    let mut gateway = GatewayBuilder::new("token", GatewayIntents::GUILDS)
        .build()
        .unwrap();
    let handle = std::thread::spawn(move || gateway.start());
    assert!(matches!(
        handle.join().unwrap(),
        Err(GatewayError::NoRuntime)
    ));
}
