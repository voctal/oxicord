<div align="center">
    <img src="https://github.com/voctal/rscord/raw/HEAD/crates/rscord/docs/images/rscord.svg" width="320" alt="Rscord">
    <br><br>
    <p>
        <a href="https://rscord.voctal.dev">Website</a> •
        <a href="https://rscord.voctal.dev/guide">Guide</a> •
        <a href="https://docs.rs/rscord_collectors">Docs</a> •
        <a href="https://discord.gg/aWQYDpxRmG">Discord</a>
    </p>
    <p>
        <a href="https://crates.io/crates/rscord_collectors"><img src="https://img.shields.io/crates/v/rscord_collectors?logo=rust&color=F74C00" alt="crates.io version" /></a>
        <a href="https://github.com/voctal/rscord/blob/main/Cargo.toml"><img src="https://img.shields.io/crates/msrv/rscord_collectors?logo=rust&label=MSRV&color=F74C00" alt="Minimum supported Rust version" /></a>
        <a href="https://github.com/voctal/rscord/blob/main/LICENSE"><img src="https://img.shields.io/crates/l/rscord_collectors" alt="License" /></a>
        <a href="https://discord.gg/aWQYDpxRmG"><img src="https://img.shields.io/discord/1336303640725553213?color=5865F2&logo=discord&logoColor=white" alt="Discord server" /></a>
        <a href="https://github.com/voctal/rscord/commits/main"><img alt="Last commit" src="https://img.shields.io/github/last-commit/voctal/rscord?logo=github&logoColor=ffffff" /></a>
    </p>
</div>

## About

Collect messages, component clicks, modals and other events right where you need them, without
splitting your code across event handlers.

## Setup

Create one `Collectors`, and give it every event of your gateway loop:

```ignore
let collectors = Collectors::new();

while let Some((_, event)) = gateway.next().await {
    let Ok(GatewayEvent::Dispatch(dispatch)) = event else {
        continue; // Handle the errors here
    };

    // An exclusive collector took this event, don't handle it again
    if collectors.dispatch(&dispatch).is_claimed() {
        continue;
    }

    tokio::spawn(handle(dispatch, collectors.clone()));
}
```

> [!WARNING]
> Never await a collector directly in this loop: the loop is what feeds it, so it would never
> receive anything. Spawn your handlers.

Bots that receive interactions over HTTP can use `collectors.interaction(&interaction)` instead,
and disable the default `gateway` feature.

## Wait for one answer

```rust,no_run
# use std::time::Duration;
# use rscord_api_types::v10::components::ComponentType;
# use rscord_collectors::{Collectors, EndReason};
# use rscord_snowflake::{ChannelId, GuildId, MessageId, UserId};
# async fn example(
#     collectors: Collectors, guild_id: GuildId, channel_id: ChannelId, message_id: MessageId,
#     user_id: UserId,
# ) -> Result<(), EndReason> {
let click = collectors
    .await_component()
    .guild(guild_id)
    .channel(channel_id)
    .message(message_id)
    .user(user_id)
    .custom_id("confirm")
    .custom_id_prefix("vote:")
    .component_type(ComponentType::Button)
    .filter(|interaction| interaction.locale.is_some())
    .timeout(Duration::from_secs(30))
    .await?;
# Ok(())
# }
```

Awaiting registers the collector. If the answer can arrive before that, register it first with
`arm`:

```rust,ignore
let answer = collectors.await_message().channel(channel_id).user(user_id).exclude_bots().arm();
context.reply_with(|r| r.content("What's your name?")).await?;
let answer = answer.await?;
```

## Collect several items

```rust,no_run
# use std::time::Duration;
# use rscord_collectors::Collectors;
# use rscord_snowflake::MessageId;
# async fn example(collectors: Collectors, message_id: MessageId) {
let mut clicks = collectors
    .components()
    .message(message_id)
    .idle(Duration::from_secs(60))
    .max(10)
    .buffer(64)
    .start();

while let Some(interaction) = clicks.next().await {
    // ...
}

println!("ended because {:?}", clicks.end_reason());
# }
```

Use `collect_all` instead of `start` to get every item at once, when the collector ends.

## What can be collected

| Several          | One                   | Item                                 | Exclusive by default |
| ---------------- | --------------------- | ------------------------------------ | -------------------- |
| `components()`   | `await_component()`   | `ApiInteraction`                     | Yes                  |
| `modals()`       | `await_modal()`       | `ApiInteraction`                     | Yes                  |
| `interactions()` | `await_interaction()` | `ApiInteraction`                     | Yes                  |
| `messages()`     | `await_message()`     | `GatewayMessageCreate`               | No                   |
| `reactions()`    | `await_reaction()`    | `Reaction` (added or removed)        | No                   |
| `event::<K>()`   | `await_event::<K>()`  | Anything, by implementing `Collect`  | `K::EXCLUSIVE`       |

An exclusive collector claims its events: the other exclusive collectors don't receive them. The
oldest collector has priority. Use `.shared()` or `.exclusive()` to change it.

Your gateway needs the intents of the events you collect, and its `EventFilter` must let them
through (including the message, channel, thread and guild deletions, which end the collectors
scoped to them).

## When a collector ends

- It reached its `max`, `timeout` (15 minutes by default) or `idle` time
- It was stopped or dropped
- The message, channel, thread or guild given to the builder was deleted
- One of its filters panicked
- The `Collectors` were closed or dropped

## Crate Features

- `gateway` (default): collect the events of `rscord_gateway`.
