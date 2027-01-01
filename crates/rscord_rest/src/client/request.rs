use std::fmt::Display;

use bytes::Bytes;
use hyper::Method;
use serde::{Serialize, de::DeserializeOwned};

use crate::{RatelimitPolicy, Request, Rest, RestError};

/// Creates requests using the configured REST client.
#[derive(Clone, Copy)]
pub struct RequestFactory<'a> {
    rest: &'a Rest,
}

impl<'a> RequestFactory<'a> {
    pub(crate) fn new(rest: &'a Rest) -> Self {
        Self { rest }
    }

    fn with_method(self, method: Method, path: impl Into<String>) -> RequestBuilder<'a> {
        RequestBuilder {
            rest: self.rest,
            request: Request::raw(method, path),
        }
    }

    pub fn get(self, path: impl Into<String>) -> RequestBuilder<'a> {
        self.with_method(Method::GET, path)
    }

    pub fn post(self, path: impl Into<String>) -> RequestBuilder<'a> {
        self.with_method(Method::POST, path)
    }

    pub fn patch(self, path: impl Into<String>) -> RequestBuilder<'a> {
        self.with_method(Method::PATCH, path)
    }

    pub fn put(self, path: impl Into<String>) -> RequestBuilder<'a> {
        self.with_method(Method::PUT, path)
    }

    pub fn delete(self, path: impl Into<String>) -> RequestBuilder<'a> {
        self.with_method(Method::DELETE, path)
    }
}

/// A pending request. Call `send` or `send_raw` to execute it.
pub struct RequestBuilder<'a> {
    rest: &'a Rest,
    request: Request,
}

impl RequestBuilder<'_> {
    /// Appends a query parameter. Repeated keys are preserved.
    pub fn query(mut self, key: impl Into<String>, value: impl ToString) -> Self {
        self.request = self.request.query(key, value);
        self
    }

    /// Appends a query parameter when a value is present.
    pub fn query_opt(self, key: impl Into<String>, value: Option<impl ToString>) -> Self {
        match value {
            Some(value) => self.query(key, value),
            None => self,
        }
    }

    /// Replaces all occurrences of a query key.
    pub fn set_query(mut self, key: impl Into<String>, value: impl ToString) -> Self {
        let key = key.into();
        self.request.query.retain(|(existing, _)| existing != &key);
        self.query(key, value)
    }

    /// Appends a serializable query struct or map. Arrays use repeated keys.
    /// Serialization errors are returned when sending.
    pub fn query_params(mut self, params: &(impl Serialize + ?Sized)) -> Self {
        self.request = self.request.query_params(params);
        self
    }

    /// Replaces the query string with a serialized struct or map.
    pub fn set_query_params(mut self, params: &(impl Serialize + ?Sized)) -> Self {
        self.request = self.request.set_query_params(params);
        self
    }

    /// Appends a query struct when present.
    pub fn query_params_opt(self, params: Option<&(impl Serialize + ?Sized)>) -> Self {
        match params {
            Some(params) => self.query_params(params),
            None => self,
        }
    }

    /// Overrides the inferred rate-limit route and major parameter.
    pub fn route(mut self, route: impl Into<String>, major: impl Display) -> Self {
        self.request.route = route.into();
        self.request.major_param = major.to_string();
        self
    }

    /// Serializes the JSON body. Serialization errors are returned when sending.
    pub fn json(mut self, body: &(impl Serialize + ?Sized)) -> Self {
        self.request = self.request.json(body);
        self
    }

    /// Sends a multipart form. Use `json` as well for Discord's `payload_json`.
    pub fn multipart(mut self, form: crate::MultipartForm) -> Self {
        self.request = self.request.multipart(form);
        self
    }

    /// Sets the audit-log reason.
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.request = self.request.reason(reason);
        self
    }

    /// Sets what to do when this request is rate limited.
    ///
    /// See [`RatelimitPolicy`].
    pub fn ratelimit(mut self, policy: RatelimitPolicy) -> Self {
        self.request = self.request.ratelimit(policy);
        self
    }

    /// Sets how many times this request can be retried, instead of the default of the client.
    pub fn retries(mut self, retries: u32) -> Self {
        self.request = self.request.retries(retries);
        self
    }

    /// Marks the query as invalid. The error is returned when sending.
    pub fn invalid_query(mut self, error: impl Into<String>) -> Self {
        self.request.query_error = Some(error.into());
        self
    }

    /// The request that will be sent.
    pub fn as_request(&self) -> &Request {
        &self.request
    }

    /// Sends the request and deserializes its response.
    pub async fn send<T: DeserializeOwned>(self) -> Result<T, RestError> {
        self.rest.execute(self.request).await
    }

    /// Sends the request and returns its response bytes.
    pub async fn send_raw(self) -> Result<Bytes, RestError> {
        self.rest.execute_raw(self.request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_query_and_json_without_sending() {
        let rest = Rest::without_token();
        let builder = rest
            .request()
            .post("/guilds/123/channels")
            .query("name", "a b")
            .query_opt("limit", None::<u8>)
            .json(&serde_json::json!({"name": "general"}));
        assert_eq!(builder.request.method, Method::POST);
        assert_eq!(builder.request.major_param, "123");
        assert_eq!(
            builder.request.full_path(),
            "/guilds/123/channels?name=a%20b"
        );
        assert_eq!(
            builder.request.body.as_deref(),
            Some(&b"{\"name\":\"general\"}"[..])
        );
    }

    #[test]
    fn stores_the_ratelimit_policy_and_the_retries() {
        let rest = Rest::without_token();
        let builder = rest.request().get("/users/@me");
        assert_eq!(builder.as_request().ratelimit_policy, None);
        assert_eq!(builder.as_request().max_retries, None);

        let builder = builder.ratelimit(RatelimitPolicy::Fail).retries(0);
        assert_eq!(
            builder.as_request().ratelimit_policy,
            Some(RatelimitPolicy::Fail)
        );
        assert_eq!(builder.as_request().max_retries, Some(0));
    }

    #[tokio::test]
    async fn invalid_queries_fail_before_sending() {
        let rest = Rest::without_token();
        let result = rest
            .request()
            .get("/users/@me")
            .invalid_query("missing")
            .send_raw()
            .await;
        assert!(matches!(result, Err(RestError::Query(error)) if error == "missing"));
    }

    #[test]
    fn overrides_the_inferred_route() {
        let rest = Rest::without_token();
        let builder = rest
            .request()
            .post("/webhooks/123/token")
            .route("webhooks/:id/:token", 123);
        assert_eq!(builder.request.route, "webhooks/:id/:token");
        assert_eq!(builder.request.major_param, "123");
    }
}
