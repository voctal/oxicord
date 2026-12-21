//! Role types.

use std::collections::HashMap;

use oxicord_macros::{DiscordBuilder, discord_bitflags, discord_type};
use oxicord_snowflake::{AnyId, IntegrationId, RoleId, UserId};

use crate::v10::permissions::Permissions;

/// A role of a guild, a set of permissions attached to a group of users.
///
/// Roles without colors (`colors.primary_color == 0`) do not count towards the final computed color in the user list.
///
/// See <https://docs.discord.com/developers/topics/permissions#role-object-role-structure>
#[discord_type]
pub struct ApiRole {
    /// Role id.
    pub id: RoleId,
    /// Role name.
    pub name: String,
    /// The role's colors.
    pub colors: ApiRoleColors,
    /// If this role is pinned in the user listing.
    pub hoist: bool,
    /// Role [icon hash](https://docs.discord.com/developers/reference#image-formatting).
    pub icon: Option<String>,
    /// Role unicode emoji.
    pub unicode_emoji: Option<String>,
    /// Position of this role (roles with the same position are sorted by id).
    pub position: i32,
    /// Permission bit set.
    pub permissions: Permissions,
    /// Whether this role is managed by an integration.
    pub managed: bool,
    /// Whether this role is mentionable.
    pub mentionable: bool,
    /// The tags this role has.
    pub tags: Option<ApiRoleTags>,
    /// [Role flags](https://docs.discord.com/developers/topics/permissions#role-object-role-flags) combined as a [bitfield](https://en.wikipedia.org/wiki/Bit_field).
    pub flags: RoleFlags,
}

/// A role with only some of its fields, like the roles of an invite.
///
/// See <https://docs.discord.com/developers/topics/permissions#role-object-role-structure>
#[discord_type]
pub struct ApiPartialRole {
    /// Role id.
    pub id: RoleId,
    /// Role name.
    pub name: Option<String>,
    /// Position of this role (roles with the same position are sorted by id).
    pub position: Option<i32>,
    /// The role's colors.
    pub colors: Option<ApiRoleColors>,
    /// Role [icon hash](https://docs.discord.com/developers/reference#image-formatting).
    pub icon: Option<String>,
    /// Role unicode emoji.
    pub unicode_emoji: Option<String>,
}

/// The tags of a role.
///
/// The keys `premium_subscriber`, `available_for_purchase` and `guild_connections` are `null` when
/// present, and missing otherwise: they are `bool`s here, `true` if the key is present.
///
/// See <https://docs.discord.com/developers/topics/permissions#role-object-role-tags-structure>
#[discord_type]
pub struct ApiRoleTags {
    /// The id of the bot this role belongs to.
    pub bot_id: Option<UserId>,
    /// The id of the integration this role belongs to.
    pub integration_id: Option<IntegrationId>,
    /// Whether this is the guild's Booster role.
    #[serde(
        default,
        with = "crate::serde_utils::present_null",
        skip_serializing_if = "crate::serde_utils::is_false"
    )]
    pub premium_subscriber: bool,
    /// The id of this role's subscription sku and listing.
    pub subscription_listing_id: Option<AnyId>,
    /// Whether this role is available for purchase.
    #[serde(
        default,
        with = "crate::serde_utils::present_null",
        skip_serializing_if = "crate::serde_utils::is_false"
    )]
    pub available_for_purchase: bool,
    /// Whether this role is a guild's linked role.
    #[serde(
        default,
        with = "crate::serde_utils::present_null",
        skip_serializing_if = "crate::serde_utils::is_false"
    )]
    pub guild_connections: bool,
}

/// The colors of a role.
///
/// This object will always be filled with `primary_color` being the role's `color`. Other fields can only be set to a non-null value if the guild has the `ENHANCED_ROLE_COLORS` [guild feature](https://docs.discord.com/developers/resources/guild#guild-object-guild-features).
///
/// The default colors are `primary_color = 0`, `secondary_color = None` and `tertiary_color = None`.
///
/// See <https://docs.discord.com/developers/topics/permissions#role-object-role-colors-object>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiRoleColors {
    /// The primary color for the role.
    pub primary_color: u32,
    /// The secondary color for the role, this will make the role a gradient between the other provided colors.
    #[nullable]
    pub secondary_color: Option<u32>,
    /// The tertiary color for the role, this will turn the gradient into a holographic style.
    ///
    /// When sending `tertiary_color` the API enforces the role color to be a holographic style with values of `primary_color = 11127295`, `secondary_color = 16759788`, and `tertiary_color = 16761760`.
    #[nullable]
    pub tertiary_color: Option<u32>,
}

discord_bitflags! {
    /// Flags of a role.
    ///
    /// See <https://docs.discord.com/developers/topics/permissions#role-object-role-flags>
    pub struct RoleFlags: u64 {
        /// Role can be selected by members in an [onboarding](https://docs.discord.com/developers/resources/guild#guild-onboarding-object) prompt.
        const IN_PROMPT = 1 << 0;
    }
}

/// Response of [`Route::GuildRoleMemberCounts`](crate::v10::routes::Route::GuildRoleMemberCounts).
///
/// The number of members of each role, the `@everyone` role is not included.
///
/// See <https://docs.discord.com/developers/resources/guild#get-guild-role-member-counts>
pub type RestGuildRoleMemberCountsResponse = HashMap<RoleId, u32>;

#[cfg(test)]
mod tests {
    use super::ApiRoleTags;

    #[test]
    fn null_tags_are_true_when_present() {
        let tags: ApiRoleTags =
            serde_json::from_str(r#"{"premium_subscriber":null,"bot_id":"1"}"#).unwrap();
        assert!(tags.premium_subscriber);
        assert!(!tags.available_for_purchase);
        assert!(!tags.guild_connections);
        assert_eq!(
            serde_json::to_string(&tags).unwrap(),
            r#"{"bot_id":"1","premium_subscriber":null}"#
        );
    }
}
