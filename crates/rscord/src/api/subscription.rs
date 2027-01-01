use super::{Api, Execute, PendingRequest, send};
use rscord_api_types::v10::{
    routes::Route,
    subscription::{ApiSubscription, RestGetSkuSubscriptionsQuery},
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;
use rscord_snowflake::{SkuId, SubscriptionId};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// List SKU subscriptions.
    ///
    /// `GET /skus/{sku_id}/subscriptions`
    ///
    /// See: <https://docs.discord.com/developers/resources/subscription#list-sku-subscriptions>
    pub fn get_sku_subscriptions(
        &self,
        sku_id: SkuId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiSubscription>, Error = RestError>,
        RestGetSkuSubscriptionsQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::GetSkuSubscriptions { sku_id }),
        )
        .accept_query()
    }

    /// Get SKU subscription.
    ///
    /// `GET /skus/{sku_id}/subscriptions/{subscription_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/subscription#get-sku-subscription>
    pub fn get_sku_subscription(
        &self,
        sku_id: SkuId,
        subscription_id: SubscriptionId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiSubscription, Error = RestError>> {
        send(self.rest.request().get(Route::GetSkuSubscription {
            sku_id,
            subscription_id,
        }))
    }
}
