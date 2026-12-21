//! Permission types.
//!
//! Permissions are sent by Discord as stringified numbers, so [`Permissions`]
//! serializes into a string (and deserializes from a string or a number).

use std::{fmt, str::FromStr};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

bitflags::bitflags! {
    /// A set of permissions, of a role, a member or an overwrite.
    ///
    /// Unknown bits are kept when it deserializes.
    ///
    /// See <https://docs.discord.com/developers/topics/permissions#permissions-bitwise-permission-flags>
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct Permissions: u64 {
        /// Allows creation of instant invites.
        ///
        /// Channel types: Text, Voice, Stage.
        const CREATE_INSTANT_INVITE = 1 << 0;
        /// Allows kicking members.
        ///
        /// Requires two-factor authentication when used on a guild that has server-wide 2FA enabled.
        const KICK_MEMBERS = 1 << 1;
        /// Allows banning members.
        ///
        /// Requires two-factor authentication when used on a guild that has server-wide 2FA enabled.
        const BAN_MEMBERS = 1 << 2;
        /// Allows all permissions and bypasses channel permission overwrites.
        ///
        /// Requires two-factor authentication when used on a guild that has server-wide 2FA enabled.
        const ADMINISTRATOR = 1 << 3;
        /// Allows management and editing of channels.
        ///
        /// Channel types: Text, Voice, Stage. Requires two-factor authentication when used on a guild that has server-wide 2FA enabled.
        const MANAGE_CHANNELS = 1 << 4;
        /// Allows management and editing of the guild.
        ///
        /// Requires two-factor authentication when used on a guild that has server-wide 2FA enabled.
        const MANAGE_GUILD = 1 << 5;
        /// Allows for adding new reactions to messages. This permission does not apply to reacting with an existing reaction on a message.
        ///
        /// Channel types: Text, Voice, Stage.
        const ADD_REACTIONS = 1 << 6;
        /// Allows for viewing of audit logs.
        const VIEW_AUDIT_LOG = 1 << 7;
        /// Allows for using priority speaker in a voice channel.
        ///
        /// Channel types: Voice.
        const PRIORITY_SPEAKER = 1 << 8;
        /// Allows the user to go live.
        ///
        /// Channel types: Voice, Stage.
        const STREAM = 1 << 9;
        /// Allows guild members to view a channel, which includes reading messages in text channels and joining voice channels.
        ///
        /// Channel types: Text, Voice, Stage.
        const VIEW_CHANNEL = 1 << 10;
        /// Allows for sending messages in a channel and creating threads in a forum (does not allow sending messages in threads).
        ///
        /// Channel types: Text, Voice, Stage.
        const SEND_MESSAGES = 1 << 11;
        /// Allows for sending of `/tts` messages.
        ///
        /// Channel types: Text, Voice, Stage.
        const SEND_TTS_MESSAGES = 1 << 12;
        /// Allows for deletion of other users messages.
        ///
        /// Channel types: Text, Voice, Stage. Requires two-factor authentication when used on a guild that has server-wide 2FA enabled.
        const MANAGE_MESSAGES = 1 << 13;
        /// Links sent by users with this permission will be auto-embedded.
        ///
        /// Channel types: Text, Voice, Stage.
        const EMBED_LINKS = 1 << 14;
        /// Allows for uploading images and files.
        ///
        /// Channel types: Text, Voice, Stage.
        const ATTACH_FILES = 1 << 15;
        /// Allows for reading of message history.
        ///
        /// Channel types: Text, Voice, Stage.
        const READ_MESSAGE_HISTORY = 1 << 16;
        /// Allows for using the `@everyone` tag to notify all users in a channel, and the `@here` tag to notify all online users in a channel.
        ///
        /// Channel types: Text, Voice, Stage.
        const MENTION_EVERYONE = 1 << 17;
        /// Allows the usage of custom emojis from other servers.
        ///
        /// Channel types: Text, Voice, Stage.
        const USE_EXTERNAL_EMOJIS = 1 << 18;
        /// Allows for viewing guild insights.
        const VIEW_GUILD_INSIGHTS = 1 << 19;
        /// Allows for joining of a voice channel.
        ///
        /// Channel types: Voice, Stage.
        const CONNECT = 1 << 20;
        /// Allows for speaking in a voice channel.
        ///
        /// Channel types: Voice.
        const SPEAK = 1 << 21;
        /// Allows for muting members in a voice channel.
        ///
        /// Channel types: Voice, Stage.
        const MUTE_MEMBERS = 1 << 22;
        /// Allows for deafening of members in a voice channel.
        ///
        /// Channel types: Voice.
        const DEAFEN_MEMBERS = 1 << 23;
        /// Allows for moving of members between voice channels.
        ///
        /// Channel types: Voice, Stage.
        const MOVE_MEMBERS = 1 << 24;
        /// Allows for using voice-activity-detection in a voice channel.
        ///
        /// Channel types: Voice.
        const USE_VAD = 1 << 25;
        /// Allows for modification of own nickname.
        const CHANGE_NICKNAME = 1 << 26;
        /// Allows for modification of other users nicknames.
        const MANAGE_NICKNAMES = 1 << 27;
        /// Allows management and editing of roles.
        ///
        /// Channel types: Text, Voice, Stage. Requires two-factor authentication when used on a guild that has server-wide 2FA enabled.
        const MANAGE_ROLES = 1 << 28;
        /// Allows management and editing of webhooks.
        ///
        /// Channel types: Text, Voice, Stage. Requires two-factor authentication when used on a guild that has server-wide 2FA enabled.
        const MANAGE_WEBHOOKS = 1 << 29;
        /// Allows for editing and deleting emojis, stickers, and soundboard sounds created by all users.
        ///
        /// Requires two-factor authentication when used on a guild that has server-wide 2FA enabled.
        const MANAGE_GUILD_EXPRESSIONS = 1 << 30;
        /// Allows members to use application commands, including slash commands and context menu commands.
        ///
        /// Channel types: Text, Voice, Stage.
        const USE_APPLICATION_COMMANDS = 1 << 31;
        /// Allows for requesting to speak in stage channels.
        ///
        /// Channel types: Stage.
        const REQUEST_TO_SPEAK = 1 << 32;
        /// Allows for editing and deleting scheduled events created by all users.
        ///
        /// Channel types: Voice, Stage.
        const MANAGE_EVENTS = 1 << 33;
        /// Allows for deleting and archiving threads, and viewing all private threads.
        ///
        /// Channel types: Text. Requires two-factor authentication when used on a guild that has server-wide 2FA enabled.
        const MANAGE_THREADS = 1 << 34;
        /// Allows for creating public and announcement threads.
        ///
        /// Channel types: Text.
        const CREATE_PUBLIC_THREADS = 1 << 35;
        /// Allows for creating private threads.
        ///
        /// Channel types: Text.
        const CREATE_PRIVATE_THREADS = 1 << 36;
        /// Allows the usage of custom stickers from other servers.
        ///
        /// Channel types: Text, Voice, Stage.
        const USE_EXTERNAL_STICKERS = 1 << 37;
        /// Allows for sending messages in threads.
        ///
        /// Channel types: Text.
        const SEND_MESSAGES_IN_THREADS = 1 << 38;
        /// Allows for using Activities (applications with the `EMBEDDED` flag).
        ///
        /// Channel types: Text, Voice.
        const USE_EMBEDDED_ACTIVITIES = 1 << 39;
        /// Allows for timing out users to prevent them from sending or reacting to messages in chat and threads, and from speaking in voice and stage channels.
        ///
        /// Requires two-factor authentication when used on a guild that has server-wide 2FA enabled.
        const MODERATE_MEMBERS = 1 << 40;
        /// Allows for viewing role subscription insights.
        ///
        /// Requires two-factor authentication when used on a guild that has server-wide 2FA enabled.
        const VIEW_CREATOR_MONETIZATION_ANALYTICS = 1 << 41;
        /// Allows for using soundboard in a voice channel.
        ///
        /// Channel types: Voice.
        const USE_SOUNDBOARD = 1 << 42;
        /// Allows for creating emojis, stickers, and soundboard sounds, and editing and deleting those created by the current user.
        const CREATE_GUILD_EXPRESSIONS = 1 << 43;
        /// Allows for creating scheduled events, and editing and deleting those created by the current user.
        ///
        /// Channel types: Voice, Stage.
        const CREATE_EVENTS = 1 << 44;
        /// Allows the usage of custom soundboard sounds from other servers.
        ///
        /// Channel types: Voice.
        const USE_EXTERNAL_SOUNDS = 1 << 45;
        /// Allows sending voice messages.
        ///
        /// Channel types: Text, Voice, Stage.
        const SEND_VOICE_MESSAGES = 1 << 46;
        /// Allows sending polls.
        ///
        /// Channel types: Text, Voice, Stage.
        const SEND_POLLS = 1 << 49;
        /// Allows user-installed apps to send public responses. When disabled, users will still be allowed to use their apps but the responses will be ephemeral. This only applies to apps not also installed to the server.
        ///
        /// Channel types: Text, Voice, Stage.
        const USE_EXTERNAL_APPS = 1 << 50;
        /// Allows pinning and unpinning messages.
        ///
        /// Channel types: Text.
        const PIN_MESSAGES = 1 << 51;
        /// Allows bypassing slowmode restrictions.
        ///
        /// Channel types: Text, Voice, Stage.
        const BYPASS_SLOWMODE = 1 << 52;
    }
}

