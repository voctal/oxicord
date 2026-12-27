<div align="center">
    <img src="https://github.com/voctal/oxicord/raw/HEAD/crates/oxicord/docs/images/ferris.png" width="152" alt="Ferris">
    <h1>oxicord_rest</h1>
    <p>
        <a href="https://discord.gg/aWQYDpxRmG"><img src="https://img.shields.io/discord/1336303640725553213?color=5865F2&logo=discord&logoColor=white" alt="Discord server" /></a>
        <a href="https://github.com/voctal/oxicord/commits/main"><img alt="Last commit" src="https://img.shields.io/github/last-commit/voctal/oxicord?logo=github&logoColor=ffffff" /></a>
    </p>
</div>

## oxicord_rest

Library to interact with Discord REST API and CDN.
Uses [hyper](https://crates.io/crates/hyper) by default. For Cloudflare Workers,
enable the `cloudflare-workers` feature to use the Workers Fetch API. This
feature takes precedence if both transports are enabled.

## Requests

Use the request builder to set query parameters and JSON bodies.

```rust,ignore
let messages: Vec<ApiMessage> = rest
    .request()
    .get("/channels/123/messages")
    .query("limit", 50)
    .send()
    .await?;
```

Use `query_params` for a serializable Discord query type.

```rust,ignore
use oxicord_api_types::v10::guild::RestListGuildMembersQuery;

let query = RestListGuildMembersQuery::new().limit(100);
let members: Vec<ApiGuildMember> = rest.request()
    .get(Route::ListGuildMembers { guild_id })
    .query_params(&query)
    .send()
    .await?;
```

## Multipart requests

Use the field name specified by the endpoint for named uploads.

```rust,ignore
use oxicord_rest::MultipartForm;

let form = MultipartForm::new().file(
    "target_users_file",
    "users.csv",
    csv_bytes,
    Some("text/csv".into()),
);
rest.request()
    .put("/invites/example/target-users")
    .multipart(form)
    .send::<()>()
    .await?;
```

For message attachments, use:

```rust,ignore
let form = MultipartForm::new().attachment(0, "image.png", image_bytes, Some("image/png".into()));

rest.request()
    .post("/channels/123/messages")
    .multipart(form)
    .json(&serde_json::json!({"content": "Hello"}))
    .send::<ApiMessage>()
    .await?;
```

The form also supports individual and repeated text fields through `field`.
Uploads are buffered in memory. URL-encoded OAuth2 forms are a separate
encoding and are not provided by `MultipartForm`.

See `oxicord_cdn` for the CDN types and constants.

## Features

- [ ] Ratelimits
    - [ ] Global / Buckets
    - [ ] Sublimits
    - [ ] In-memory ratelimiter
    - [ ] Redis ratelimiter
- [ ] Concurrency
- [ ] Events
- [ ] Files
- [ ] SIMD

## How does it work (TODO)

- explain global = 50req/s or more
- explain "bucket" (and the hashing)
- explain burst vs sequential
- explain sublimits and how to register them and why
- explain that you need execute_webhook to prevent sequential from running

## TODO

- Routes helpers
- Ratelimiter
- A LOT of tests
- Sequential / Burst
- simd
- async redis ratelimiter
