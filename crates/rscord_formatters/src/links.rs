use rscord_snowflake::{ApplicationId, ChannelId, GuildId, MessageId};

/// Formats a channel link `https://discord.com/channels/{guild_id}/{channel_id}`.
/// Use `guild_id = None` for DM channels (uses `@me`).
pub fn channel_link(guild_id: Option<GuildId>, channel_id: ChannelId) -> String {
    match guild_id {
        Some(guild_id) => format!("https://discord.com/channels/{guild_id}/{channel_id}"),
        None => format!("https://discord.com/channels/@me/{channel_id}"),
    }
}

/// Formats a message link `https://discord.com/channels/{guild_id}/{channel_id}/{message_id}`.
/// Use `guild_id = None` for DM channels (uses `@me`).
pub fn message_link(
    guild_id: Option<GuildId>,
    channel_id: ChannelId,
    message_id: MessageId,
) -> String {
    match guild_id {
        Some(guild_id) => {
            format!("https://discord.com/channels/{guild_id}/{channel_id}/{message_id}")
        }
        None => format!("https://discord.com/channels/@me/{channel_id}/{message_id}"),
    }
}

/// Formats the link of an application in the App Directory
/// `https://discord.com/application-directory/{application_id}`.
pub fn application_directory_link(application_id: ApplicationId) -> String {
    format!("https://discord.com/application-directory/{application_id}")
}

/// Formats the link of the store of an application in the App Directory
/// `https://discord.com/application-directory/{application_id}/store`.
pub fn application_store_link(application_id: ApplicationId) -> String {
    format!("https://discord.com/application-directory/{application_id}/store")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_formatters() {
        assert_eq!(
            channel_link(Some(GuildId::new(123)), ChannelId::new(456)),
            "https://discord.com/channels/123/456"
        );
        assert_eq!(
            channel_link(None, ChannelId::new(123)),
            "https://discord.com/channels/@me/123"
        );
        assert_eq!(
            message_link(
                Some(GuildId::new(123)),
                ChannelId::new(456),
                MessageId::new(789)
            ),
            "https://discord.com/channels/123/456/789"
        );
        assert_eq!(
            message_link(None, ChannelId::new(123), MessageId::new(456)),
            "https://discord.com/channels/@me/123/456"
        );
        assert_eq!(
            application_directory_link(ApplicationId::new(123)),
            "https://discord.com/application-directory/123"
        );
        assert_eq!(
            application_store_link(ApplicationId::new(123)),
            "https://discord.com/application-directory/123/store"
        );
    }
}
