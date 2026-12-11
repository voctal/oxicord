use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{BoxError, BoxFuture, ShardId};

mod in_memory;

pub use in_memory::InMemorySessionStore;

/// A shard session. It is what a shard needs to resume a disconnected session.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    /// The session id for this shard.
    pub id: String,
    /// The URL to use to when resuming.
    pub resume_url: String,
    /// The sequence number of the last event received.
    pub sequence: u64,
}

/// Persists the [`Session`] of shards, so they can resume after a restart
/// or when another process takes them over.
///
/// A session is saved when it starts, then after the heartbeats once its
/// sequence moved, and when the shard is closed. A session that was lost
/// to a crash can be a few events behind, which only replays them.
///
/// A session can't be resumed once Discord expired it, so implementations
/// backed by a database should give it a TTL of a few minutes.
pub trait SessionStore: fmt::Debug + Send + Sync + 'static {
    fn load<'a>(&'a self, shard: ShardId) -> BoxFuture<'a, Result<Option<Session>, BoxError>>;

    fn save<'a>(
        &'a self,
        shard: ShardId,
        session: &'a Session,
    ) -> BoxFuture<'a, Result<(), BoxError>>;

    fn delete<'a>(&'a self, shard: ShardId) -> BoxFuture<'a, Result<(), BoxError>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_for_external_stores() {
        let session = Session {
            id: "a".into(),
            resume_url: "b".into(),
            sequence: 1,
        };
        let json = serde_json::to_string(&session).unwrap();
        assert_eq!(serde_json::from_str::<Session>(&json).unwrap(), session);
    }
}
