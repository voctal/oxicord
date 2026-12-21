//! Entitlement types, for monetized applications.

use jiff::Timestamp;
use oxicord_macros::{DiscordBuilder, discord_enum, discord_type};
use oxicord_snowflake::{AnyId, ApplicationId, EntitlementId, GuildId, SkuId, UserId};

/// An entitlement, which represents that a user or guild has access to a premium offering in an application.
///
/// See <https://docs.discord.com/developers/resources/entitlement#entitlement-object-entitlement-structure>
#[discord_type]
pub struct ApiEntitlement {
    /// ID of the entitlement.
    pub id: EntitlementId,
    /// ID of the SKU.
    pub sku_id: SkuId,
    /// ID of the parent application.
    pub application_id: ApplicationId,
    /// ID of the user that is granted access to the entitlement's SKU.
    pub user_id: Option<UserId>,
    /// [Type of entitlement](https://docs.discord.com/developers/resources/entitlement#entitlement-object-entitlement-types).
    #[serde(rename = "type")]
    pub kind: EntitlementType,
    /// Entitlement was deleted.
    pub deleted: bool,
    /// Start date at which the entitlement is valid.
    #[nullable]
    pub starts_at: Option<Timestamp>,
    /// Date at which the entitlement is no longer valid.
    #[nullable]
    pub ends_at: Option<Timestamp>,
    /// ID of the guild that is granted access to the entitlement's SKU.
    pub guild_id: Option<GuildId>,
    /// For consumable items, whether or not the entitlement has been consumed.
    pub consumed: Option<bool>,
}

/// How an entitlement was obtained.
///
/// See <https://docs.discord.com/developers/resources/entitlement#entitlement-object-entitlement-types>
#[discord_enum(u8)]
pub enum EntitlementType {
    /// Entitlement was purchased by user.
    Purchase = 1,
    /// Entitlement for Discord Nitro subscription.
    PremiumSubscription = 2,
    /// Entitlement was gifted by developer.
    DeveloperGift = 3,
    /// Entitlement was purchased by a dev in application test mode.
    TestModePurchase = 4,
    /// Entitlement was granted when the SKU was free.
    FreePurchase = 5,
    /// Entitlement was gifted by another user.
    UserGift = 6,
    /// Entitlement was claimed by user for free as a Nitro Subscriber.
    PremiumPurchase = 7,
    /// Entitlement was purchased as an app subscription.
    ApplicationSubscription = 8,
}

/// Query string of [`Route::GetEntitlements`](crate::v10::routes::Route::GetEntitlements).
///
/// See <https://docs.discord.com/developers/resources/entitlement#list-entitlements-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestGetEntitlementsQuery {
    /// User ID to look up entitlements for.
    pub user_id: Option<UserId>,
    /// Optional list of SKU IDs to check entitlements for.
    pub sku_ids: Option<Vec<SkuId>>,
    /// Retrieve entitlements before this entitlement ID.
    pub before: Option<EntitlementId>,
    /// Retrieve entitlements after this entitlement ID.
    pub after: Option<EntitlementId>,
    /// Number of entitlements to return, 1-100.
    ///
    /// Defaults to `100`.
    pub limit: Option<u8>,
    /// Guild ID to look up entitlements for.
    pub guild_id: Option<GuildId>,
    /// Whether or not ended entitlements should be omitted.
    ///
    /// Defaults to `false`, ended entitlements are included by default.
    pub exclude_ended: Option<bool>,
    /// Whether or not deleted entitlements should be omitted.
    ///
    /// Defaults to `true`, deleted entitlements are not included by default.
    pub exclude_deleted: Option<bool>,
}

/// Body of [`Route::CreateEntitlement`](crate::v10::routes::Route::CreateEntitlement), to create a test entitlement.
///
/// See <https://docs.discord.com/developers/resources/entitlement#create-test-entitlement-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateEntitlementBody {
    /// ID of the SKU to grant the entitlement to.
    pub sku_id: SkuId,
    /// ID of the guild or user to grant the entitlement to.
    pub owner_id: AnyId,
    /// `1` for a guild subscription, `2` for a user subscription.
    pub owner_type: EntitlementOwnerType,
}

/// Who owns a test entitlement.
///
/// See <https://docs.discord.com/developers/resources/entitlement#create-test-entitlement-json-params>
#[discord_enum(u8)]
pub enum EntitlementOwnerType {
    /// A guild subscription.
    Guild = 1,
    /// A user subscription.
    User = 2,
}
