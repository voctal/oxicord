/// Implements `disallow_mentions` and `components_v2` on a message body.
///
/// Use `nullable` when the fields are `Option<Option<T>>`, like in the bodies editing a message.
macro_rules! impl_message_helpers {
    ($body:ident) => {
        impl_message_helpers!(@impl $body, value => Some(value), flags => flags);
    };
    (nullable $body:ident) => {
        impl_message_helpers!(@impl $body, value => Some(Some(value)), flags => flags.flatten());
    };
    // `wrap` turns a value into the type of its field, `unwrap` does the opposite for the flags.
    (@impl $body:ident, $value:ident => $wrap:expr, $flags:ident => $unwrap:expr) => {
        impl $body {
            /// Helper. Equivalents to `.allowed_mentions(RestAllowedMentions::none())`.
            pub fn disallow_mentions(mut self) -> Self {
                let $value = crate::v10::channel::RestAllowedMentions::none();
                self.allowed_mentions = $wrap;
                self
            }

            /// Set the components v2.
            ///
            /// Helper. Equivalents to `.flags(MessageFlags::IS_COMPONENTS_V2).components(...)`,
            /// keeping the other flags.
            pub fn components_v2(
                mut self,
                components: Vec<impl Into<crate::v10::components::ApiComponent>>,
            ) -> Self {
                let $flags = self.flags;
                let $value = $unwrap.unwrap_or(crate::v10::channel::MessageFlags::empty())
                    | crate::v10::channel::MessageFlags::IS_COMPONENTS_V2;
                self.flags = $wrap;
                let $value = components.into_iter().map(Into::into).collect();
                self.components = $wrap;
                self
            }
        }
    };
}

mod generated;

pub mod application;
pub mod audit_log;
pub mod auto_moderation;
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
pub mod lobby;
pub mod oauth2;
pub mod permissions;
pub mod poll;
pub mod role;
pub mod scheduled_event;
pub mod soundboard;
pub mod stage_instance;
pub mod sticker;
pub mod subscription;
pub mod team;
pub mod template;
pub mod user;
pub mod voice;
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
    use rscord_snowflake::{ChannelId, MessageId, UserId};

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
