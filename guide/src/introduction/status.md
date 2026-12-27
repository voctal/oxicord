# Project status

> [!WARNING]
> Oxicord is not released yet. Expect frequent breaking changes. Always pin a commit.

We're targeting a full coverage of the latest API version (v10) and the latest voice API.

## What works

Most crate are complete enough to be usable, but some features are still missing.
See the READMEs of each crate, it should tell if something is still missing.

The "main" things not finished are:

- The REST ratelimiter is not fully implemented
- Cache (not everything is cached)
- Voice (not implemented)
- Collectors and pagination (not implemented)
- Framework (not implemented)
- Some API types are missing

> [!TIP]
> If an endpoint has no method yet, you can still call it with `Rest`. See [Missing endpoints](../reference/faq.md#an-endpoint-or-a-type-is-missing).
