use std::sync::Arc;

use oxicord_rest::Rest;

mod channel;
mod gateway;
mod guild;
mod interactions;
mod user;

/// Lightweight API methods wrapper.
///
/// Cloning an `Api` is cheap.
#[derive(Clone)]
pub struct Api {
    pub(crate) rest: Arc<Rest>,
}

impl Api {
    pub fn new(rest: Arc<Rest>) -> Self {
        Self { rest }
    }
}
