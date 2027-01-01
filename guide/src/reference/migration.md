# Migration guides

This page will explain how to update your code when a new version of Rscord has breaking changes.

> [!NOTE]
> Rscord is not stable for now, so there are no migration guides yet. If you use an [unreleased version](../setup/rscord.md#use-an-unreleased-version), read the [history](https://github.com/voctal/rscord/commits/main) before you update. (Also, you can ask on our Discord for help!)

## Update Rscord

1. Change the version of **every** Rscord crate in your `Cargo.toml`.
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
