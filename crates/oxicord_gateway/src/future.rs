use std::{future::Future, pin::Pin};

/// A boxed, sendable future, so traits using it can be used as trait objects.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// The error type returned by [`IdentifyQueue`](crate::IdentifyQueue) and
/// [`SessionStore`](crate::SessionStore) implementations.
pub type BoxError = Box<dyn std::error::Error + Send + Sync>;
