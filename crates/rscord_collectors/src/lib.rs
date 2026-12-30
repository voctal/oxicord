#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod await_one;
mod builder;
mod collector;
mod end_reason;
mod entry;
mod event;
mod kind;
mod registry;
mod scope;

pub use await_one::{Armed, AwaitOne};
pub use builder::{CollectorBuilder, DEFAULT_BUFFER, DEFAULT_TIMEOUT};
pub use collector::{Collected, Collector, CollectorHandle};
pub use end_reason::EndReason;
pub use event::Event;
pub use kind::{Collect, Components, HasCustomId, HasMessage, Interactions, Modals};
#[cfg(feature = "gateway")]
pub use kind::{Messages, Reaction, Reactions};
pub use registry::{Collectors, Outcome};
