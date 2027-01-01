use std::future::Future;

use bytes::Bytes;
use rscord_rest::{RequestBuilder, RestError};

mod sealed {
    pub trait Sealed<'a> {}
}
use sealed::Sealed;

/// How a request is sent, and what happens to its response.
///
/// You only see this trait in the return type of the endpoints, it can't be implemented.
// `Future` is an associated type so that awaiting a request doesn't need boxing.
pub trait Execute<'a>: Sealed<'a> + Send {
    /// What the request returns.
    type Output;
    /// The error of the request.
    type Error: From<RestError>;
    #[doc(hidden)]
    type Future: Future<Output = Result<Self::Output, Self::Error>> + Send;

    #[doc(hidden)]
    fn execute(self, request: RequestBuilder<'a>) -> Self::Future;

    #[doc(hidden)]
    fn execute_raw(
        self,
        request: RequestBuilder<'a>,
    ) -> impl Future<Output = Result<Bytes, Self::Error>> + Send;
}

/// A request that puts its response in the cache.
///
/// Adds [`PendingRequest::uncached`](super::PendingRequest::uncached).
pub trait ExecuteCached<'a>: Execute<'a> {}

impl<'a, F, Fut> Sealed<'a> for F where F: FnOnce(RequestBuilder<'a>) -> Fut {}

impl<'a, F, Fut, T, E> Execute<'a> for F
where
    F: FnOnce(RequestBuilder<'a>) -> Fut + Send,
    Fut: Future<Output = Result<T, E>> + Send,
    E: From<RestError>,
{
    type Output = T;
    type Error = E;
    type Future = Fut;

    fn execute(self, request: RequestBuilder<'a>) -> Fut {
        self(request)
    }

    async fn execute_raw(self, request: RequestBuilder<'a>) -> Result<Bytes, E> {
        Ok(request.send_raw().await?)
    }
}

// Not implemented by `Delete`, so a delete can't skip the cache.
impl<'a, F, Fut, T, E> ExecuteCached<'a> for F
where
    F: FnOnce(RequestBuilder<'a>) -> Fut + Send,
    Fut: Future<Output = Result<T, E>> + Send,
    E: From<RestError>,
{
}

/// A request that removes something from the cache, however it is sent.
pub(super) struct Delete<X, U> {
    pub(super) execute: X,
    /// Removes the item from the cache. Does nothing until awaited.
    pub(super) uncache: U,
}

impl<X, U> Sealed<'_> for Delete<X, U> {}

impl<'a, X, U, Fut, T, E> Execute<'a> for Delete<X, U>
where
    X: FnOnce(RequestBuilder<'a>, U) -> Fut + Send,
    U: Future<Output = Result<(), E>> + Send,
    Fut: Future<Output = Result<T, E>> + Send,
    E: From<RestError>,
{
    type Output = T;
    type Error = E;
    type Future = Fut;

    fn execute(self, request: RequestBuilder<'a>) -> Fut {
        (self.execute)(request, self.uncache)
    }

    async fn execute_raw(self, request: RequestBuilder<'a>) -> Result<Bytes, E> {
        let bytes = request.send_raw().await?;
        self.uncache.await?;
        Ok(bytes)
    }
}
