//! Heuristic bucket-route inference, used by [`crate::Request::raw`] because a request can be
//! made with any path.
//!
//! Everything that changes between two requests to the same endpoint (IDs, tokens, emojis, codes)
//! is replaced by a placeholder, so they share a bucket. Only the major parameter is kept.

use crate::ratelimit::BURST_MAJOR_ID_KEY;

/// Returns `(bucket_route, major_parameter)` for a path, e.g.
/// `/channels/123/messages/456` -> `("channels/123/messages/:id", "123")`.
///
/// The major parameters are the ones of the top-level resources listed by Discord: channels,
/// guilds and webhooks (with their token).
///
/// See <https://docs.discord.com/developers/topics/rate-limits>
pub(crate) fn infer_route(path: &str) -> (String, String) {
    let path = path.split(['?', '#']).next().unwrap_or_default();
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();

    // Whether the major parameter is the second segment, and the third one is a token.
    let (major_param, keeps_id, has_token) = match segments.as_slice() {
        // Only the first response uses this endpoint, once per interaction, so there is nothing to
        // queue. Editing it and the followups use `webhooks/{application_id}/{token}` below.
        ["interactions", _, _, "callback"] => (BURST_MAJOR_ID_KEY.to_string(), false, true),
        ["webhooks", id, token, ..] if is_snowflake(id) => (format!("{id}:{token}"), false, true),
        ["channels" | "guilds" | "webhooks", id, ..] if is_snowflake(id) => {
            (id.to_string(), true, false)
        }
        _ => ("global".to_string(), false, false),
    };

    let route = segments
        .iter()
        .enumerate()
        .map(|(i, segment)| {
            let previous = i.checked_sub(1).map(|i| segments[i]);
            match previous {
                _ if i == 1 && keeps_id => segment,
                _ if i == 2 && has_token => ":token",
                Some("reactions") => ":emoji",
                Some("invites" | "templates") => ":code",
                Some("activity-instances") => ":id",
                _ if is_snowflake(segment) => ":id",
                _ => segment,
            }
        })
        .collect::<Vec<_>>()
        .join("/");

    (route, major_param)
}

fn is_snowflake(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captures_channel_as_major_param() {
        let (route, major) = infer_route("/channels/123/messages/456");
        assert_eq!(route, "channels/123/messages/:id");
        assert_eq!(major, "123");
    }

    #[test]
    fn different_channels_get_different_routes() {
        let (a, _) = infer_route("/channels/111/messages/999");
        let (b, _) = infer_route("/channels/222/messages/999");
        assert_ne!(
            a, b,
            "different channels must not collapse into the same bucket route"
        );
    }

    #[test]
    fn no_major_resource_falls_back_to_global() {
        let (route, major) = infer_route("/users/@me");
        assert_eq!(route, "users/@me");
        assert_eq!(major, "global");
    }

    #[test]
    fn normalizes_webhook_tokens_and_preserves_major_parameter() {
        let (route, major) = infer_route("/webhooks/123/some-webhook-token/messages/@original");
        assert_eq!(route, "webhooks/:id/:token/messages/@original");
        assert_eq!(major, "123:some-webhook-token");
        let (other_route, other_major) = infer_route("/webhooks/123/456");
        assert_eq!(other_route, "webhooks/:id/:token");
        assert_eq!(other_major, "123:456");
        let (_, other_token) = infer_route("/webhooks/123/other-token");
        assert_ne!(major, other_token);
    }

    #[test]
    fn webhook_without_token_keeps_id_as_major() {
        let (route, major) = infer_route("/webhooks/123");
        assert_eq!(route, "webhooks/123");
        assert_eq!(major, "123");
    }

    #[test]
    fn interactions_share_a_route() {
        let expected = (
            "interactions/:id/:token/callback".to_string(),
            BURST_MAJOR_ID_KEY.to_string(),
        );
        assert_eq!(
            infer_route("/interactions/1/aW50ZXJhY3Rpb24/callback"),
            expected
        );
        assert_eq!(
            infer_route("/interactions/2/123/callback?with_response=true"),
            expected
        );
    }

    #[test]
    fn replaces_everything_that_is_not_an_id() {
        for (path, route) in [
            (
                "/channels/1/messages/2/reactions/%F0%9F%94%A5/@me",
                "channels/1/messages/:id/reactions/:emoji/@me",
            ),
            (
                "/channels/1/messages/2/reactions/name%3A3/4",
                "channels/1/messages/:id/reactions/:emoji/:id",
            ),
            (
                "/channels/1/messages/2/reactions",
                "channels/1/messages/:id/reactions",
            ),
            ("/invites/aBc", "invites/:code"),
            (
                "/invites/aBc/target-users/1",
                "invites/:code/target-users/:id",
            ),
            ("/channels/1/invites", "channels/1/invites"),
            ("/guilds/templates/aBc", "guilds/templates/:code"),
            ("/guilds/1/templates/aBc", "guilds/1/templates/:code"),
            (
                "/applications/1/activity-instances/i-2-gc-3",
                "applications/:id/activity-instances/:id",
            ),
        ] {
            assert_eq!(infer_route(path).0, route);
        }
    }

    #[test]
    fn ignores_the_query() {
        assert_eq!(
            infer_route("/channels/1/messages?limit=5"),
            infer_route("/channels/1/messages")
        );
    }

    #[test]
    fn only_top_level_resources_are_major() {
        assert_eq!(
            infer_route("/applications/1/guilds/2/commands/3"),
            (
                "applications/:id/guilds/:id/commands/:id".to_string(),
                "global".to_string()
            )
        );
    }
}
