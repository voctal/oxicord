//! Application API methods.

use super::{Api, Execute, PendingRequest, send};
use bytes::Bytes;
use rscord_api_types::v10::{
    application::{
        ApiActivityInstance, ApiApplication, ApiApplicationRoleConnectionMetadata,
        RestUpdateApplicationBody, RestUpdateApplicationRoleConnectionsMetadataItem,
        RestUpdateMyApplicationBody, RestUploadApplicationAttachmentResponse,
    },
    routes::Route,
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::{MultipartForm, RestError};
use rscord_snowflake::ApplicationId;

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
    pub fn get_application_activity_instance<'a>(
        &'a self,
        application_id: ApplicationId,
        instance_id: &str,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = ApiActivityInstance, Error = RestError> + use<'a, B, M>,
    > {
        send(
            self.rest
                .request()
                .get(Route::ApplicationsGetActivityInstance {
                    application_id,
                    instance_id,
                }),
        )
    }

    /// Get application.
    ///
    /// `GET /applications/{application_id}`
    pub fn get_application(
        &self,
        application_id: ApplicationId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiApplication, Error = RestError>> {
        send(
            self.rest
                .request()
                .get(Route::GetApplication { application_id }),
        )
    }

    /// Get current application.
    ///
    /// `GET /applications/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/application#get-current-application>
    pub fn get_my_application(
        &self,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiApplication, Error = RestError>> {
        send(self.rest.request().get(Route::GetMyApplication))
    }

    /// Modify application.
    ///
    /// `PATCH /applications/{application_id}`
    pub fn update_application(
        &self,
        application_id: ApplicationId,
        body: RestUpdateApplicationBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiApplication, Error = RestError>> {
        send(
            self.rest
                .request()
                .patch(Route::UpdateApplication { application_id })
                .json(&body),
        )
    }

    /// Edit current application.
    ///
    /// `PATCH /applications/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/application#edit-current-application>
    pub fn update_my_application(
        &self,
        body: RestUpdateMyApplicationBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiApplication, Error = RestError>> {
        send(
            self.rest
                .request()
                .patch(Route::UpdateMyApplication)
                .json(&body),
        )
    }

    /// Get application role connection metadata records.
    ///
    /// `GET /applications/{application_id}/role-connections/metadata`
    ///
    /// See: <https://docs.discord.com/developers/resources/application-role-connection-metadata#get-application-role-connection-metadata-records>
    pub fn get_application_role_connections_metadata(
        &self,
        application_id: ApplicationId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiApplicationRoleConnectionMetadata>, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .get(Route::GetApplicationRoleConnectionsMetadata { application_id }),
        )
    }

    /// Update application role connection metadata records.
    ///
    /// `PUT /applications/{application_id}/role-connections/metadata`
    ///
    /// See: <https://docs.discord.com/developers/resources/application-role-connection-metadata#update-application-role-connection-metadata-records>
    pub fn update_application_role_connections_metadata(
        &self,
        application_id: ApplicationId,
        body: Vec<RestUpdateApplicationRoleConnectionsMetadataItem>,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiApplicationRoleConnectionMetadata>, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .put(Route::UpdateApplicationRoleConnectionsMetadata { application_id })
                .json(&body),
        )
    }

    /// Upload an ephemeral file, for an activity.
    ///
    /// `POST /applications/{application_id}/attachment`
    ///
    /// See: <https://docs.discord.com/developers/activities/overview>
    pub fn upload_application_attachment(
        &self,
        application_id: ApplicationId,
        filename: impl Into<String>,
        data: impl Into<Bytes>,
        content_type: Option<String>,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestUploadApplicationAttachmentResponse, Error = RestError>,
    > {
        let form = MultipartForm::new().file("file", filename, data, content_type);
        send(
            self.rest
                .request()
                .post(Route::UploadApplicationAttachment { application_id })
                .multipart(form),
        )
    }
}
