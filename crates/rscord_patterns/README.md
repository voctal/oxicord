<div align="center">
    <img src="https://github.com/voctal/rscord/raw/HEAD/crates/rscord/docs/images/rscord.svg" width="320" alt="Rscord">
    <br><br>
    <p>
        <a href="https://rscord.voctal.dev">Website</a> •
        <a href="https://rscord.voctal.dev/guide">Guide</a> •
        <a href="https://docs.rs/rscord_patterns">Docs</a> •
        <a href="https://discord.gg/aWQYDpxRmG">Discord</a>
    </p>
    <p>
        <a href="https://crates.io/crates/rscord_patterns"><img src="https://img.shields.io/crates/v/rscord_patterns?logo=rust&color=F74C00" alt="crates.io version" /></a>
        <a href="https://github.com/voctal/rscord/blob/main/Cargo.toml"><img src="https://img.shields.io/crates/msrv/rscord_patterns?logo=rust&label=MSRV&color=F74C00" alt="Minimum supported Rust version" /></a>
        <a href="https://github.com/voctal/rscord/blob/main/LICENSE"><img src="https://img.shields.io/crates/l/rscord_patterns" alt="License" /></a>
        <a href="https://discord.gg/aWQYDpxRmG"><img src="https://img.shields.io/discord/1336303640725553213?color=5865F2&logo=discord&logoColor=white" alt="Discord server" /></a>
        <a href="https://github.com/voctal/rscord/commits/main"><img alt="Last commit" src="https://img.shields.io/github/last-commit/voctal/rscord?logo=github&logoColor=ffffff" /></a>
    </p>
</div>

## About

Regexes for Discord.

## Examples

Match a user mention and extract the ID:

```rust
use rscord_patterns::USER_PATTERN;

let id = "123456789012345678";
let input = format!("<@{id}>");
let caps = USER_PATTERN.captures(&input).unwrap();

assert_eq!(&caps["id"], id);
```
