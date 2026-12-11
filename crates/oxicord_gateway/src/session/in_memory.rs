use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use super::{Session, SessionStore};
use crate::{BoxError, BoxFuture, ShardId};

/// A [`SessionStore`] that keeps sessions in the memory of the current process.
#[derive(Debug, Clone, Default)]
pub struct InMemorySessionStore {
    sessions: Arc<RwLock<HashMap<ShardId, Session>>>,
}

impl InMemorySessionStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl SessionStore for InMemorySessionStore {
    fn load<'a>(&'a self, shard: ShardId) -> BoxFuture<'a, Result<Option<Session>, BoxError>> {
        Box::pin(async move {
            let sessions = self.sessions.read().unwrap_or_else(|e| e.into_inner());
            Ok(sessions.get(&shard).cloned())
        })
    }

    fn save<'a>(
        &'a self,
        shard: ShardId,
        session: &'a Session,
    ) -> BoxFuture<'a, Result<(), BoxError>> {
        Box::pin(async move {
            let mut sessions = self.sessions.write().unwrap_or_else(|e| e.into_inner());
            sessions.insert(shard, session.clone());
            Ok(())
        })
    }

    fn delete<'a>(&'a self, shard: ShardId) -> BoxFuture<'a, Result<(), BoxError>> {
        Box::pin(async move {
            let mut sessions = self.sessions.write().unwrap_or_else(|e| e.into_inner());
            sessions.remove(&shard);
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn save_load_delete() {
        let store = InMemorySessionStore::new();
        let shard = ShardId::new(0, 2);
        let session = Session {
            id: "id".into(),
            resume_url: "wss://resume".into(),
            sequence: 4,
        };

        assert_eq!(store.load(shard).await.unwrap(), None);
        store.save(shard, &session).await.unwrap();
        assert_eq!(store.load(shard).await.unwrap(), Some(session));
        assert_eq!(store.load(ShardId::new(1, 2)).await.unwrap(), None);
        store.delete(shard).await.unwrap();
        assert_eq!(store.load(shard).await.unwrap(), None);
    }
}
