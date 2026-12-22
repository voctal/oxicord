//! Sticker API methods.

use super::Api;
use bytes::Bytes;
use oxicord_api_types::v10::{
    routes::Route,
    sticker::{
        ApiSticker, ApiStickerPack, RestCreateGuildStickerBody, RestListStickerPacksResponse,
    },
};
use oxicord_cache::{CacheBackend, CacheModels};
use oxicord_rest::{MultipartForm, RestError};
use oxicord_snowflake::{GuildId, StickerId, StickerPackId};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Get sticker.
    ///
    /// `GET /stickers/{sticker_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/sticker#get-sticker>
    pub async fn get_sticker(&self, sticker_id: StickerId) -> Result<ApiSticker, RestError> {
        self.rest
            .request()
            .get(Route::GetSticker { sticker_id })
            .send()
            .await
    }

    /// List sticker packs.
    ///
    /// `GET /sticker-packs`
    ///
    /// See: <https://docs.discord.com/developers/resources/sticker#list-sticker-packs>
    pub async fn list_sticker_packs(&self) -> Result<RestListStickerPacksResponse, RestError> {
        self.rest
            .request()
            .get(Route::ListStickerPacks)
            .send()
            .await
    }

    /// Get sticker pack.
    ///
    /// `GET /sticker-packs/{pack_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/sticker#get-sticker-pack>
    pub async fn get_sticker_pack(
        &self,
        pack_id: StickerPackId,
    ) -> Result<ApiStickerPack, RestError> {
        self.rest
            .request()
            .get(Route::GetStickerPack { pack_id })
            .send()
            .await
    }

    /// Create guild sticker.
    ///
    /// `POST /guilds/{guild_id}/stickers`
    ///
    /// See: <https://docs.discord.com/developers/resources/sticker#create-guild-sticker>
    pub async fn create_guild_sticker(
        &self,
        guild_id: GuildId,
        body: RestCreateGuildStickerBody,
        file: impl Into<Bytes>,
        filename: &str,
    ) -> Result<ApiSticker, RestError> {
        self.rest
            .request()
            .post(Route::CreateGuildSticker { guild_id })
            .multipart(
                MultipartForm::new()
                    .field("name", body.name)
                    .field("description", body.description)
                    .field("tags", body.tags)
                    .file("file", filename, file, None),
            )
            .send()
            .await
    }
}
