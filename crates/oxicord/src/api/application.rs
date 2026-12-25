//! Application API methods.

use super::Api;
use oxicord_api_types::v10::{
    application::{
        ApiActivityInstance, ApiApplication, RestUpdateApplicationBody, RestUpdateMyApplicationBody,
    },
    routes::Route,
};
use oxicord_cache::{CacheBackend, CacheModels};
use oxicord_rest::RestError;
use oxicord_snowflake::ApplicationId;

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Fetches an activity instance for the application.
    ///
    /// `GET /applications/{application_id}/activity-instances/{instance_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/application#get-application-activity-instance>
    pub async fn get_application_activity_instance(
        &self,
        application_id: ApplicationId,
        instance_id: &str,
    ) -> Result<ApiActivityInstance, RestError> {
        self.rest
            .request()
            .get(Route::ApplicationsGetActivityInstance {
                application_id,
                instance_id,
            })
            .send()
            .await
    }

    /// Get application.
    ///
    /// `GET /applications/{application_id}`
    pub async fn get_application(
        &self,
        application_id: ApplicationId,
    ) -> Result<ApiApplication, RestError> {
        self.rest
            .request()
            .get(Route::GetApplication { application_id })
            .send()
            .await
    }

    /// Get current application.
    ///
    /// `GET /applications/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/application#get-current-application>
    pub async fn get_my_application(&self) -> Result<ApiApplication, RestError> {
        self.rest
            .request()
            .get(Route::GetMyApplication)
            .send()
            .await
    }

    /// Modify application.
    ///
    /// `PATCH /applications/{application_id}`
    pub async fn update_application(
        &self,
        application_id: ApplicationId,
        body: RestUpdateApplicationBody,
    ) -> Result<ApiApplication, RestError> {
        self.rest
            .request()
            .patch(Route::UpdateApplication { application_id })
            .json(&body)
            .send()
            .await
    }

    /// Edit current application.
    ///
    /// `PATCH /applications/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/application#edit-current-application>
    pub async fn update_my_application(
        &self,
        body: RestUpdateMyApplicationBody,
    ) -> Result<ApiApplication, RestError> {
        self.rest
            .request()
            .patch(Route::UpdateMyApplication)
            .json(&body)
            .send()
            .await
    }
}
