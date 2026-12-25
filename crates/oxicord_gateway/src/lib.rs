#![doc = include_str!("../README.md")]

mod builder;
mod compression;
mod config;
mod connection;
mod constants;
mod error;
mod event;
mod future;
mod gateway;
mod queue;
mod session;
mod shard;

pub use builder::GatewayBuilder;
pub use compression::Compression;
pub use config::GatewayConfig;
pub use constants::*;
pub use error::GatewayError;
pub use event::{
    Dispatch, EventFilter, GatewayDispatch, GatewayDispatchData, GatewayEvent, RawGatewayEvent,
};
pub use future::{BoxError, BoxFuture};
pub use gateway::{Gateway, GatewayHandle, GatewayItem, RawGatewayItem};
pub use queue::{IdentifyQueue, IdentifyRequest, InMemoryIdentifyQueue};
pub use session::{InMemorySessionStore, Session, SessionStore};
pub use shard::{
    CloseMode, Shard, ShardHandle, ShardState, sender::ShardSender, shard_id::ShardId,
};
