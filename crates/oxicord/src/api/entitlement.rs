//! Entitlement API methods.

use super::{Api, PendingRequest};
use oxicord_api_types::v10::{
    entitlement::{ApiEntitlement, RestCreateEntitlementBody, RestGetEntitlementsQuery},
    routes::Route,
};
use oxicord_cache::{CacheBackend, CacheModels};
use oxicord_rest::RestError;
use oxicord_snowflake::{ApplicationId, EntitlementId};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Get entitlement.
    ///
    /// `GET /applications/{application_id}/entitlements/{entitlement_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/entitlement#get-entitlement>
    pub async fn get_entitlement(
        &self,
        application_id: ApplicationId,
        entitlement_id: EntitlementId,
    ) -> Result<ApiEntitlement, RestError> {
        self.rest
            .request()
            .get(Route::GetEntitlement {
                application_id,
                entitlement_id,
            })
            .send()
            .await
    }

    /// List entitlements.
    ///
    /// `GET /applications/{application_id}/entitlements`
    ///
    /// See: <https://docs.discord.com/developers/resources/entitlement#list-entitlements>
    pub fn get_entitlements(
        &self,
        application_id: ApplicationId,
    ) -> PendingRequest<'_, RestGetEntitlementsQuery, Vec<ApiEntitlement>> {
        PendingRequest::new(
            self.rest
                .request()
                .get(Route::GetEntitlements { application_id }),
        )
    }

    /// List entitlements for a user.
    ///
    /// `GET /users/@me/applications/{application_id}/entitlements`
    pub async fn get_current_user_application_entitlements(
        &self,
        application_id: ApplicationId,
    ) -> Result<Vec<ApiEntitlement>, RestError> {
        self.rest
            .request()
            .get(Route::GetCurrentUserApplicationEntitlements { application_id })
            .send()
            .await
    }

    /// Create test entitlement.
    ///
    /// `POST /applications/{application_id}/entitlements`
    ///
    /// See: <https://docs.discord.com/developers/resources/entitlement#create-test-entitlement>
    pub async fn create_entitlement(
        &self,
        application_id: ApplicationId,
        body: RestCreateEntitlementBody,
    ) -> Result<ApiEntitlement, RestError> {
        self.rest
            .request()
            .post(Route::CreateEntitlement { application_id })
            .json(&body)
            .send()
            .await
    }

    /// Delete test entitlement.
    ///
    /// `DELETE /applications/{application_id}/entitlements/{entitlement_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/entitlement#delete-test-entitlement>
    pub async fn delete_entitlement(
        &self,
        application_id: ApplicationId,
        entitlement_id: EntitlementId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteEntitlement {
                application_id,
                entitlement_id,
            })
            .send()
            .await
    }

    /// Consume an entitlement.
    ///
    /// `POST /applications/{application_id}/entitlements/{entitlement_id}/consume`
    ///
    /// See: <https://docs.discord.com/developers/resources/entitlement#consume-an-entitlement>
    pub async fn consume_entitlement(
        &self,
        application_id: ApplicationId,
        entitlement_id: EntitlementId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .post(Route::ConsumeEntitlement {
                application_id,
                entitlement_id,
            })
            .send()
            .await
    }
}
