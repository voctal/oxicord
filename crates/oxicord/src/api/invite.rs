use super::{Api, ApiError, CacheBackend, CacheModels, PendingRequest};
use bytes::Bytes;
use oxicord_api_types::v10::{
    invite::{ApiInvite, RestInviteResolveQuery},
    routes::Route,
};
use oxicord_rest::{MultipartForm, RestError};
use oxicord_snowflake::UserId;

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
    pub async fn get_invite_target_users(&self, code: &str) -> Result<Bytes, ApiError<B::Error>> {
        Ok(self
            .rest
            .request()
            .get(Route::GetInviteTargetUsers { code })
            .send_raw()
            .await?)
    }

    /// Add target user.
    ///
    /// `PUT /invites/{code}/target-users/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/invite#add-target-user>
    pub async fn add_invite_target_user(
        &self,
        code: &str,
        user_id: UserId,
    ) -> Result<(), ApiError<B::Error>> {
        self.rest
            .request()
            .put(Route::AddInviteTargetUser { code, user_id })
            .send::<()>()
            .await?;
        Ok(())
    }

    /// Remove target user.
    ///
    /// `DELETE /invites/{code}/target-users/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/invite#remove-target-user>
    pub async fn remove_invite_target_user(
        &self,
        code: &str,
        user_id: UserId,
    ) -> Result<(), ApiError<B::Error>> {
        self.rest
            .request()
            .delete(Route::RemoveInviteTargetUser { code, user_id })
            .send::<()>()
            .await?;
        Ok(())
    }

    /// Update target users.
    ///
    /// `PUT /invites/{code}/target-users`
    ///
    /// See: <https://docs.discord.com/developers/resources/invite#update-target-users>
    pub async fn update_invite_target_users(
        &self,
        code: &str,
        csv: impl Into<Bytes>,
    ) -> Result<(), ApiError<B::Error>> {
        let form = MultipartForm::new().file(
            "target_users_file",
            "users.csv",
            csv,
            Some("text/csv".into()),
        );
        self.rest
            .request()
            .put(Route::UpdateInviteTargetUsers { code })
            .multipart(form)
            .send::<()>()
            .await?;
        Ok(())
    }

    /// Get invite.
    ///
    /// `GET /invites/{code}`
    ///
    /// See: <https://docs.discord.com/developers/resources/invite#get-invite>
    pub fn invite_resolve(
        &self,
        code: &str,
    ) -> PendingRequest<'_, RestInviteResolveQuery, ApiInvite> {
        PendingRequest::new(self.rest.request().get(Route::InviteResolve { code }))
    }

    /// Delete invite.
    ///
    /// `DELETE /invites/{code}`
    ///
    /// See: <https://docs.discord.com/developers/resources/invite#delete-invite>
    pub async fn invite_revoke(&self, code: &str) -> Result<ApiInvite, RestError> {
        self.rest
            .request()
            .delete(Route::InviteRevoke { code })
            .send()
            .await
    }
}
