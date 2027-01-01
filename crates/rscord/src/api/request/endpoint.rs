//! What the endpoints use to create their [`PendingRequest`].

use std::{future::Future, marker::PhantomData};

use bytes::Bytes;
use rscord_rest::{RequestBuilder, RestError};
use serde::de::DeserializeOwned;

use super::{AcceptsFiles, Execute, PendingRequest, execute::Delete};

/// Sends the request and parses the response.
pub(crate) fn send<'a, T>(
    request: RequestBuilder<'a>,
) -> PendingRequest<'a, impl Execute<'a, Output = T, Error = RestError>>
where
    T: DeserializeOwned + Send + 'a,
{
    PendingRequest::new(request, |request: RequestBuilder<'a>| request.send::<T>())
}

/// Same as [`send`], for responses that aren't JSON.
pub(crate) fn send_raw<'a>(
    request: RequestBuilder<'a>,
) -> PendingRequest<'a, impl Execute<'a, Output = Bytes, Error = RestError>> {
    PendingRequest::new(request, |request: RequestBuilder<'a>| request.send_raw())
}

/// Sends the request, and uncache the resource if Discord accepted the request.
pub(crate) fn delete<'a, T, U, E>(
    request: RequestBuilder<'a>,
    uncache: U,
) -> PendingRequest<'a, impl Execute<'a, Output = T, Error = E>>
where
    T: DeserializeOwned + Send + 'a,
    U: Future<Output = Result<(), E>> + Send + 'a,
    E: From<RestError> + 'a,
{
    let execute = |request: RequestBuilder<'a>, uncache: U| async move {
        let response = request.send::<T>().await;
        // If only the parsing failed, the item was still deleted.
        if matches!(response, Ok(_) | Err(RestError::Deserialize(_))) {
            uncache.await?;
        }
        Ok(response?)
    };
    PendingRequest::from_execute(request, Delete { execute, uncache })
}

impl<'a, X> PendingRequest<'a, X> {
    /// Creates a request sent by a closure.
    // `X: Execute` would be shorter, but the closure's argument wouldn't be inferred.
    pub(crate) fn new<Fut, T, E>(request: RequestBuilder<'a>, execute: X) -> Self
    where
        X: FnOnce(RequestBuilder<'a>) -> Fut + Send,
        Fut: Future<Output = Result<T, E>> + Send,
    {
        Self::from_execute(request, execute)
    }

    fn from_execute(request: RequestBuilder<'a>, execute: X) -> Self {
        Self {
            request,
            execute,
            force_wait: false,
            markers: PhantomData,
        }
    }
}

impl<'a, X, Q, F> PendingRequest<'a, X, Q, F> {
    /// Allows [`query`](Self::query). `R` is inferred from the return type of the endpoint.
    pub(crate) fn accept_query<R>(self) -> PendingRequest<'a, X, R, F> {
        self.with_markers()
    }

    /// Allows [`files`](PendingRequest::files).
    pub(crate) fn accept_files(self) -> PendingRequest<'a, X, Q, AcceptsFiles> {
        self.with_markers()
    }

    /// Always sends `wait=true`, even if the user's query says otherwise.
    pub(crate) fn force_wait(mut self) -> Self {
        self.force_wait = true;
        self
    }

    fn with_markers<R, G>(self) -> PendingRequest<'a, X, R, G> {
        PendingRequest {
            request: self.request,
            execute: self.execute,
            force_wait: self.force_wait,
            markers: PhantomData,
        }
    }
}
