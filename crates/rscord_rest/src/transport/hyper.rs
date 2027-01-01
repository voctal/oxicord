use std::time::Duration;

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::{Request, Response};
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::client::legacy::{Client, connect::HttpConnector};
use hyper_util::rt::TokioExecutor;
use tokio::time::timeout;

use crate::RestError;

pub(super) struct Backend {
    client: Client<HttpsConnector<HttpConnector>, Full<Bytes>>,
}

impl Backend {
    pub(super) fn new() -> Self {
        let connector = HttpsConnectorBuilder::new()
            .with_native_roots()
            .expect("failed to load native TLS root certificates")
            .https_or_http()
            .enable_http1()
            .build();
        Self {
            client: Client::builder(TokioExecutor::new()).build(connector),
        }
    }

    pub(super) async fn send(
        &self,
        request: Request<Bytes>,
        duration: Duration,
    ) -> Result<Response<Bytes>, RestError> {
        let response = timeout(duration, self.client.request(request.map(Full::new)))
            .await
            .map_err(|_| RestError::Timeout)??;
        let (parts, body) = response.into_parts();
        let body = timeout(duration, body.collect())
            .await
            .map_err(|_| RestError::Timeout)??
            .to_bytes();
        Ok(Response::from_parts(parts, body))
    }
}
