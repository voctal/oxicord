//! Entitlement API methods.

use super::{Api, Execute, PendingRequest, send};
use rscord_api_types::v10::{
    entitlement::{ApiEntitlement, RestCreateEntitlementBody, RestGetEntitlementsQuery},
    routes::Route,
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;
use rscord_snowflake::{ApplicationId, EntitlementId};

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
    pub fn get_entitlement(
        &self,
        application_id: ApplicationId,
        entitlement_id: EntitlementId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiEntitlement, Error = RestError>> {
        send(self.rest.request().get(Route::GetEntitlement {
            application_id,
            entitlement_id,
        }))
    }

    /// List entitlements.
    ///
    /// `GET /applications/{application_id}/entitlements`
    ///
    /// See: <https://docs.discord.com/developers/resources/entitlement#list-entitlements>
    pub fn get_entitlements(
        &self,
        application_id: ApplicationId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiEntitlement>, Error = RestError>,
        RestGetEntitlementsQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::GetEntitlements { application_id }),
        )
        .accept_query()
    }

    /// List entitlements for a user.
    ///
    /// `GET /users/@me/applications/{application_id}/entitlements`
    pub fn get_current_user_application_entitlements(
        &self,
        application_id: ApplicationId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiEntitlement>, Error = RestError>> {
        send(
            self.rest
                .request()
                .get(Route::GetCurrentUserApplicationEntitlements { application_id }),
        )
    }

    /// Create test entitlement.
    ///
    /// `POST /applications/{application_id}/entitlements`
    ///
    /// See: <https://docs.discord.com/developers/resources/entitlement#create-test-entitlement>
    pub fn create_entitlement(
        &self,
        application_id: ApplicationId,
        body: RestCreateEntitlementBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiEntitlement, Error = RestError>> {
        send(
            self.rest
                .request()
                .post(Route::CreateEntitlement { application_id })
                .json(&body),
        )
    }

    /// Delete test entitlement.
    ///
    /// `DELETE /applications/{application_id}/entitlements/{entitlement_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/entitlement#delete-test-entitlement>
    pub fn delete_entitlement(
        &self,
        application_id: ApplicationId,
        entitlement_id: EntitlementId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().delete(Route::DeleteEntitlement {
            application_id,
            entitlement_id,
        }))
    }

    /// Consume an entitlement.
    ///
    /// `POST /applications/{application_id}/entitlements/{entitlement_id}/consume`
    ///
    /// See: <https://docs.discord.com/developers/resources/entitlement#consume-an-entitlement>
    pub fn consume_entitlement(
        &self,
        application_id: ApplicationId,
        entitlement_id: EntitlementId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().post(Route::ConsumeEntitlement {
            application_id,
            entitlement_id,
        }))
    }
}
