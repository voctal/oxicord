<div align="center">
    <img src="https://github.com/voctal/oxicord/raw/HEAD/crates/oxicord/docs/images/ferris.png" width="152" alt="Ferris">
    <h1>oxicord_voice</h1>
    <p>
        <a href="https://discord.gg/aWQYDpxRmG"><img src="https://img.shields.io/discord/1336303640725553213?color=5865F2&logo=discord&logoColor=white" alt="Discord server" /></a>
        <a href="https://github.com/voctal/oxicord/commits/main"><img alt="Last commit" src="https://img.shields.io/github/last-commit/voctal/oxicord?logo=github&logoColor=ffffff" /></a>
    </p>
</div>

## About

Library to connect to the Discord voice servers.
Uses [tokio-tungstenite](https://crates.io/crates/tokio-tungstenite) for the websocket.

Most types (opcodes, close codes...) are in `oxicord_api_types` (with its `voice` feature enabled).

> [!IMPORTANT]
> This crate is a work in progress: it can't send or receive audio yet.

## Features

- [x] Voice gateway v8 connection and identify
- [x] Heartbeats and zombie connection detection
- [x] Resuming sessions
- [x] Reconnecting with backoff
- [] UDP IP discovery and protocol selection
- [] End-to-end encryption (DAVE)
- [] Sending and receiving audio

## How does it work

We recommend you to read <https://docs.discord.com/developers/topics/voice-connections>.

A `VoiceConnection` connects to one voice server. It is driven by `next_event`: while it isn't polled, it doesn't heartbeat.

Until DAVE is supported, Discord only accepts the connection in Stage channels.
