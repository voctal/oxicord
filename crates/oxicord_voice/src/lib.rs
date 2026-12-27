#![doc = include_str!("../README.md")]

mod connection;
mod constants;
mod error;
mod networking;

pub use constants::*;
pub use error::VoiceError;
pub use networking::{
    VoiceConnection, VoiceConnectionEvent, VoiceConnectionOptions, VoiceConnectionState,
};
