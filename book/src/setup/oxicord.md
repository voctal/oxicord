# Installation (Oxicord)

Oxicord is currently only available on GitHub.

## Add the crates

In an existing project, add the crates to your `Cargo.toml`:

```toml
[dependencies]
oxicord = { git = "https://github.com/voctal/oxicord" }
oxicord_api_types = { git = "https://github.com/voctal/oxicord", features = ["gateway"] }
oxicord_builders = { git = "https://github.com/voctal/oxicord" }
oxicord_gateway = { git = "https://github.com/voctal/oxicord" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

To know which crates you need, see [Which crates do I need?](../introduction/crates.md)

> [!IMPORTANT]
> It is highly recommended to add `rev = "<commit>"` to pin a fixed commit.
>
> ```toml
> oxicord = { git = "https://github.com/voctal/oxicord", rev = "<commit>" }
> ```

## Read the API documentation

You can build the documentation of every crate in your project, and open it in your browser:

```sh
cargo doc --open
```
