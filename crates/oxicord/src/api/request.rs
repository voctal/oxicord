use std::{
    borrow::Borrow,
    future::{Future, IntoFuture},
    marker::PhantomData,
    pin::Pin,
};

use oxicord_rest::{RequestBuilder, RestError};
use serde::{Serialize, de::DeserializeOwned};

type RequestFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Processes a successful response before the request completes.
pub trait ResponseHandler<T: Send, E: Send>: Send {
    fn handle(self, response: T) -> impl Future<Output = Result<T, E>> + Send;
}

/// Leaves the response unchanged.
pub struct Noop;

impl<T: Send, E: Send> ResponseHandler<T, E> for Noop {
    fn handle(self, response: T) -> impl Future<Output = Result<T, E>> + Send {
        std::future::ready(Ok(response))
    }
}

/// A statically dispatched response handler backed by a closure.
pub struct Handle<F>(F);

impl<T, E, F, Fut> ResponseHandler<T, E> for Handle<F>
where
    T: Send,
    E: Send,
    F: FnOnce(T) -> Fut + Send,
    Fut: Future<Output = Result<T, E>> + Send,
{
    fn handle(self, response: T) -> impl Future<Output = Result<T, E>> + Send {
        (self.0)(response)
    }
}

/// A REST request with an optional typed query. Awaiting it sends the request.
pub struct PendingRequest<'a, Q, T, E = RestError, H = Noop> {
    request: RequestBuilder<'a>,
    handler: H,
    force_wait: bool,
    require_query: bool,
    has_query: bool,
    query_type: PhantomData<fn() -> Q>,
    response_type: PhantomData<fn() -> (T, E)>,
}

impl<'a, Q, T, E> PendingRequest<'a, Q, T, E, Noop> {
    pub(crate) fn new(request: RequestBuilder<'a>) -> Self {
        Self {
            request,
            handler: Noop,
            force_wait: false,
            require_query: false,
            has_query: false,
            query_type: PhantomData,
            response_type: PhantomData,
        }
    }
}

impl<'a, Q, T, E, H> PendingRequest<'a, Q, T, E, H> {
    /// Serializes a query into the REST request.
    pub fn with_query(mut self, query: impl Borrow<Q>) -> Self
    where
        Q: Serialize,
    {
        self.request = self.request.set_query_params(query.borrow());
        self.has_query = true;
        self
    }

    pub(crate) fn force_wait(mut self) -> Self {
        self.force_wait = true;
        self
    }

    pub(crate) fn require_query(mut self) -> Self {
        self.require_query = true;
        self
    }
}

impl<'a, Q, T, E> PendingRequest<'a, Q, T, E, Noop> {
    pub(crate) fn after_response<F, Fut>(self, handler: F) -> PendingRequest<'a, Q, T, E, Handle<F>>
    where
        F: FnOnce(T) -> Fut + Send + 'a,
        Fut: Future<Output = Result<T, E>> + Send + 'a,
    {
        PendingRequest {
            request: self.request,
            handler: Handle(handler),
            force_wait: self.force_wait,
            require_query: self.require_query,
            has_query: self.has_query,
            query_type: PhantomData,
            response_type: PhantomData,
        }
    }
}

impl<'a, Q, T, E, H> IntoFuture for PendingRequest<'a, Q, T, E, H>
where
    T: DeserializeOwned + Send + 'a,
    E: From<RestError> + Send + 'a,
    H: ResponseHandler<T, E> + 'a,
{
    type Output = Result<T, E>;
    type IntoFuture = RequestFuture<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            if self.require_query && !self.has_query {
                return Err(RestError::Query("query parameters are required".into()).into());
            }
            let request = if self.force_wait {
                self.request.set_query("wait", true)
            } else {
                self.request
            };
            let response = request.send().await.map_err(E::from)?;
            self.handler.handle(response).await
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxicord_api_types::v10::guild::RestListGuildMembersQuery;

    #[test]
    fn accepts_borrowed_and_owned_queries() {
        let rest = oxicord_rest::Rest::without_token();
        let query = RestListGuildMembersQuery::new().limit(100);
        let borrowed: PendingRequest<'_, RestListGuildMembersQuery, ()> =
            PendingRequest::new(rest.request().get("/test")).with_query(&query);
        assert!(borrowed.has_query);
        let owned: PendingRequest<'_, RestListGuildMembersQuery, ()> =
            PendingRequest::new(rest.request().get("/test")).with_query(query);
        assert!(owned.has_query);
    }
}
