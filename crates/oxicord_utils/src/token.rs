use base64::{Engine as _, engine::general_purpose::STANDARD_NO_PAD};
use oxicord_snowflake::UserId;

/// Extracts the user ID from a bot token.
///
/// The first dot-separated part of a token is the application ID,
/// encoded in base64 without padding.
///
/// Returns `None` if the token is malformed. This does not check that the
/// token is valid: only Discord can tell.
///
/// # Examples
///
/// ```
/// use oxicord_utils::user_id_from_token;
///
/// let id = user_id_from_token("MTc1OTI4ODQ3Mjk5MTE3MDYz.abc.def");
/// assert_eq!(id.map(|id| id.get()), Some(175928847299117063));
/// ```
pub fn user_id_from_token(token: &str) -> Option<UserId> {
    let (encoded, _) = token.split_once('.')?;
    let decoded = STANDARD_NO_PAD.decode(encoded).ok()?;

    std::str::from_utf8(&decoded).ok()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_id() {
        let id = user_id_from_token("MTc1OTI4ODQ3Mjk5MTE3MDYz.abc.def");

        assert_eq!(id, Some(UserId::new(175928847299117063)));
    }

    #[test]
    fn extracts_id_needing_no_padding() {
        // 19 digits, which would end with `==` if padded
        let id = user_id_from_token("MTIzNDU2Nzg5MDEyMzQ1Njc4OQ.abc.def");

        assert_eq!(id, Some(UserId::new(1234567890123456789)));
    }

    #[test]
    fn rejects_malformed_tokens() {
        // empty, no dot, invalid base64, not a number, `Bot ` prefix
        for token in [
            "",
            "MTc1OTI4ODQ3Mjk5MTE3MDYz",
            "!!!.abc.def",
            "aGVsbG8.abc.def",
            "Bot MTc1OTI4ODQ3Mjk5MTE3MDYz.abc.def",
        ] {
            assert_eq!(user_id_from_token(token), None, "{token:?}");
        }
    }
}
