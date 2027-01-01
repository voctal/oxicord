<div align="center">
    <img src="https://github.com/voctal/rscord/raw/HEAD/docs/images/rscord.svg" width="320" alt="Rscord">
    <br><br>
    <p>
        <a href="https://rscord.voctal.dev">Website</a> •
        <a href="https://rscord.voctal.dev/guide">Guide</a> •
        <a href="https://docs.rs/rscord">Docs</a> •
        <a href="https://discord.gg/aWQYDpxRmG">Discord</a>
    </p>
    <p>
        <a href="https://crates.io/crates/rscord"><img src="https://img.shields.io/crates/v/rscord?logo=rust&color=F74C00" alt="crates.io version" /></a>
        <a href="https://github.com/voctal/rscord/blob/main/Cargo.toml"><img src="https://img.shields.io/crates/msrv/rscord?logo=rust&label=MSRV&color=F74C00" alt="Minimum supported Rust version" /></a>
        <a href="https://github.com/voctal/rscord/blob/main/LICENSE"><img src="https://img.shields.io/crates/l/rscord" alt="License" /></a>
        <a href="https://discord.gg/aWQYDpxRmG"><img src="https://img.shields.io/discord/1336303640725553213?color=5865F2&logo=discord&logoColor=white" alt="Discord server" /></a>
        <a href="https://github.com/voctal/rscord/commits/main"><img alt="Last commit" src="https://img.shields.io/github/last-commit/voctal/rscord?logo=github&logoColor=ffffff" /></a>
    </p>
</div>

## About

Rscord is a collection of Rust libraries to interact with the Discord API.

The library is made to be performant, highly scalable, maintainable, extensible, fully documented, and easy to use.

The REST API v10+ and the gateway will be supported. The voice API will also be supported.

> [!IMPORTANT]
> `rscord` is in development. See https://rscord.voctal.dev for more info on the project!

## Crates

- `rscord` - The main crate
- `rscord_api_types` - The Discord API types
- `rscord_builders` - Builders for Discord structures (components, embeds, ...)
- `rscord_cache` - Cache implementations (in-memory, Redis...)
- `rscord_cdn` - CDN utils
- `rscord_collectors` - Collect messages, components, modals and other events
- `rscord_formatters` - Formatting utilities for messages
- `rscord_gateway` - Gateway implementation (WebSocket)
- `rscord_interactions` - HTTP interactions & webhooks
- `rscord_macros` - Macros for Rscord
- `rscord_patterns` - Discord regexes
- `rscord_rest` - REST http for the API
- `rscord_scripts` - Internal scripts for Rscord
- `rscord_snowflake` - Snowflake implementation and utilities
- `rscord_utils` - Utilities for Rscord
- `rscord_voice` - Voice player

Later:

- `rscord_pagination` - Pagination helper
- `rscord_framework` - Complex framework around Rscord
- `rscord_rpc` - Discord RPC
- `rscord_proxy` - HTTP proxy to share the REST rate limits between processes

## Bots using Rscord

- [Orion Bot](https://github.com/orionhosting/orion-bot) - made by us!

## TODO

- rustls
- `features`
- WASM
- ratelimits (error/waiting configurable by endpoint)
