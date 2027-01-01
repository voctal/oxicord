use super::{Api, Execute, PendingRequest, send};
use rscord_api_types::v10::{
    routes::Route,
    stage_instance::{ApiStageInstance, RestCreateStageInstanceBody, RestUpdateStageInstanceBody},
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;
use rscord_snowflake::ChannelId;

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Create stage instance.
    ///
    /// `POST /stage-instances`
    ///
    /// See: <https://docs.discord.com/developers/resources/stage-instance#create-stage-instance>
    pub fn create_stage_instance(
        &self,
        body: RestCreateStageInstanceBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiStageInstance, Error = RestError>> {
        send(
            self.rest
                .request()
                .post(Route::CreateStageInstance)
                .json(&body),
        )
    }

    /// Get stage instance.
    ///
    /// `GET /stage-instances/{channel_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/stage-instance#get-stage-instance>
    pub fn get_stage_instance(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiStageInstance, Error = RestError>> {
        send(
            self.rest
                .request()
                .get(Route::GetStageInstance { channel_id }),
        )
    }

    /// Modify stage instance.
    ///
    /// `PATCH /stage-instances/{channel_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/stage-instance#modify-stage-instance>
    pub fn update_stage_instance(
        &self,
        channel_id: ChannelId,
        body: RestUpdateStageInstanceBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiStageInstance, Error = RestError>> {
        send(
            self.rest
                .request()
                .patch(Route::UpdateStageInstance { channel_id })
                .json(&body),
        )
    }

    /// Delete stage instance.
    ///
    /// `DELETE /stage-instances/{channel_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/stage-instance#delete-stage-instance>
    pub fn delete_stage_instance(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .delete(Route::DeleteStageInstance { channel_id }),
        )
    }
}
