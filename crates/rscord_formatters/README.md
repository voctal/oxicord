<div align="center">
    <img src="https://github.com/voctal/rscord/raw/HEAD/crates/rscord/docs/images/ferris.png" width="152" alt="Ferris">
    <h1>rscord_formatters</h1>
    <p>
        <a href="https://discord.gg/aWQYDpxRmG"><img src="https://img.shields.io/discord/1336303640725553213?color=5865F2&logo=discord&logoColor=white" alt="Discord server" /></a>
        <a href="https://github.com/voctal/rscord/commits/main"><img alt="Last commit" src="https://img.shields.io/github/last-commit/voctal/rscord?logo=github&logoColor=ffffff" /></a>
    </p>
</div>

## About

Formatters, helpers and escapers for Discord message formatting.

## Examples

```rust
use rscord_formatters::*;

let msg = format!(
    "{} welcome to {}! {}",
    user_mention(123456789012345678),
    channel_mention(123456789012345678),
    bold("enjoy your stay"),
);

assert_eq!(msg, "<@123456789012345678> welcome to <#123456789012345678>! **enjoy your stay**");
```
