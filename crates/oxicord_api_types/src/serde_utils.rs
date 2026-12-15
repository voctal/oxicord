//! Serde helpers used by the macros of `oxicord_macros`.

use serde::{Deserialize, Deserializer};

/// Deserializes a key that is present, so `null` is `Some(None)` and not `None`.
///
/// A missing key is `None`, because of `#[serde(default)]`.
pub(crate) fn double_option<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    Option::deserialize(deserializer).map(Some)
}
