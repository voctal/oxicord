mod endpoint;
mod execute;
#[cfg(test)]
mod tests;

use std::{
    borrow::Borrow,
    fmt,
    future::{Future, IntoFuture},
    marker::PhantomData,
};

use bytes::Bytes;
use rscord_rest::{MultipartForm, RatelimitPolicy, RequestBuilder, RestError};
use serde::{Serialize, de::DeserializeOwned};

pub(crate) use endpoint::{delete, send, send_raw};
pub use execute::{Execute, ExecuteCached};

/// The endpoint has no optional query.
pub struct NoQuery;

/// The endpoint doesn't accept files.
pub struct NoFiles;

/// The endpoint accepts files, see [`PendingRequest::files`].
pub struct AcceptsFiles;

/// A request that is sent when you await it.
///
/// ```no_run
/// # use rscord::api::Api;
/// # use rscord_api_types::v10::channel::RestCreateMessageBody;
/// # use rscord_rest::RatelimitPolicy;
/// # use rscord_snowflake::ChannelId;
/// # async fn example(api: Api, channel_id: ChannelId) -> Result<(), Box<dyn std::error::Error>> {
/// api.create_message(channel_id, RestCreateMessageBody::new().content("Hello!"))
///     .ratelimit(RatelimitPolicy::Fail)
///     .discard()
///     .await?;
/// # Ok(())
/// # }
/// ```
///
/// Use [`IntoFuture::into_future`] if you need a real future, for example to spawn it.
///
/// `Q` is the type of the query, and `F` tells if the endpoint accepts files.
#[must_use = "requests do nothing unless you `.await` them"]
pub struct PendingRequest<'a, X, Q = NoQuery, F = NoFiles> {
    request: RequestBuilder<'a>,
    execute: X,
    force_wait: bool,
    markers: PhantomData<fn() -> (Q, F)>,
}

// Settings
impl<'a, X, Q, F> PendingRequest<'a, X, Q, F> {
    /// Sets the query parameters. Calling it again replaces them.
    pub fn query(mut self, query: impl Borrow<Q>) -> Self
    where
        Q: Serialize,
    {
        self.request = self.request.set_query_params(query.borrow());
        self
    }

    /// Sets the reason shown in the audit log.
    ///
    /// Ignored by the endpoints that don't create an audit log entry.
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.request = self.request.reason(reason);
        self
    }

    /// Sets what to do when this request is rate limited. Defaults to the client's setting.
    pub fn ratelimit(mut self, policy: RatelimitPolicy) -> Self {
        self.request = self.request.ratelimit(policy);
        self
    }

    /// Sets how many times this request can be retried. Defaults to the client's setting.
    pub fn retries(mut self, retries: u32) -> Self {
        self.request = self.request.retries(retries);
        self
    }

    /// Every way to send the request goes through here.
    fn prepare(self) -> (RequestBuilder<'a>, X) {
        let request = if self.force_wait {
            self.request.set_query("wait", true)
        } else {
            self.request
        };
        (request, self.execute)
    }
}

impl<X, Q> PendingRequest<'_, X, Q, AcceptsFiles> {
    /// Sets the files to send.
    ///
    /// ```no_run
    /// # use rscord::api::Api;
    /// # use rscord_api_types::v10::channel::RestCreateMessageBody;
    /// # use rscord_rest::MultipartForm;
    /// # use rscord_snowflake::ChannelId;
    /// # async fn example(api: Api, channel_id: ChannelId) -> Result<(), Box<dyn std::error::Error>> {
    /// let files = MultipartForm::new().attachment(0, "hello.txt", "Hello!", None);
    /// api.create_message(channel_id, RestCreateMessageBody::new())
    ///     .files(files)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn files(mut self, files: MultipartForm) -> Self {
        self.request = self.request.multipart(files);
        self
    }
}

// Other ways to send the request.
// They return `impl Future + Send` because the compiler can't always infer `Send` by itself.
impl<'a, X: Execute<'a>, Q, F> PendingRequest<'a, X, Q, F> {
    /// Sends the request and ignores the response.
    ///
    /// The response isn't cached, but deleted items are still removed from the cache.
    pub fn discard(self) -> impl Future<Output = Result<(), X::Error>> + Send {
        let response = self.raw();
        async move { response.await.map(drop) }
    }

    /// Sends the request and returns the response as bytes, to parse it yourself.
    ///
    /// The response isn't cached, but deleted items are still removed from the cache.
    pub fn raw(self) -> impl Future<Output = Result<Bytes, X::Error>> + Send {
        let (request, execute) = self.prepare();
        execute.execute_raw(request)
    }

    /// Sends the request without caching the response.
    ///
    /// Only available on the requests that cache their response.
    pub fn uncached(self) -> impl Future<Output = Result<X::Output, RestError>> + Send
    where
        X: ExecuteCached<'a>,
        X::Output: DeserializeOwned + Send,
    {
        self.prepare().0.send()
    }
}

impl<'a, X: Execute<'a>, Q, F> IntoFuture for PendingRequest<'a, X, Q, F> {
    type Output = Result<X::Output, X::Error>;
    type IntoFuture = X::Future;

    fn into_future(self) -> Self::IntoFuture {
        let (request, execute) = self.prepare();
        execute.execute(request)
    }
}

impl<X, Q, F> fmt::Debug for PendingRequest<'_, X, Q, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // No path here, it can contain a webhook or interaction token.
        f.debug_struct("PendingRequest")
            .field("method", &self.request.as_request().method)
            .finish_non_exhaustive()
    }
}
