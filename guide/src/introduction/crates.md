# Which crates do I need?

Oxicord is split into small crates. At least, you will probably need:

| Crate               | Why                                                     |
| ------------------- | ------------------------------------------------------- |
| `oxicord`           | The client, the API methods and the interaction helpers |
| `oxicord_api_types` | The Discord types                                       |
| `oxicord_builders`  | Builders for commands, embeds, components and modals    |
| `oxicord_gateway`   | The gateway                                             |
| `oxicord_cache`     | The cache                                               |
| `oxicord_snowflake` | The IDs types (`UserId`, `GuildId`, ...)                |

## Complete list

The complete list, with the feature flags, is in [Crates and feature flags](../reference/crates.md).
