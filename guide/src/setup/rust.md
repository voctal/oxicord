# Installation (Rust)

If you already have Rust, check that it is up to date and go to the [next page](./oxicord.md). Oxicord needs **Rust 1.100 or newer**.

## Install Rust

Install [rustup](https://rustup.rs). It installs Rust and Cargo, the Rust package manager.

Then open a new terminal, and check that both commands print a version:

```sh
rustc --version
cargo --version
```

To update an existing installation:

```sh
rustup update stable
```

## Set up your editor

We recommend [rust-analyzer](https://rust-analyzer.github.io) (official). It is available for VS Code and most editors.

## Learn Rust

- [The Rust Book](https://doc.rust-lang.org/stable/book)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example)
- [The Tokio tutorial](https://tokio.rs/tokio/tutorial), for async Rust
