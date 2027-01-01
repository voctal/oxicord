//! Sticker API methods.

use super::{Api, Execute, PendingRequest, send};
use bytes::Bytes;
use rscord_api_types::v10::{
    routes::Route,
    sticker::{
        ApiSticker, ApiStickerPack, RestCreateGuildStickerBody, RestListStickerPacksResponse,
    },
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::{MultipartForm, RestError};
use rscord_snowflake::{GuildId, StickerId, StickerPackId};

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
    pub fn get_sticker(
        &self,
        sticker_id: StickerId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiSticker, Error = RestError>> {
        send(self.rest.request().get(Route::GetSticker { sticker_id }))
    }

    /// List sticker packs.
    ///
    /// `GET /sticker-packs`
    ///
    /// See: <https://docs.discord.com/developers/resources/sticker#list-sticker-packs>
    pub fn list_sticker_packs(
        &self,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestListStickerPacksResponse, Error = RestError>,
    > {
        send(self.rest.request().get(Route::ListStickerPacks))
    }

    /// Get sticker pack.
    ///
    /// `GET /sticker-packs/{pack_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/sticker#get-sticker-pack>
    pub fn get_sticker_pack(
        &self,
        pack_id: StickerPackId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiStickerPack, Error = RestError>> {
        send(self.rest.request().get(Route::GetStickerPack { pack_id }))
    }

    /// Create guild sticker.
    ///
    /// `POST /guilds/{guild_id}/stickers`
    ///
    /// See: <https://docs.discord.com/developers/resources/sticker#create-guild-sticker>
    pub fn create_guild_sticker<'a>(
        &'a self,
        guild_id: GuildId,
        body: RestCreateGuildStickerBody,
        file: impl Into<Bytes>,
        filename: &str,
    ) -> PendingRequest<'a, impl Execute<'a, Output = ApiSticker, Error = RestError>> {
        send(
            self.rest
                .request()
                .post(Route::CreateGuildSticker { guild_id })
                .multipart(
                    MultipartForm::new()
                        .field("name", body.name)
                        .field("description", body.description)
                        .field("tags", body.tags)
                        .file("file", filename, file, None),
                ),
        )
    }
}
