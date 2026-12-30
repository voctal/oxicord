use std::time::Duration;

use ::hyper::{Request, Response};
use bytes::Bytes;

use crate::RestError;

#[cfg(all(
    not(feature = "cloudflare-workers"),
    feature = "hyper",
    not(target_arch = "wasm32")
))]
#[path = "hyper.rs"]
mod hyper_backend;
#[cfg(feature = "cloudflare-workers")]
mod workers;

#[cfg(not(any(
    all(feature = "hyper", not(target_arch = "wasm32")),
    feature = "cloudflare-workers"
)))]
compile_error!("enable the hyper feature (wasm32 is not supported for now)");

/// Internal transport selected at compile time. Workers takes precedence when enabled.
pub(crate) struct Transport {
    backend: Backend,
}

#[cfg(all(
    not(feature = "cloudflare-workers"),
    feature = "hyper",
    not(target_arch = "wasm32")
))]
use hyper_backend::Backend;
#[cfg(feature = "cloudflare-workers")]
use workers::Backend;

impl Transport {
    pub(crate) fn new() -> Self {
        Self {
            backend: Backend::new(),
        }
    }

    pub(crate) async fn send(
        &self,
        request: Request<Bytes>,
        timeout: Duration,
    ) -> Result<Response<Bytes>, RestError> {
        self.backend.send(request, timeout).await
    }
}
