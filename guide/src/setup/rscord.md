# Installation (Rscord)

Rscord is currently only available on GitHub.

## Add the crates

In an existing project, add the crates to your `Cargo.toml`:

```toml
[dependencies]
rscord = { git = "https://github.com/voctal/rscord" }
rscord_api_types = { git = "https://github.com/voctal/rscord", features = ["gateway"] }
rscord_builders = { git = "https://github.com/voctal/rscord" }
rscord_gateway = { git = "https://github.com/voctal/rscord" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

To know which crates you need, see [Which crates do I need?](../introduction/crates.md)

## Pin a commit

It is highly recommended to add `rev = "<commit>"` to pin a fixed commit.

```toml
rscord = { git = "https://github.com/voctal/rscord", rev = "<commit>" }
```

## Read the API documentation

You can build the documentation of every crate in your project, and open it in your browser:

```sh
cargo doc --open
```
