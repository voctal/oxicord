# Migration guides

This page will explain how to update your code when a new version of Rscord has breaking changes.

> [!NOTE]
> Rscord is not release yet, so there are no migration guides. Until then, any commit can have breaking changes, so [pin a commit](../setup/rscord.md#pin-a-commit), and read the [history](https://github.com/voctal/rscord/commits/main) before you update. (Also, you can ask on our Discord for help!)

## Update Rscord

1. Change the `rev` of **every** Rscord crate in your `Cargo.toml`.
2. Run `cargo check`, and fix the errors.

<!-- Template for later:

## From 0.1 to 0.2

### Title of the change

[Explain the change]

```diff
- old code
+ new code
```

-->
