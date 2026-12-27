# What is Oxicord?

Oxicord is a collection of Rust libraries to interact with the [Discord API](https://docs.discord.com/developers). You can use the main `oxicord` crate to build a bot, and pick only the crates you need.

> [!WARNING]
> Oxicord is in development. The API can change at any time, and some features are missing. See the [project status](./introduction/status.md).

## What you can build

Gateway bots, HTTP-only apps, or any scripts/tools using the Discord API.

## Design goals

- **Modular:** each part is its own crate, and can be used alone.
- **Typed:** API objects, routes and events have types.

## Who this guide is for

You should already know the basics of Rust. If you don't, start with the [Rust Book](https://doc.rust-lang.org/stable/book).

## Where to go next

- New to Oxicord? [Install it](./setup/oxicord.md), then [build your first app](./app/project-setup.md).
- Looking for a feature? See [Interactions](./interactions/overview.md) or [Messages](./messages/sending.md).
- Stuck? Read the [FAQ](./reference/faq.md), or ask on our [Discord server](https://discord.gg/aWQYDpxRmG).
