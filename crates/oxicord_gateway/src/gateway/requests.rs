use std::{
    collections::{HashMap, HashSet},
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicBool, Ordering},
    },
};

use oxicord_api_types::v10::gateway::GatewayDispatchEvent;
use oxicord_snowflake::GuildId;
use serde::Deserialize;
use tokio::sync::{Mutex as AsyncMutex, OwnedMutexGuard, oneshot};

use crate::{Dispatch, GatewayError};

// Only requests whose responses cannot be distinguished share a gate.
// Ordinary gateway commands never acquire these gates.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) enum RequestKey {
    Members(GuildId, String),
    Sounds(GuildId),
}

pub(super) enum RequestKind {
    Members {
        guild: GuildId,
        nonce: String,
        chunks: HashSet<u32>,
        count: Option<u32>,
    },
    Sounds {
        remaining: HashSet<GuildId>,
    },
}

struct Request {
    kind: RequestKind,
    results: Vec<Dispatch>,
    reply: oneshot::Sender<Result<Vec<Dispatch>, GatewayError>>,
}

#[derive(Default)]
struct Pending {
    next_id: u64,
    requests: HashMap<u64, Request>,
}

#[derive(Default)]
pub(super) struct Requests {
    pending: Mutex<Pending>,
    gates: Mutex<HashMap<RequestKey, Weak<AsyncMutex<()>>>>,
}

// Dropping the request future also removes its pending response.
pub(super) struct Registration {
    requests: Arc<Requests>,
    id: u64,
}

impl Drop for Registration {
    fn drop(&mut self) {
        self.requests
            .pending
            .lock()
            .unwrap()
            .requests
            .remove(&self.id);
    }
}

impl Requests {
    /// Acquire gates in the caller's consistent order to avoid deadlocks.
    /// Weak references let unused gates be removed on the next acquisition.
    pub(super) async fn lock_keys(&self, keys: Vec<RequestKey>) -> Vec<OwnedMutexGuard<()>> {
        let gates: Vec<_> = {
            let mut gates = self.gates.lock().unwrap();
            gates.retain(|_, gate| gate.strong_count() > 0);

            keys.into_iter()
                .map(|key| {
                    if let Some(gate) = gates.get(&key).and_then(Weak::upgrade) {
                        gate
                    } else {
                        let gate = Arc::new(AsyncMutex::new(()));
                        gates.insert(key, Arc::downgrade(&gate));
                        gate
                    }
                })
                .collect()
        };

        let mut guards = Vec::with_capacity(gates.len());

        for gate in gates {
            guards.push(gate.lock_owned().await);
        }

        guards
    }

    #[allow(clippy::type_complexity)]
    pub(super) fn register(
        self: &Arc<Self>,
        started: &AtomicBool,
        kind: RequestKind,
    ) -> Result<
        (
            Registration,
            oneshot::Receiver<Result<Vec<Dispatch>, GatewayError>>,
        ),
        GatewayError,
    > {
        let mut pending = self.pending.lock().unwrap();

        if !started.load(Ordering::Acquire) {
            return Err(GatewayError::NotStarted);
        }

        let id = pending.next_id;
        pending.next_id = id.checked_add(1).expect("gateway request id exhausted");

        let (reply, rx) = oneshot::channel();

        pending.requests.insert(
            id,
            Request {
                kind,
                results: Vec::new(),
                reply,
            },
        );

        Ok((
            Registration {
                requests: Arc::clone(self),
                id,
            },
            rx,
        ))
    }

    /// Move matching dispatches into the request response. Unmatched events
    /// are returned to the shard runner for delivery to the event stream.
    pub(super) fn dispatch(&self, dispatch: Dispatch) -> Option<Dispatch> {
        let response = match dispatch.kind() {
            GatewayDispatchEvent::GuildMembersChunk => {
                let Ok(chunk) = dispatch.decode::<MemberChunk>() else {
                    return Some(dispatch);
                };
                Response::Members(chunk)
            }
            GatewayDispatchEvent::SoundboardSounds => {
                let Ok(sound) = dispatch.decode::<SoundChunk>() else {
                    return Some(dispatch);
                };
                Response::Sounds(sound)
            }
            _ => return Some(dispatch),
        };

        let mut pending = self.pending.lock().unwrap();
        let mut matched = None;

        for (&id, request) in &mut pending.requests {
            match (&mut request.kind, &response) {
                (
                    RequestKind::Members {
                        guild,
                        nonce,
                        chunks,
                        count,
                    },
                    Response::Members(chunk),
                ) if *guild == chunk.guild_id && chunk.nonce.as_ref() == Some(nonce) => {
                    if chunk.chunk_count == 0
                        || chunk.chunk_index >= chunk.chunk_count
                        || count.is_some_and(|count| count != chunk.chunk_count)
                    {
                        matched = Some((
                            id,
                            Err(GatewayError::Protocol(
                                "invalid guild members chunk indices or count",
                            )),
                        ));
                    } else {
                        *count = Some(chunk.chunk_count);

                        // Duplicate chunks belong to this request too.
                        let is_new = chunks.insert(chunk.chunk_index);
                        matched =
                            Some((id, Ok((is_new, chunks.len() == chunk.chunk_count as usize))));
                    }
                    break;
                }
                (RequestKind::Sounds { remaining }, Response::Sounds(sound))
                    if remaining.contains(&sound.guild_id) =>
                {
                    remaining.remove(&sound.guild_id);

                    matched = Some((id, Ok((true, remaining.is_empty()))));
                    break;
                }
                _ => {}
            }
        }

        let Some((id, outcome)) = matched else {
            return Some(dispatch);
        };

        match outcome {
            Err(error) => {
                let request = pending.requests.remove(&id).unwrap();
                let _ = request.reply.send(Err(error));
            }
            Ok((is_new, complete)) => {
                let request = pending.requests.get_mut(&id).unwrap();

                if is_new {
                    request.results.push(dispatch);
                }

                if complete {
                    let request = pending.requests.remove(&id).unwrap();
                    let _ = request.reply.send(Ok(request.results));
                }
            }
        }

        None
    }

