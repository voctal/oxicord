use super::{Api, Execute, PendingRequest, send};
use rscord_api_types::v10::{
    auto_moderation::{
        ApiAutoModerationRule, RestCreateAutoModerationRuleBody, RestUpdateAutoModerationRuleBody,
    },
    routes::Route,
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;
use rscord_snowflake::{AutoModerationRuleId, GuildId};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// List auto moderation rules.
    ///
    /// `GET /guilds/{guild_id}/auto-moderation/rules`
    ///
    /// See: <https://docs.discord.com/developers/resources/auto-moderation#list-auto-moderation-rules-for-guild>
    pub fn list_auto_moderation_rules(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiAutoModerationRule>, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .get(Route::ListAutoModerationRules { guild_id }),
        )
    }

    /// Get auto moderation rule.
    ///
    /// `GET /guilds/{guild_id}/auto-moderation/rules/{rule_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/auto-moderation#get-auto-moderation-rule>
    pub fn get_auto_moderation_rule(
        &self,
        guild_id: GuildId,
        rule_id: AutoModerationRuleId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiAutoModerationRule, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .get(Route::GetAutoModerationRule { guild_id, rule_id }),
        )
    }

    /// Create auto moderation rule.
    ///
    /// `POST /guilds/{guild_id}/auto-moderation/rules`
    ///
    /// See: <https://docs.discord.com/developers/resources/auto-moderation#create-auto-moderation-rule>
    pub fn create_auto_moderation_rule(
        &self,
        guild_id: GuildId,
        body: RestCreateAutoModerationRuleBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiAutoModerationRule, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .post(Route::CreateAutoModerationRule { guild_id })
                .json(&body),
        )
    }

    /// Modify auto moderation rule.
    ///
    /// `PATCH /guilds/{guild_id}/auto-moderation/rules/{rule_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/auto-moderation#modify-auto-moderation-rule>
    pub fn update_auto_moderation_rule(
        &self,
        guild_id: GuildId,
        rule_id: AutoModerationRuleId,
        body: RestUpdateAutoModerationRuleBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiAutoModerationRule, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .patch(Route::UpdateAutoModerationRule { guild_id, rule_id })
                .json(&body),
        )
    }

    /// Delete auto moderation rule.
    ///
    /// `DELETE /guilds/{guild_id}/auto-moderation/rules/{rule_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/auto-moderation#delete-auto-moderation-rule>
    pub fn delete_auto_moderation_rule(
        &self,
        guild_id: GuildId,
        rule_id: AutoModerationRuleId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .delete(Route::DeleteAutoModerationRule { guild_id, rule_id }),
        )
    }
}
