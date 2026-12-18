mod generated;

pub mod application;
pub mod channel;
pub mod components;
pub mod embeds;
pub mod emoji;
#[cfg(feature = "gateway")]
pub mod gateway;
pub mod guild;
pub mod interactions;
pub mod user;

pub use generated::routes;

use crate::v10::routes::Route;

impl From<Route<'_>> for String {
    fn from(value: Route) -> Self {
        value.to_string()
    }
}