    pub(super) fn clear(&self) {
        // Dropping the reply senders wakes callers waiting for responses.
        self.pending.lock().unwrap().requests.clear();
    }
}

enum Response {
    Members(MemberChunk),
    Sounds(SoundChunk),
}

// Decode only the fields needed to correlate responses.
#[derive(Deserialize)]
struct MemberChunk {
    guild_id: GuildId,
    nonce: Option<String>,
    chunk_index: u32,
    chunk_count: u32,
}

#[derive(Deserialize)]
struct SoundChunk {
    guild_id: GuildId,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::value::to_raw_value;

    fn dispatch(name: &str, data: serde_json::Value) -> Dispatch {
        Dispatch::new(name, 1, to_raw_value(&data).unwrap())
    }

    fn members(guild: GuildId, nonce: &str) -> RequestKind {
        RequestKind::Members {
            guild,
            nonce: nonce.into(),
            chunks: HashSet::new(),
            count: None,
        }
    }

    #[test]
    fn routes_concurrent_member_requests_without_cloning_dispatches() {
        let requests = Arc::new(Requests::default());
        let started = AtomicBool::new(true);
        let guild = GuildId::new(42);

        let (_a, mut reply_a) = requests.register(&started, members(guild, "a")).unwrap();
        let (_b, mut reply_b) = requests.register(&started, members(guild, "b")).unwrap();

        let chunk = |nonce, index| {
            dispatch(
                "GUILD_MEMBERS_CHUNK",
                serde_json::json!({
                    "guild_id": "42", "nonce": nonce, "chunk_index": index, "chunk_count": 2
                }),
            )
        };

        assert!(requests.dispatch(chunk("a", 1)).is_none());
        assert!(requests.dispatch(chunk("a", 1)).is_none());
        assert!(requests.dispatch(chunk("b", 0)).is_none());
        assert!(reply_a.try_recv().is_err());

        assert!(requests.dispatch(chunk("a", 0)).is_none());
        assert_eq!(reply_a.try_recv().unwrap().unwrap().len(), 2);
        assert!(reply_b.try_recv().is_err());

        assert!(requests.dispatch(chunk("b", 1)).is_none());
        assert_eq!(reply_b.try_recv().unwrap().unwrap().len(), 2);

        // An event without a waiting request remains available to the stream.
        assert!(requests.dispatch(chunk("other", 0)).is_some());
    }

    #[test]
    fn cancellation_and_shutdown_remove_requests() {
        let requests = Arc::new(Requests::default());
        let started = AtomicBool::new(true);
        let guild = GuildId::new(42);

        let (registration, _reply) = requests.register(&started, members(guild, "a")).unwrap();
        drop(registration);

        assert!(requests.pending.lock().unwrap().requests.is_empty());

        let (_registration, mut reply) = requests.register(&started, members(guild, "b")).unwrap();
        requests.clear();

        assert!(reply.try_recv().is_err());
    }

    #[tokio::test]
    async fn only_matching_request_keys_wait_for_each_other() {
        let requests = Requests::default();
        let guild = GuildId::new(42);

        let first = requests.lock_keys(vec![RequestKey::Sounds(guild)]).await;

        // A different guild can proceed while the first request is pending.
        let other = requests
            .lock_keys(vec![RequestKey::Sounds(GuildId::new(43))])
            .await;

        let same = requests.lock_keys(vec![RequestKey::Sounds(guild)]);
        tokio::pin!(same);

        assert!(
            tokio::time::timeout(std::time::Duration::from_millis(10), &mut same)
                .await
                .is_err()
        );

        drop(first);
        let _same = same.await;
        drop(other);
    }

    #[test]
    fn reports_invalid_chunk_counts() {
        let requests = Arc::new(Requests::default());
        let started = AtomicBool::new(true);
        let (_registration, mut reply) = requests
            .register(&started, members(GuildId::new(42), "a"))
            .unwrap();

        requests.dispatch(dispatch(
            "GUILD_MEMBERS_CHUNK",
            serde_json::json!({
                "guild_id": "42", "nonce": "a", "chunk_index": 0, "chunk_count": 0
            }),
        ));

        assert!(matches!(
            reply.try_recv().unwrap(),
            Err(GatewayError::Protocol(_))
        ));
    }
}
