use std::{
    future::{Future, IntoFuture},
    pin::Pin,
};

use oxicord_api_types::v10::routes::Route;

pub struct RequestBuilder<'a, Q> {
    route: Route<'a>,
    query: Option<Q>,
}

impl<'a, Q> RequestBuilder<'a, Q> {
    pub fn new(route: Route<'a>) -> Self {
        Self { route, query: None }
    }

    pub fn query(mut self, query: Q) -> RequestBuilder<'a, Q> {
        self.query = Some(query);
        self
    }
}

impl<'a, Q> IntoFuture for RequestBuilder<'a, Q> {
    type Output = String;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {})
    }
}
