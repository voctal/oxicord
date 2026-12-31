<div align="center">
    <img src="https://github.com/voctal/rscord/raw/HEAD/crates/rscord/docs/images/rscord.svg" width="320" alt="Rscord">
    <br><br>
    <p>
        <a href="https://rscord.voctal.dev">Website</a> •
        <a href="https://rscord.voctal.dev/guide">Guide</a> •
        <a href="https://docs.rs/rscord_api_types">Docs</a> •
        <a href="https://discord.gg/aWQYDpxRmG">Discord</a>
    </p>
    <p>
        <a href="https://crates.io/crates/rscord_api_types"><img src="https://img.shields.io/crates/v/rscord_api_types?logo=rust&color=F74C00" alt="crates.io version" /></a>
        <a href="https://github.com/voctal/rscord/blob/main/Cargo.toml"><img src="https://img.shields.io/crates/msrv/rscord_api_types?logo=rust&label=MSRV&color=F74C00" alt="Minimum supported Rust version" /></a>
        <a href="https://github.com/voctal/rscord/blob/main/LICENSE"><img src="https://img.shields.io/crates/l/rscord_api_types" alt="License" /></a>
        <a href="https://discord.gg/aWQYDpxRmG"><img src="https://img.shields.io/discord/1336303640725553213?color=5865F2&logo=discord&logoColor=white" alt="Discord server" /></a>
        <a href="https://github.com/voctal/rscord/commits/main"><img alt="Last commit" src="https://img.shields.io/github/last-commit/voctal/rscord?logo=github&logoColor=ffffff" /></a>
    </p>
</div>

## About

Types of the Discord API. Structures, REST payloads and gateway events.

```rust
use rscord_api_types::v10::channel::{MessageFlags, RestCreateMessageBody};

let body = RestCreateMessageBody::new()
    .content("Hello!")
    .flags(MessageFlags::SUPPRESS_NOTIFICATIONS);

// The builder is optional, this is the same body
let same = RestCreateMessageBody {
    content: Some("Hello!".into()),
    flags: Some(MessageFlags::SUPPRESS_NOTIFICATIONS),
    ..Default::default()
};
assert_eq!(body, same);
```

## Features

- `gateway` (disabled by default) - The `v10::gateway` module with gateway types

## Naming convention

The prefix says where a type is used:

| Prefix    | Used for                                        | Examples                            |
| --------- | ----------------------------------------------- | ----------------------------------- |
| `Api`     | Objects sent by the HTTP API and/or the gateway | `ApiMessage`, `ApiPartialEmoji`     |
| `Rest`    | Only for the HTTP API                           | `RestCreateMessageBody`             |
| `Gateway` | Only for the gateway, in the `gateway` module   | `GatewayIdentify`, `GatewayIntents` |
| none      | Enums and flags, as they are shared             | `ChannelType`, `MessageFlags`       |

A type must not be in the `gateway` module if something outside of it needs it.

### REST types

The types of an endpoint are named after its variant in `Route`, with a suffix:
`Rest` + variant + suffix.

| Suffix     | Used for                                | Example with its route                                          |
| ---------- | --------------------------------------- | --------------------------------------------------------------- |
| `Body`     | The JSON body                           | `Route::CreateMessage` -> `RestCreateMessageBody`               |
| `Item`     | An item of the body, if it is an array  | `Route::BulkUpdateGuildRoles` -> `RestBulkUpdateGuildRolesItem` |
| `Query`    | The query string                        | `Route::ListMessages` -> `RestListMessagesQuery`                |
| `Response` | The response, if it isn't an `Api` type | `Route::PruneGuild` -> `RestPruneGuildResponse`                 |

- If a route takes different bodies, the name says which one, e.g. `RestCreateDmBody` and `RestCreateGroupDmBody`.
- Objects that are only sent in requests are `Rest` + object, e.g. `RestAttachment`.

### Other rules

- The JSON key `type` is always renamed to `kind`.
- `Partial` goes before the object: `ApiPartialChannel`.
- Enums and flags are singular (`GatewayCloseCode`), except the flags named `...Flags`, `...Intents` or `...Capabilities`.
- Acronyms are words: `GuildMfaLevel`, `InvalidApiVersion`.
- Flags are in `SCREAMING_SNAKE_CASE`.

## Optional fields

`?` after the name of a field in the Discord docs means that the key can be missing, and before its type
that the value can be `null`. So we sometimes need a double Option.

| Discord docs   | Field                          | `None` is                             |
| -------------- | ------------------------------ | ------------------------------------- |
| `field`: `T`   | `field: T`                     |                                       |
| `field?`: `T`  | `field: Option<T>`             | a missing key                         |
| `field`: `?T`  | `#[nullable] field: Option<T>` | `null`                                |
| `field?`: `?T` | `field: Option<Option<T>>`     | a missing key, `Some(None)` is `null` |

The last one is only used when the difference matters, mostly to remove a value in an update body (the builder
has a `null_{field}()` method for it). Otherwise it is an `Option<T>`, and a received `null` is `None`.

## Forward compatibility

Discord can add things at any time, so nothing new should fail to deserialize:

- Enums have an `Unknown` variant with the received value.
- Flags keep unknown bits.
- Enums of objects, like `ApiComponent`, are untagged and have an `Unknown` variant with the raw JSON.
- Unknown fields are ignored.

## Adding a type

Use macros of `rscord_macros`:

| Macro                          | Used for                                                                                                  |
| ------------------------------ | --------------------------------------------------------------------------------------------------------- |
| `#[discord_type]`              | Structs. Derives the common traits, and adds the serde attributes of optional fields                      |
| `#[derive(DiscordBuilder)]`    | Structs sent by the user. Adds `new(required fields)`, the setters, and `Default` if no field is required |
| `#[discord_enum(u8)]`          | Enums of numbers                                                                                          |
| `#[discord_str_enum]`          | Enums of strings                                                                                          |
| `#[discord_tagged_enum(Type)]` | Enums of structs, chosen with their `type` key                                                            |
| `discord_bitflags!`            | Flags                                                                                                     |

- Every field has the description of the Discord docs, and every type ends with `See <link to the docs>`.
- Timestamps are `Timestamp` from `jiff`, and ids are the ones of `rscord_snowflake`.

```rust,ignore
/// Body of [`Route::CreateExample`](crate::v10::routes::Route::CreateExample).
///
/// See <https://docs.discord.com/developers/...>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateExampleBody {
    /// The name of the example.
    pub name: String,
    /// The type of the example.
    #[serde(rename = "type")]
    pub kind: Option<ExampleType>,
}
```

## TODO

- Feature for each version (e.g. `v10`)
- Missing files: `audit_log.rs`, `auto_moderation.rs`, `guild_scheduled_event.rs`, `guild_template.rs`, `sku.rs`,
  `subscription.rs`, `soundboard.rs`, `stage_instance.rs`, `voice.rs`, `lobby.rs`...
