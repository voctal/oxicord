//! Sticker types.

use oxicord_macros::{DiscordBuilder, discord_enum, discord_type};
use oxicord_snowflake::{GuildId, SkuId, StickerId, StickerPackId};

use crate::v10::user::ApiUser;

/// A sticker that can be sent in messages.
///
/// See <https://docs.discord.com/developers/resources/sticker#sticker-object-sticker-structure>
#[discord_type]
pub struct ApiSticker {
    /// [Id of the sticker](https://docs.discord.com/developers/reference#image-formatting).
    pub id: StickerId,
    /// For standard stickers, id of the pack the sticker is from.
    pub pack_id: Option<StickerPackId>,
    /// Name of the sticker.
    pub name: String,
    /// Description of the sticker.
    #[nullable]
    pub description: Option<String>,
    /// Autocomplete/suggestion tags for the sticker (max 200 characters).
    ///
    /// A comma separated list of keywords is the format used in this field by standard stickers, but this is just a convention. Incidentally the client will always use a name generated from an emoji as the value of this field when creating or modifying a guild sticker.
    pub tags: String,
    /// [Type of sticker](https://docs.discord.com/developers/resources/sticker#sticker-object-sticker-types).
    #[serde(rename = "type")]
    pub kind: StickerType,
    /// [Type of sticker format](https://docs.discord.com/developers/resources/sticker#sticker-object-sticker-format-types).
    pub format_type: StickerFormatType,
    /// Whether this guild sticker can be used, may be false due to loss of Server Boosts.
    pub available: Option<bool>,
    /// Id of the guild that owns this sticker.
    pub guild_id: Option<GuildId>,
    /// The user that uploaded the guild sticker.
    pub user: Option<ApiUser>,
    /// The standard sticker's sort order within its pack.
    pub sort_value: Option<i32>,
}

/// The type of a sticker.
///
/// See <https://docs.discord.com/developers/resources/sticker#sticker-object-sticker-types>
#[discord_enum(u8)]
pub enum StickerType {
    /// An official sticker in a pack.
    Standard = 1,
    /// A sticker uploaded to a guild for the guild's members.
    Guild = 2,
}

/// The file format of a sticker.
///
/// See <https://docs.discord.com/developers/resources/sticker#sticker-object-sticker-format-types>
#[discord_enum(u8)]
pub enum StickerFormatType {
    Png = 1,
    Apng = 2,
    Lottie = 3,
    Gif = 4,
}

/// The smallest amount of data required to render a sticker.
///
/// See <https://docs.discord.com/developers/resources/sticker#sticker-item-object-sticker-item-structure>
#[discord_type]
pub struct ApiStickerItem {
    /// Id of the sticker.
    pub id: StickerId,
    /// Name of the sticker.
    pub name: String,
    /// [Type of sticker format](https://docs.discord.com/developers/resources/sticker#sticker-object-sticker-format-types).
    pub format_type: StickerFormatType,
}

impl From<ApiSticker> for ApiStickerItem {
    fn from(sticker: ApiSticker) -> Self {
        Self {
            id: sticker.id,
            name: sticker.name,
            format_type: sticker.format_type,
        }
    }
}

/// A pack of standard stickers.
///
/// See <https://docs.discord.com/developers/resources/sticker#sticker-pack-object-sticker-pack-structure>
#[discord_type]
pub struct ApiStickerPack {
    /// Id of the sticker pack.
    pub id: StickerPackId,
    /// The stickers in the pack.
    pub stickers: Vec<ApiSticker>,
    /// Name of the sticker pack.
    pub name: String,
    /// Id of the pack's SKU.
    pub sku_id: SkuId,
    /// Id of a sticker in the pack which is shown as the pack's icon.
    pub cover_sticker_id: Option<StickerId>,
    /// Description of the sticker pack.
    pub description: String,
    /// Id of the sticker pack's [banner image](https://docs.discord.com/developers/reference#image-formatting).
    pub banner_asset_id: Option<String>,
}

/// Response of [`Route::ListStickerPacks`](crate::v10::routes::Route::ListStickerPacks).
///
/// See <https://docs.discord.com/developers/resources/sticker#list-sticker-packs-response-structure>
#[discord_type]
pub struct RestListStickerPacksResponse {
    /// The available sticker packs.
    pub sticker_packs: Vec<ApiStickerPack>,
}

/// Body of [`Route::CreateGuildSticker`](crate::v10::routes::Route::CreateGuildSticker).
///
/// This route takes a form: the fields of this type are sent next to `file`, the sticker file to
/// upload (PNG, APNG, GIF, or Lottie JSON file, max 512 KiB), which is not part of this type.
///
/// See <https://docs.discord.com/developers/resources/sticker#create-guild-sticker-form-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateGuildStickerBody {
    /// Name of the sticker (2-30 characters).
    pub name: String,
    /// Description of the sticker (empty or 2-100 characters).
    pub description: String,
    /// Autocomplete/suggestion tags for the sticker (max 200 characters).
    pub tags: String,
}

/// Body of [`Route::UpdateGuildSticker`](crate::v10::routes::Route::UpdateGuildSticker).
///
/// See <https://docs.discord.com/developers/resources/sticker#modify-guild-sticker-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateGuildStickerBody {
    /// Name of the sticker (2-30 characters).
    pub name: Option<String>,
    /// Description of the sticker (2-100 characters).
    pub description: Option<Option<String>>,
    /// Autocomplete/suggestion tags for the sticker (max 200 characters).
    pub tags: Option<String>,
}
