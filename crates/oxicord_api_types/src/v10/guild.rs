use oxicord_macros::discord_type;
use oxicord_snowflake::GuildId;

/// A guild that is not available to the client, or that the client left.
///
/// <https://discord.com/developers/docs/resources/guild#unavailable-guild-object>
#[discord_type]
pub struct ApiUnavailableGuild {
    pub id: GuildId,
    #[serde(default)]
    pub unavailable: Option<bool>,
}
