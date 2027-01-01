use super::{Api, Execute, PendingRequest, send};
use rscord_api_types::v10::{
    audit_log::{ApiAuditLog, RestListGuildAuditLogEntriesQuery},
    routes::Route,
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;
use rscord_snowflake::GuildId;

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Get guild audit log.
    ///
    /// `GET /guilds/{guild_id}/audit-logs`
    ///
    /// See: <https://docs.discord.com/developers/resources/audit-log#get-guild-audit-log>
    pub fn list_guild_audit_log_entries(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = ApiAuditLog, Error = RestError>,
        RestListGuildAuditLogEntriesQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::ListGuildAuditLogEntries { guild_id }),
        )
        .accept_query()
    }
}