impl fmt::Display for Permissions {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.bits())
    }
}

impl FromStr for Permissions {
    type Err = std::num::ParseIntError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse::<u64>().map(Self::from_bits_retain)
    }
}

impl Serialize for Permissions {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Permissions {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum StrOrInt<'a> {
            Str(&'a str),
            String(String),
            Int(u64),
        }

        match StrOrInt::deserialize(deserializer)? {
            StrOrInt::Str(value) => value.parse().map_err(D::Error::custom),
            StrOrInt::String(value) => value.parse().map_err(D::Error::custom),
            StrOrInt::Int(value) => Ok(Self::from_bits_retain(value)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Permissions;

    #[test]
    fn serializes_as_string() {
        let permissions = Permissions::VIEW_CHANNEL | Permissions::SEND_MESSAGES;
        assert_eq!(serde_json::to_string(&permissions).unwrap(), r#""3072""#);
    }

    #[test]
    fn deserializes_from_string_or_number() {
        let from_str: Permissions = serde_json::from_str(r#""3072""#).unwrap();
        let from_int: Permissions = serde_json::from_str("3072").unwrap();
        assert_eq!(
            from_str,
            Permissions::VIEW_CHANNEL | Permissions::SEND_MESSAGES
        );
        assert_eq!(from_str, from_int);
    }

    #[test]
    fn keeps_unknown_bits() {
        let permissions: Permissions = serde_json::from_str(r#""9223372036854775808""#).unwrap();
        assert_eq!(permissions.bits(), 1 << 63);
    }
}
