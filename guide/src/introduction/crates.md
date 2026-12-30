# Which crates do I need?

Rscord is split into small crates. At least, you will probably need:

| Crate               | Why                                                     |
| ------------------- | ------------------------------------------------------- |
| `rscord`            | The client, the API methods and the interaction helpers |
| `rscord_api_types`  | The Discord types                                       |
| `rscord_builders`   | Builders for commands, embeds, components and modals    |
| `rscord_gateway`    | The gateway                                             |
| `rscord_cache`      | The cache                                               |
| `rscord_snowflake`  | The IDs types (`UserId`, `GuildId`, ...)                |

## Complete list

The complete list, with the feature flags, is in [Crates and feature flags](../reference/crates.md).
