//! Emoji API methods.

use super::Api;
use oxicord_api_types::v10::{
    emoji::{
        ApiEmoji, RestCreateApplicationEmojiBody, RestListApplicationEmojisResponse,
        RestUpdateApplicationEmojiBody,
    },
    routes::Route,
};
use oxicord_cache::{CacheBackend, CacheModels};
use oxicord_rest::RestError;
use oxicord_snowflake::{ApplicationId, EmojiId};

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
    pub async fn list_application_emojis(
        &self,
        application_id: ApplicationId,
    ) -> Result<RestListApplicationEmojisResponse, RestError> {
        self.rest
            .request()
            .get(Route::ListApplicationEmojis { application_id })
            .send()
            .await
    }

    /// Get application emoji.
    ///
    /// `GET /applications/{application_id}/emojis/{emoji_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#get-application-emoji>
    pub async fn get_application_emoji(
        &self,
        application_id: ApplicationId,
        emoji_id: EmojiId,
    ) -> Result<ApiEmoji, RestError> {
        self.rest
            .request()
            .get(Route::GetApplicationEmoji {
                application_id,
                emoji_id,
            })
            .send()
            .await
    }

    /// Create application emoji.
    ///
    /// `POST /applications/{application_id}/emojis`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#create-application-emoji>
    pub async fn create_application_emoji(
        &self,
        application_id: ApplicationId,
        body: RestCreateApplicationEmojiBody,
    ) -> Result<ApiEmoji, RestError> {
        self.rest
            .request()
            .post(Route::CreateApplicationEmoji { application_id })
            .json(&body)
            .send()
            .await
    }

    /// Modify application emoji.
    ///
    /// `PATCH /applications/{application_id}/emojis/{emoji_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#modify-application-emoji>
    pub async fn update_application_emoji(
        &self,
        application_id: ApplicationId,
        emoji_id: EmojiId,
        body: RestUpdateApplicationEmojiBody,
    ) -> Result<ApiEmoji, RestError> {
        self.rest
            .request()
            .patch(Route::UpdateApplicationEmoji {
                application_id,
                emoji_id,
            })
            .json(&body)
            .send()
            .await
    }

    /// Delete application emoji.
    ///
    /// `DELETE /applications/{application_id}/emojis/{emoji_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#delete-application-emoji>
    pub async fn delete_application_emoji(
        &self,
        application_id: ApplicationId,
        emoji_id: EmojiId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteApplicationEmoji {
                application_id,
                emoji_id,
            })
            .send()
            .await
    }
}
