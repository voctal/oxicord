<div align="center">
    <img src="https://github.com/voctal/rscord/raw/HEAD/crates/rscord/docs/images/rscord.svg" width="320" alt="Rscord">
    <br><br>
    <p>
        <a href="https://rscord.voctal.dev">Website</a> •
        <a href="https://rscord.voctal.dev/guide">Guide</a> •
        <a href="https://docs.rs/rscord_snowflake">Docs</a> •
        <a href="https://discord.gg/aWQYDpxRmG">Discord</a>
    </p>
    <p>
        <a href="https://crates.io/crates/rscord_snowflake"><img src="https://img.shields.io/crates/v/rscord_snowflake?logo=rust&color=F74C00" alt="crates.io version" /></a>
        <a href="https://github.com/voctal/rscord/blob/main/Cargo.toml"><img src="https://img.shields.io/crates/msrv/rscord_snowflake?logo=rust&label=MSRV&color=F74C00" alt="Minimum supported Rust version" /></a>
        <a href="https://github.com/voctal/rscord/blob/main/LICENSE"><img src="https://img.shields.io/crates/l/rscord_snowflake" alt="License" /></a>
        <a href="https://discord.gg/aWQYDpxRmG"><img src="https://img.shields.io/discord/1336303640725553213?color=5865F2&logo=discord&logoColor=white" alt="Discord server" /></a>
        <a href="https://github.com/voctal/rscord/commits/main"><img alt="Last commit" src="https://img.shields.io/github/last-commit/voctal/rscord?logo=github&logoColor=ffffff" /></a>
    </p>
</div>

## About

Snowflake implementation and utilities.

The crate exports an `Id` struct which represents a Snowflake.
It takes a generic which is purely a compile-time safety, to prevent
using IDs of a certain type to a function asking for another.

```rust
use rscord_snowflake::{Id, GuildMarker, RoleMarker, UserMarker, ChannelMarker};

fn something(id: Id<RoleMarker>) { /* ... */ };

let guild_id: Id<GuildMarker> = Id::new(123456789012345678);

// doing `something(guild_id)` would cause a compile time error
// since the marker are not equals. However, in that case,
// we know that the everyone role id is the same as the guild id.
// so we can cast it (changes the T in Id<T> to another one).
// This is purely compile-time and casting has no effect at runtime.
let everyone_id: Id<RoleMarker> = guild_id.cast();
something(everyone_id);
```

However in practice the crate already exports shorthand for markers:

```rust
// UserId is `type UserId = Id<UserMarker>`
use rscord_snowflake::{Id, UserId, UserMarker};

// You can use this:
let user_id: UserId;
// Instead of that:
let user_id: Id<UserMarker>;
```

If you have an ID in `u64`, use `Id::new` to get the `Id`.
On an `Id`, use `.get` to get the inner `u64` value.

## Timestamps

The crate also exports utilities to:

- extract the timestamp of a snowflake (if you already
  have the `Id` instance, you can call `.timestamp()` instead)
- create a snowflake from a timestamp, e.g. for pagination query params

## Games

The formatting `<@$id>` let you "mention" a game.
The ID, however, seems to sometimes be a user ID, and sometimes not a user ID.
So, for now, there is no `GameId` type in this crate.
(`1410791091501928458` (Minecraft Java) has a user account, while `363430304746176512` (Scrap Mechanic) doesnt)
