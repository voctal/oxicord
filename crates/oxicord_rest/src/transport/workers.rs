use std::time::Duration;

use bytes::Bytes;
use futures_util::future::{Either, select};
use hyper::{Request, Response};
use worker::{Delay, Fetch, Headers, RequestInit, RequestRedirect};

use crate::RestError;

pub(super) struct Backend;

fn transport_error(error: impl std::fmt::Display) -> RestError {
    RestError::Transport(error.to_string())
}

fn worker_method(method: &hyper::Method) -> Result<worker::Method, RestError> {
    worker::Method::all()
        .into_iter()
        .find(|candidate| candidate.as_ref() == method.as_str())
        .ok_or_else(|| RestError::Transport(format!("unsupported Workers method: {method}")))
}

impl Backend {
    pub(super) fn new() -> Self {
        Self
    }

    pub(super) async fn send(
        &self,
        request: Request<Bytes>,
        duration: Duration,
    ) -> Result<Response<Bytes>, RestError> {
        let operation = async {
            let (parts, body) = request.into_parts();
            let headers = Headers::new();
            for (name, value) in &parts.headers {
                headers
                    .append(name.as_str(), value.to_str().map_err(transport_error)?)
                    .map_err(transport_error)?;
            }
            let mut init = RequestInit::new();
            init.with_method(worker_method(&parts.method)?)
                .with_headers(headers)
                .with_redirect(RequestRedirect::Manual);
            if !body.is_empty() {
                init.with_body(Some(js_sys::Uint8Array::from(body.as_ref()).into()));
            }
            let request = worker::Request::new_with_init(&parts.uri.to_string(), &init)
                .map_err(transport_error)?;
            let mut response = Fetch::Request(request)
                .send()
                .await
                .map_err(transport_error)?;
            let mut builder = Response::builder().status(response.status_code());
            for (name, value) in response.headers().entries() {
                builder = builder.header(name, value);
            }
            let body = response.bytes().await.map_err(transport_error)?;
            builder.body(Bytes::from(body)).map_err(RestError::Build)
        };
        futures_util::pin_mut!(operation);
        let delay = Delay::from(duration);
        futures_util::pin_mut!(delay);
        match select(operation, delay).await {
            Either::Left((result, _)) => result,
            Either::Right(_) => Err(RestError::Timeout),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_methods_workers_cannot_represent() {
        assert_eq!(
            worker_method(&hyper::Method::PATCH).unwrap(),
            worker::Method::Patch
        );
        let custom = hyper::Method::from_bytes(b"CUSTOM").unwrap();
        assert!(worker_method(&custom).is_err());
    }
}
