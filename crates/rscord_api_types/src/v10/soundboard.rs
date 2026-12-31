//! Soundboard types.

use rscord_macros::{DiscordBuilder, discord_type};
use rscord_snowflake::{EmojiId, GuildId, SoundboardSoundId};

use crate::v10::user::ApiUser;

/// A sound that can be played in a voice channel.
///
/// See <https://docs.discord.com/developers/resources/soundboard#soundboard-sound-object-soundboard-sound-structure>
#[discord_type]
pub struct ApiSoundboardSound {
    /// The name of this sound.
    pub name: String,
    /// The id of this sound.
    pub sound_id: SoundboardSoundId,
    /// The volume of this sound, from 0 to 1.
    pub volume: f64,
    /// The id of this sound's custom emoji.
    #[nullable]
    pub emoji_id: Option<EmojiId>,
    /// The unicode character of this sound's standard emoji.
    #[nullable]
    pub emoji_name: Option<String>,
    /// The id of the guild this sound is in. The default sounds don't have one.
    pub guild_id: Option<GuildId>,
    /// Whether this sound can be used, may be false due to loss of Server Boosts.
    pub available: bool,
    /// The user who created this sound.
    pub user: Option<ApiUser>,
}

/// Body of [`Route::SendSoundboardSound`](crate::v10::routes::Route::SendSoundboardSound).
///
/// See <https://docs.discord.com/developers/resources/soundboard#send-soundboard-sound-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestSendSoundboardSoundBody {
    /// The id of the soundboard sound to play.
    pub sound_id: SoundboardSoundId,
    /// The id of the guild the soundboard sound is from, required to play sounds from different servers.
    pub source_guild_id: Option<GuildId>,
}

/// Response of [`Route::ListGuildSoundboardSounds`](crate::v10::routes::Route::ListGuildSoundboardSounds).
///
/// See <https://docs.discord.com/developers/resources/soundboard#list-guild-soundboard-sounds-response-structure>
#[discord_type]
pub struct RestListGuildSoundboardSoundsResponse {
    /// The sounds of the guild.
    pub items: Vec<ApiSoundboardSound>,
}

/// Body of [`Route::CreateGuildSoundboardSound`](crate::v10::routes::Route::CreateGuildSoundboardSound).
///
/// Soundboard sounds have a max file size of 512kb and a max duration of 5.2 seconds.
///
/// See <https://docs.discord.com/developers/resources/soundboard#create-guild-soundboard-sound-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateGuildSoundboardSoundBody {
    /// Name of the soundboard sound (2-32 characters).
    pub name: String,
    /// The mp3 or ogg sound data, base64 encoded, similar to [image data](https://docs.discord.com/developers/reference#image-data).
    pub sound: String,
    /// The volume of the soundboard sound, from 0 to 1, defaults to 1.
    pub volume: Option<f64>,
    /// The id of the custom emoji for the soundboard sound.
    pub emoji_id: Option<EmojiId>,
    /// The unicode character of a standard emoji for the soundboard sound.
    pub emoji_name: Option<String>,
}

/// Body of [`Route::UpdateGuildSoundboardSound`](crate::v10::routes::Route::UpdateGuildSoundboardSound).
///
/// See <https://docs.discord.com/developers/resources/soundboard#modify-guild-soundboard-sound-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateGuildSoundboardSoundBody {
    /// Name of the soundboard sound (2-32 characters).
    pub name: Option<String>,
    /// The volume of the soundboard sound, from 0 to 1.
    pub volume: Option<Option<f64>>,
    /// The id of the custom emoji for the soundboard sound.
    pub emoji_id: Option<Option<EmojiId>>,
    /// The unicode character of a standard emoji for the soundboard sound.
    pub emoji_name: Option<Option<String>>,
}
