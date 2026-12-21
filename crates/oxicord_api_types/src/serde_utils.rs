//! Serde helpers used by the macros of `oxicord_macros`.

use serde::{Deserialize, Deserializer, Serializer, de::Error};
use std::{fmt::Display, str::FromStr};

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

/// Use `#[serde(with = "crate::serde_utils::stringified_option")]` for stringified fields.
pub(crate) mod stringified_option {
    use super::*;

    pub(crate) fn serialize<T, S>(value: &Option<T>, serializer: S) -> Result<S::Ok, S::Error>
    where
        T: Display,
        S: Serializer,
    {
        match value {
            Some(value) => serializer.serialize_some(&value.to_string()),
            None => serializer.serialize_none(),
        }
    }

    pub(crate) fn deserialize<'de, T, D>(deserializer: D) -> Result<Option<T>, D::Error>
    where
        T: FromStr,
        T::Err: Display,
        D: Deserializer<'de>,
    {
        Option::<String>::deserialize(deserializer)?
            .map(|value| value.parse().map_err(D::Error::custom))
            .transpose()
    }
}

/// For the keys whose value is always `null`, and whose presence means `true`,
/// like the role tags.
///
/// Use with `#[serde(default, with = "crate::serde_utils::present_null", skip_serializing_if = "crate::serde_utils::is_false")]`.
pub(crate) mod present_null {
    use serde::{Deserialize, Deserializer, Serializer};

    pub(crate) fn serialize<S: Serializer>(_: &bool, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_none()
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<bool, D::Error> {
        // The key is present (this function is only called then), whatever its value is.
        serde::de::IgnoredAny::deserialize(deserializer).map(|_| true)
    }
}

/// Used in serde using skip_serializing_if = "crate::serde_utils::is_false"
pub(crate) fn is_false(value: &bool) -> bool {
    !*value
}
