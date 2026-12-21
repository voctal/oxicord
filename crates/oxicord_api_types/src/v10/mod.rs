mod generated;

pub mod application;
pub mod channel;
pub mod components;
pub mod embeds;
pub mod emoji;
pub mod entitlement;
#[cfg(feature = "gateway")]
pub mod gateway;
pub mod guild;
pub mod interactions;
pub mod invite;
pub mod oauth2;
pub mod permissions;
pub mod poll;
pub mod role;
pub mod sticker;
pub mod team;
pub mod user;
pub mod webhook;

pub use generated::routes;

use crate::v10::routes::Route;

impl From<Route<'_>> for String {
    fn from(value: Route) -> Self {
        value.to_string()
    }
}
