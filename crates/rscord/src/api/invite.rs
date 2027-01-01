use super::{Api, Execute, PendingRequest, send, send_raw};
use bytes::Bytes;
use rscord_api_types::v10::{
    invite::{
        ApiInvite, RestBulkAddInviteTargetUsersBody, RestBulkRemoveInviteTargetUsersBody,
        RestGetInviteTargetUsersJobStatusResponse, RestInviteResolveQuery,
    },
    routes::Route,
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::{MultipartForm, RestError};
use rscord_snowflake::UserId;

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Downloads the invite's target users as CSV.
    ///
    /// `GET /invites/{code}/target-users`
    ///
    /// See: <https://docs.discord.com/developers/resources/invite#get-target-users>
    pub fn get_invite_target_users<'a>(
        &'a self,
        code: &str,
    ) -> PendingRequest<'a, impl Execute<'a, Output = Bytes, Error = RestError> + use<'a, B, M>>
    {
        send_raw(
            self.rest
                .request()
                .get(Route::GetInviteTargetUsers { code }),
        )
    }

    /// Add target user.
    ///
    /// `PUT /invites/{code}/target-users/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/invite#add-target-user>
    pub fn add_invite_target_user<'a>(
        &'a self,
        code: &str,
        user_id: UserId,
    ) -> PendingRequest<'a, impl Execute<'a, Output = (), Error = RestError> + use<'a, B, M>> {
        send(
            self.rest
                .request()
                .put(Route::AddInviteTargetUser { code, user_id }),
        )
    }

    /// Remove target user.
    ///
    /// `DELETE /invites/{code}/target-users/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/invite#remove-target-user>
    pub fn remove_invite_target_user<'a>(
        &'a self,
        code: &str,
        user_id: UserId,
    ) -> PendingRequest<'a, impl Execute<'a, Output = (), Error = RestError> + use<'a, B, M>> {
        send(
            self.rest
                .request()
                .delete(Route::RemoveInviteTargetUser { code, user_id }),
        )
    }

    /// Update target users.
    ///
    /// `PUT /invites/{code}/target-users`
    ///
    /// See: <https://docs.discord.com/developers/resources/invite#update-target-users>
    pub fn update_invite_target_users<'a>(
        &'a self,
        code: &str,
        csv: impl Into<Bytes>,
    ) -> PendingRequest<'a, impl Execute<'a, Output = (), Error = RestError>> {
        let form = MultipartForm::new().file(
            "target_users_file",
            "users.csv",
            csv,
            Some("text/csv".into()),
        );
        send(
            self.rest
                .request()
                .put(Route::UpdateInviteTargetUsers { code })
                .multipart(form),
        )
    }

    /// Get invite.
    ///
    /// `GET /invites/{code}`
    ///
    /// See: <https://docs.discord.com/developers/resources/invite#get-invite>
    pub fn invite_resolve<'a>(
        &'a self,
        code: &str,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = ApiInvite, Error = RestError> + use<'a, B, M>,
        RestInviteResolveQuery,
    > {
        send(self.rest.request().get(Route::InviteResolve { code })).accept_query()
    }

    /// Delete invite.
    ///
    /// `DELETE /invites/{code}`
    ///
    /// See: <https://docs.discord.com/developers/resources/invite#delete-invite>
    pub fn invite_revoke<'a>(
        &'a self,
        code: &str,
    ) -> PendingRequest<'a, impl Execute<'a, Output = ApiInvite, Error = RestError> + use<'a, B, M>>
    {
        send(self.rest.request().delete(Route::InviteRevoke { code }))
    }

    /// Bulk add target users.
    ///
    /// `POST /invites/{code}/target-users/bulk-add`
    ///
    /// See: <https://docs.discord.com/developers/resources/invite#bulk-add-target-users>
    pub fn bulk_add_invite_target_users<'a>(
        &'a self,
        code: &str,
        body: RestBulkAddInviteTargetUsersBody,
    ) -> PendingRequest<'a, impl Execute<'a, Output = (), Error = RestError> + use<'a, B, M>> {
        send(
            self.rest
                .request()
                .post(Route::BulkAddInviteTargetUsers { code })
                .json(&body),
        )
    }

    /// Bulk remove target users.
    ///
    /// `POST /invites/{code}/target-users/bulk-delete`
    ///
    /// See: <https://docs.discord.com/developers/resources/invite#bulk-remove-target-users>
    pub fn bulk_remove_invite_target_users<'a>(
        &'a self,
        code: &str,
        body: RestBulkRemoveInviteTargetUsersBody,
    ) -> PendingRequest<'a, impl Execute<'a, Output = (), Error = RestError> + use<'a, B, M>> {
        send(
            self.rest
                .request()
                .post(Route::BulkRemoveInviteTargetUsers { code })
                .json(&body),
        )
    }

    /// Get target users job status.
    ///
    /// `GET /invites/{code}/target-users/job-status`
    ///
    /// See: <https://docs.discord.com/developers/resources/invite#get-target-users-job-status>
    pub fn get_invite_target_users_job_status<'a>(
        &'a self,
        code: &str,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = RestGetInviteTargetUsersJobStatusResponse, Error = RestError>
        + use<'a, B, M>,
    > {
        send(
            self.rest
                .request()
                .get(Route::GetInviteTargetUsersJobStatus { code }),
        )
    }
}
