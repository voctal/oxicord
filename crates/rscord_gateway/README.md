<div align="center">
    <img src="https://github.com/voctal/rscord/raw/HEAD/docs/images/rscord.svg" width="320" alt="Rscord">
    <br><br>
    <p>
        <a href="https://rscord.voctal.dev">Website</a> •
        <a href="https://rscord.voctal.dev/guide">Guide</a> •
        <a href="https://docs.rs/rscord_gateway">Docs</a> •
        <a href="https://discord.gg/aWQYDpxRmG">Discord</a>
    </p>
    <p>
        <a href="https://crates.io/crates/rscord_gateway"><img src="https://img.shields.io/crates/v/rscord_gateway?logo=rust&color=F74C00" alt="crates.io version" /></a>
        <a href="https://github.com/voctal/rscord/blob/main/Cargo.toml"><img src="https://img.shields.io/crates/msrv/rscord_gateway?logo=rust&label=MSRV&color=F74C00" alt="Minimum supported Rust version" /></a>
        <a href="https://github.com/voctal/rscord/blob/main/LICENSE"><img src="https://img.shields.io/crates/l/rscord_gateway" alt="License" /></a>
        <a href="https://discord.gg/aWQYDpxRmG"><img src="https://img.shields.io/discord/1336303640725553213?color=5865F2&logo=discord&logoColor=white" alt="Discord server" /></a>
        <a href="https://github.com/voctal/rscord/commits/main"><img alt="Last commit" src="https://img.shields.io/github/last-commit/voctal/rscord?logo=github&logoColor=ffffff" /></a>
    </p>
</div>

## About

Library to connect to the Discord gateway.
Uses [tokio-tungstenite](https://crates.io/crates/tokio-tungstenite) for the websocket.

Most types (opcodes, intents, close codes, commands...) are in `rscord_api_types` (with its `gateway` feature enabled).

### Connect and process gateway events

This example fetches Discord recommended shard configuration, starts the gateway, and reads typed dispatches.

```ignore
let token = std::env::var("TOKEN").expect("the TOKEN environment variable is not set");

// Fetch the bot info & recommended number of shards
let rest = RestBuilder::default().token(token.clone()).build();
let bot_info: ApiGatewayBotInfo = rest
    .get("/gateway/bot")
    .await
    .expect("failed to fetch bot info");

// Create the gateway
let intents = GatewayIntents::GUILDS | GatewayIntents::GUILD_MESSAGES;
let mut gateway = GatewayBuilder::new(token, intents)
    .bot_info(&bot_info)
    .build()
    .expect("failed to build gateway");
gateway.start().expect("failed to start gateway");

while let Some((shard_id, event)) = gateway.next().await {
    match event {
        Ok(GatewayEvent::Dispatch(dispatch)) => match dispatch.data() {
            GatewayDispatchData::MessageCreate(message) => {
                println!("[{shard_id}] message: {}", message.message.content)
            }
            _ => println!("[{shard_id}] {}", dispatch.name()),
        },
        Ok(_) => {}
        Err(error) => {
            eprintln!("[{shard_id}] {error}");

            if error.is_fatal() {
                break;
            }
        }
    }
}
```

Documented dispatches are decoded into their API types. `RESUMED` and the events unknown to this version
of the crate are available through `GatewayDispatchData::Raw`.
Use `Gateway::next_raw` when you want to handle the original raw dispatch payload yourself.

See the `examples` folder for runnable examples.

### Get shard latency

Latency is `None` until the shard has completed a heartbeat.

```ignore
let mut gateway = GatewayBuilder::new(token, intents)
    .bot_info(&bot_info)
    .build()?;
gateway.start()?;

for shard in gateway.shards() {
    println!("Latency of shard {}: {:?}", shard.id(), shard.latency());
}
```

### Send commands

You can use a shard sender to send gateway commands. This example requests all members of a guild. You need the `GUILD_MEMBERS` intent.
Discord returns the members in `GUILD_MEMBERS_CHUNK` dispatches.

```ignore
use rscord_api_types::v10::gateway::GatewayRequestGuildMembers;
use rscord_snowflake::GuildId;

// ...

let guild_id = GuildId::new(123456789012345678);
let request = GatewayRequestGuildMembers::all(guild_id);

gateway
    .shard_for_guild(guild_id)
    .expect("the gateway does not run the shard for this guild")
    .sender()
    .send(&request)
    .await?;
```

## Gateway

A `Gateway` (cluster) runs one or more shards and merges their events into a single stream. To distribute a bot across
processes or machines, assign each process a disjoint range of shard IDs.

Use the same total shard count on every process, and assign each shard to exactly one process:

```ignore
// Server 1
GatewayBuilder::new(token, intents)
    .bot_info(&bot_info)
    .shards(0..8, 16)
    .build()?;
// Call `start()` on the built gateway.

// Server 2
GatewayBuilder::new(token, intents)
    .bot_info(&bot_info)
    .shards(8..16, 16)
    .build()?;
// Call `start()` on the built gateway.
```

For a multi-process bot:

- Use a shared `IdentifyQueue` (for example, using Redis) to share Discord identify limits across processes.

- Use a shared `SessionStore` if a shard may need to resume on another process.

## Features

- [x] Heartbeats, zombie connection detection, latency
- [x] Reconnecting with backoff, resuming sessions
- [x] Sharding, over many tasks or many processes
- [x] Identify queue, with the daily session start limit
- [x] Session store
- [x] Commands rate limit (120 per minute, per connection)
- [x] Transport compression (zstd by default, zlib optional)
- [x] Event filter
- [x] Graceful shutdown
- [ ] Payload compression (Identify.compress)
- [ ] SIMD JSON parsing

## Crate Features

The default features are `simd` and `zstd`.

- `zstd` enables zstd-stream transport compression. It is selected by default, and takes priority when `zlib` is also enabled.
- `zlib` enables zlib-stream transport compression and can be used without the default `zstd` feature.
- `simd` enables SIMD parsing (Not done yet)

## How does it work

We recommend you to read <https://docs.discord.com/developers/events/gateway>.

A `Shard` is one WebSocket connection.
`Gateway` runs each shard in its own Tokio task and merges their events into one stream.

Dispatch payloads stay as raw JSON in `Dispatch`. Decode them only if you need them. Events excluded
by `EventFilter` are dropped before their payload is copied.

### Multi-process bot

We provide in-memory implementations of `IdentifyQueue` and `SessionStore`, however for a multi-process bot, write your own implementations using something like Redis.

- `IdentifyQueue` handles Discord identify limits: <https://docs.discord.com/developers/events/gateway#identifying>.
  The default queue also respects the number of identifies left today given to `bot_info`, but it only counts the ones
  of its own process.
- `SessionStore` keeps the session ID, resume URL and sequence number needed to resume a shard after reconnecting.

### Commands and rate limits

`ShardSender` queues commands until the shard has an active session. Discord's command limit is 120 per minute per
connection, and starts over when that connection reconnects.

### Event handling

If the event buffer fills, a shard pauses reading from its WebSocket and stops heartbeating until the consumer catches
up. So keep event handling quick, or move slower work to another task.
