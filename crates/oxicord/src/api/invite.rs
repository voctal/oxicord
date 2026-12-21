use oxicord_api_types::v10::routes::Route;
use oxicord_rest::MultipartForm;
use oxicord_snowflake::UserId;

use super::{Api, ApiError, CacheBackend, CacheModels};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Adds one target user to an invite.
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

    /// Removes one target user from an invite.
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

    /// Replaces the invite's target users with a single-column CSV of user IDs.
    pub async fn update_invite_target_users(
        &self,
        code: &str,
        csv: impl Into<bytes::Bytes>,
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
}
