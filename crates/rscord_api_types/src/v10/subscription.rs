//! Subscription types.

use jiff::Timestamp;
use rscord_macros::{DiscordBuilder, discord_enum, discord_type};
use rscord_snowflake::{EntitlementId, SkuId, SubscriptionId, UserId};

/// A recurring payment of a user for at least one SKU.
///
/// See <https://docs.discord.com/developers/resources/subscription#subscription-object>
#[discord_type]
pub struct ApiSubscription {
    /// ID of the subscription.
    pub id: SubscriptionId,
    /// ID of the user who is subscribed.
    pub user_id: UserId,
    /// List of SKUs subscribed to.
    pub sku_ids: Vec<SkuId>,
    /// List of entitlements granted for this subscription.
    pub entitlement_ids: Vec<EntitlementId>,
    /// List of SKUs that this user will be subscribed to at renewal.
    #[nullable]
    pub renewal_sku_ids: Option<Vec<SkuId>>,
    /// Start of the current subscription period.
    pub current_period_start: Timestamp,
    /// End of the current subscription period.
    pub current_period_end: Timestamp,
    /// Current status of the subscription.
    pub status: SubscriptionStatus,
    /// When the subscription was canceled.
    #[nullable]
    pub canceled_at: Option<Timestamp>,
    /// ISO3166-1 alpha-2 country code of the payment source used to purchase the subscription.
    ///
    /// Missing unless queried with a private OAuth scope.
    pub country: Option<String>,
}

/// The status of an [`ApiSubscription`].
///
/// It should not be used to know if a user has access to a perk, use the entitlements for that.
///
/// See <https://docs.discord.com/developers/resources/subscription#subscription-statuses>
#[discord_enum(u8)]
pub enum SubscriptionStatus {
    /// Subscription is active and scheduled to renew.
    Active = 0,
    /// Subscription is inactive and not being charged.
    Inactive = 1,
    /// Subscription is active but will not renew.
    Ending = 2,
}

/// Query string of [`Route::GetSkuSubscriptions`](crate::v10::routes::Route::GetSkuSubscriptions).
///
/// See <https://docs.discord.com/developers/resources/subscription#query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestGetSkuSubscriptionsQuery {
    /// List subscriptions before this ID.
    pub before: Option<SubscriptionId>,
    /// List subscriptions after this ID.
    pub after: Option<SubscriptionId>,
    /// Number of results to return (1-100), defaults to 50.
    pub limit: Option<u8>,
    /// User ID for which to return subscriptions. Required except for OAuth queries.
    pub user_id: Option<UserId>,
}
