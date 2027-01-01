//! Emoji API methods.

use super::{Api, Execute, PendingRequest, send};
use rscord_api_types::v10::{
    emoji::{
        ApiEmoji, RestCreateApplicationEmojiBody, RestListApplicationEmojisResponse,
        RestUpdateApplicationEmojiBody,
    },
    routes::Route,
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;
use rscord_snowflake::{ApplicationId, EmojiId};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// List application emojis.
    ///
    /// `GET /applications/{application_id}/emojis`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#list-application-emojis>
    pub fn list_application_emojis(
        &self,
        application_id: ApplicationId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestListApplicationEmojisResponse, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .get(Route::ListApplicationEmojis { application_id }),
        )
    }

    /// Get application emoji.
    ///
    /// `GET /applications/{application_id}/emojis/{emoji_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#get-application-emoji>
    pub fn get_application_emoji(
        &self,
        application_id: ApplicationId,
        emoji_id: EmojiId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiEmoji, Error = RestError>> {
        send(self.rest.request().get(Route::GetApplicationEmoji {
            application_id,
            emoji_id,
        }))
    }

    /// Create application emoji.
    ///
    /// `POST /applications/{application_id}/emojis`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#create-application-emoji>
    pub fn create_application_emoji(
        &self,
        application_id: ApplicationId,
        body: RestCreateApplicationEmojiBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiEmoji, Error = RestError>> {
        send(
            self.rest
                .request()
                .post(Route::CreateApplicationEmoji { application_id })
                .json(&body),
        )
    }

    /// Modify application emoji.
    ///
    /// `PATCH /applications/{application_id}/emojis/{emoji_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#modify-application-emoji>
    pub fn update_application_emoji(
        &self,
        application_id: ApplicationId,
        emoji_id: EmojiId,
        body: RestUpdateApplicationEmojiBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiEmoji, Error = RestError>> {
        send(
            self.rest
                .request()
                .patch(Route::UpdateApplicationEmoji {
                    application_id,
                    emoji_id,
                })
                .json(&body),
        )
    }

    /// Delete application emoji.
    ///
    /// `DELETE /applications/{application_id}/emojis/{emoji_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#delete-application-emoji>
    pub fn delete_application_emoji(
        &self,
        application_id: ApplicationId,
        emoji_id: EmojiId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().delete(Route::DeleteApplicationEmoji {
            application_id,
            emoji_id,
        }))
    }
}
