# Installation (Rscord)

Rscord is available on [crates.io](https://crates.io/crates/rscord).

## Add the crates

In an existing project, add the crates to your `Cargo.toml`:

```toml
[dependencies]
rscord = "0.1"
rscord_api_types = { version = "0.1", features = ["gateway"] }
rscord_builders = "0.1"
rscord_gateway = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

To know which crates you need, see [Which crates do I need?](../introduction/crates.md)

## Use an unreleased version

To use a change that isn't released yet, take the crates from GitHub, with `rev = "<commit>"` to pin a fixed commit. Do it for **every** Rscord crate: types from crates.io and from GitHub are not compatible.

```toml
rscord = { git = "https://github.com/voctal/rscord", rev = "<commit>" }
```

## Read the API documentation

The documentation of each crate is on [docs.rs](https://docs.rs/rscord). You can also build it for every crate in your project, and open it in your browser:

```sh
cargo doc --open
```
