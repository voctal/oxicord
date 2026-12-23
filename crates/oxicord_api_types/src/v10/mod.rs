mod generated;

pub mod application;
pub mod channel;
pub mod components;
pub mod embeds;
pub mod emoji;
pub mod entitlement;
#[cfg(feature = "gateway")]
pub mod gateway;
pub mod guild;
pub mod interactions;
pub mod invite;
pub mod oauth2;
pub mod permissions;
pub mod poll;
pub mod role;
pub mod sticker;
pub mod team;
pub mod user;
pub mod webhook;

pub use generated::routes;

use crate::v10::routes::Route;

impl From<Route<'_>> for String {
    fn from(value: Route) -> Self {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::Route;
    use oxicord_snowflake::{ChannelId, MessageId, UserId};

    #[test]
    fn reaction_routes_encode_emoji() {
        let channel_id = ChannelId::new(1);
        let message_id = MessageId::new(2);
        for (emoji_name, encoded) in [("👍", "%F0%9F%91%8D"), ("party:123", "party%3A123")] {
            let routes = [
                (
                    Route::AddMyMessageReaction {
                        channel_id,
                        message_id,
                        emoji_name,
                    },
                    "/@me",
                ),
                (
                    Route::DeleteMyMessageReaction {
                        channel_id,
                        message_id,
                        emoji_name,
                    },
                    "/@me",
                ),
                (
                    Route::DeleteAllMessageReactionsByEmoji {
                        channel_id,
                        message_id,
                        emoji_name,
                    },
                    "",
                ),
                (
                    Route::DeleteUserMessageReaction {
                        channel_id,
                        message_id,
                        emoji_name,
                        user_id: UserId::new(3),
                    },
                    "/3",
                ),
                (
                    Route::ListMessageReactionsByEmoji {
                        channel_id,
                        message_id,
                        emoji_name,
                    },
                    "",
                ),
            ];
            for (route, suffix) in routes {
                assert_eq!(
                    route.to_string(),
                    format!("/channels/1/messages/2/reactions/{encoded}{suffix}")
                );
            }
        }
    }
}
