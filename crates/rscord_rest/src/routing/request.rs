use std::sync::Arc;

use bytes::Bytes;
use hyper::Method;
use serde::Serialize;
use urlencoding::encode;

use crate::{MultipartForm, RatelimitPolicy};

/// A request's data to the Discord API.
#[derive(Clone, Debug)]
pub struct Request {
    pub method: Method,
    /// The path appended to the API base URL, e.g. `/channels/123/messages/456`.
    pub path: String,
    /// The rate-limit bucket route template, e.g. `channels/123/messages/:id`.
    pub route: String,
    /// The major parameter value for this route (a channel/guild/webhook id, or
    /// `"global"` for routes with none, e.g. `/gateway`).
    pub major_param: String,
    pub body: Option<Bytes>,
    /// When present, a JSON body is sent as the `payload_json` part.
    pub multipart: Option<MultipartForm>,
    /// Set by [`Request::json`] if serialization failed.
    pub(crate) body_error: Option<Arc<serde_json::Error>>,
    pub(crate) query_error: Option<String>,
    pub audit_log_reason: Option<String>,
    /// What to do when this request is rate limited. `None` uses the default of the client.
    ///
    /// See [`RatelimitPolicy`].
    pub ratelimit_policy: Option<RatelimitPolicy>,
    /// How many times this request can be retried. `None` uses
    /// [`RestBuilder::max_retries`](crate::RestBuilder::max_retries).
    pub max_retries: Option<u32>,
    /// Query string params, in insertion order.
    ///
    /// Not a map because the same key can be added more than once.
    pub query: Vec<(String, String)>,
}

impl Request {
    pub fn new(method: Method, route: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            method,
            path: path.into(),
            route: route.into(),
            major_param: "global".to_string(),
            body: None,
            multipart: None,
            body_error: None,
            query_error: None,
            audit_log_reason: None,
            ratelimit_policy: None,
            max_retries: None,
            query: Vec::new(),
        }
    }

    pub fn get(route: impl Into<String>, path: impl Into<String>) -> Self {
        Self::new(Method::GET, route, path)
    }
    pub fn post(route: impl Into<String>, path: impl Into<String>) -> Self {
        Self::new(Method::POST, route, path)
    }
    pub fn patch(route: impl Into<String>, path: impl Into<String>) -> Self {
        Self::new(Method::PATCH, route, path)
    }
    pub fn put(route: impl Into<String>, path: impl Into<String>) -> Self {
        Self::new(Method::PUT, route, path)
    }
    pub fn delete(route: impl Into<String>, path: impl Into<String>) -> Self {
        Self::new(Method::DELETE, route, path)
    }

    /// Sets the major parameter.
    ///
    /// Only needed when building a custom [`Request`]. The verb constructors
    /// default it to `"global"` and [`Request::raw`] infers it automatically.
    pub fn major_param(mut self, id: impl std::fmt::Display) -> Self {
        self.major_param = id.to_string();
        self
    }

    /// Builds a request for any path.
    ///
    /// The bucket route and major parameter are inferred heuristically (see the
    /// `routing::infer` module).
    pub fn raw(method: Method, path: impl Into<String>) -> Self {
        let path = path.into();
        let (route, major_param) = crate::routing::infer_route(&path);
        let mut req = Self::new(method, route, path);
        req.major_param = major_param;
        req
    }

    /// Attaches a JSON body. If serialization fails, the error is
    /// thrown by `Rest::execute`/`execute_raw` before sending.
    pub fn json<T: Serialize + ?Sized>(mut self, body: &T) -> Self {
        self.body_error = None;
        match serde_json::to_vec(body) {
            Ok(bytes) => self.body = Some(Bytes::from(bytes)),
            Err(e) => self.body_error = Some(Arc::new(e)),
        }
        self
    }

    /// Sends the form as multipart. If set, a JSON body becomes `payload_json`.
    pub fn multipart(mut self, form: MultipartForm) -> Self {
        self.multipart = Some(form);
        self
    }

    /// Sets the `X-Audit-Log-Reason` header for this request.
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.audit_log_reason = Some(reason.into());
        self
    }

    /// Sets what to do when this request is rate limited.
    ///
    /// See [`RatelimitPolicy`].
    pub fn ratelimit(mut self, policy: RatelimitPolicy) -> Self {
        self.ratelimit_policy = Some(policy);
        self
    }

    /// Sets how many times this request can be retried, instead of the default of the client.
    pub fn retries(mut self, retries: u32) -> Self {
        self.max_retries = Some(retries);
        self
    }

    /// Adds a query string parameter. Can be called more than once with the same `key`.
    pub fn query(mut self, key: impl Into<String>, value: impl ToString) -> Self {
        self.query.push((key.into(), value.to_string()));
        self
    }

    /// Appends serialized query parameters. Null fields are omitted.
    pub fn query_params(mut self, params: &(impl Serialize + ?Sized)) -> Self {
        match query_pairs(params) {
            Ok(pairs) => self.query.extend(pairs),
            Err(error) => self.query_error = Some(error),
        }
        self
    }

    /// Replaces the query string with a serialized struct or map.
    pub fn set_query_params(mut self, params: &(impl Serialize + ?Sized)) -> Self {
        self.query.clear();
        self.query_error = None;
        self.query_params(params)
    }

    pub(crate) fn full_path(&self) -> String {
        if self.query.is_empty() {
            return self.path.clone();
        }
        let qs = self
            .query
            .iter()
            .map(|(k, v)| format!("{}={}", encode(k), encode(v)))
            .collect::<Vec<_>>()
            .join("&");
        format!("{}?{qs}", self.path)
    }
}

