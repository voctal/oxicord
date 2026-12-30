<div align="center">
    <img src="https://github.com/voctal/rscord/raw/HEAD/crates/rscord/docs/images/ferris.png" width="152" alt="Ferris">
    <h1>rscord_builders</h1>
    <p>
        <a href="https://discord.gg/aWQYDpxRmG"><img src="https://img.shields.io/discord/1336303640725553213?color=5865F2&logo=discord&logoColor=white" alt="Discord server" /></a>
        <a href="https://github.com/voctal/rscord/commits/main"><img alt="Last commit" src="https://img.shields.io/github/last-commit/voctal/rscord?logo=github&logoColor=ffffff" /></a>
    </p>
</div>

## About

Builders for components and embeds.

## Examples

```rust
use rscord_builders::ButtonBuilder;

let button = ButtonBuilder::new()
    .primary()
    .label("Hello")
    .custom_id("hello-world")
    .unicode_emoji("👍")
    .disabled(true)
    .build();

```