fn query_pairs(params: &(impl Serialize + ?Sized)) -> Result<Vec<(String, String)>, String> {
    let value = serde_json::to_value(params).map_err(|e| e.to_string())?;
    let serde_json::Value::Object(fields) = value else {
        return Err("query parameters must be a struct or map".into());
    };
    fn scalar(value: serde_json::Value) -> Result<String, String> {
        match value {
            serde_json::Value::String(s) => Ok(s),
            serde_json::Value::Bool(b) => Ok(b.to_string()),
            serde_json::Value::Number(n) => Ok(n.to_string()),
            _ => Err("query values must be scalars or arrays of scalars".into()),
        }
    }
    let mut pairs = Vec::new();
    for (key, value) in fields {
        match value {
            serde_json::Value::Null => {}
            serde_json::Value::Array(values) => {
                for value in values {
                    pairs.push((key.clone(), scalar(value)?));
                }
            }
            value => pairs.push((key, scalar(value)?)),
        }
    }
    Ok(pairs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_discord_query_arrays_and_escapes_keys_and_values() {
        #[derive(Serialize)]
        struct Query {
            ids: Vec<u64>,
            enabled: bool,
            omitted: Option<String>,
            #[serde(rename = "search key")]
            search: String,
        }
        let query = Query {
            ids: vec![123, 456],
            enabled: true,
            omitted: None,
            search: "a&b c".into(),
        };
        let request = Request::get("test", "/test").query_params(&query);
        assert!(request.query_error.is_none());
        assert_eq!(
            request.full_path(),
            "/test?enabled=true&ids=123&ids=456&search%20key=a%26b%20c"
        );
    }

    #[test]
    fn rejects_nested_query_values() {
        let request =
            Request::get("test", "/test").query_params(&serde_json::json!({"filter": {"id": 1}}));
        assert!(request.query_error.is_some());
        let request =
            Request::get("test", "/test").query_params(&serde_json::json!({"ids": [[1]]}));
        assert!(request.query_error.is_some());
    }

    #[test]
    fn replacing_query_removes_previous_values_and_errors() {
        let request = Request::get("test", "/test")
            .query_params(&serde_json::json!({"bad": {"nested": true}}))
            .set_query_params(&serde_json::json!({"limit": 10}))
            .set_query_params(&serde_json::json!({"limit": 20}));
        assert!(request.query_error.is_none());
        assert_eq!(request.full_path(), "/test?limit=20");
    }
}
