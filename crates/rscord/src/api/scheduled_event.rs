use super::{Api, Execute, PendingRequest, send};
use rscord_api_types::v10::{
    routes::Route,
    scheduled_event::{
        ApiGuildScheduledEvent, ApiGuildScheduledEventException, ApiGuildScheduledEventUser,
        RestCountGuildScheduledEventUsersQuery, RestCountGuildScheduledEventUsersResponse,
        RestCreateGuildScheduledEventBody, RestCreateGuildScheduledEventExceptionBody,
        RestGetGuildScheduledEventQuery, RestListGuildScheduledEventExceptionUsersQuery,
        RestListGuildScheduledEventUsersQuery, RestListGuildScheduledEventsQuery,
        RestUpdateGuildScheduledEventBody, RestUpdateGuildScheduledEventExceptionBody,
    },
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;
use rscord_snowflake::{GuildId, ScheduledEventExceptionId, ScheduledEventId};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// List scheduled events of a guild.
    ///
    /// `GET /guilds/{guild_id}/scheduled-events`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild-scheduled-event#list-scheduled-events-for-guild>
    pub fn list_guild_scheduled_events(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiGuildScheduledEvent>, Error = RestError>,
        RestListGuildScheduledEventsQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::ListGuildScheduledEvents { guild_id }),
        )
        .accept_query()
    }

    /// Get guild scheduled event.
    ///
    /// `GET /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild-scheduled-event#get-guild-scheduled-event>
    pub fn get_guild_scheduled_event(
        &self,
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = ApiGuildScheduledEvent, Error = RestError>,
        RestGetGuildScheduledEventQuery,
    > {
        send(self.rest.request().get(Route::GetGuildScheduledEvent {
            guild_id,
            guild_scheduled_event_id,
        }))
        .accept_query()
    }

    /// Create guild scheduled event.
    ///
    /// `POST /guilds/{guild_id}/scheduled-events`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild-scheduled-event#create-guild-scheduled-event>
    pub fn create_guild_scheduled_event(
        &self,
        guild_id: GuildId,
        body: RestCreateGuildScheduledEventBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGuildScheduledEvent, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .post(Route::CreateGuildScheduledEvent { guild_id })
                .json(&body),
        )
    }

    /// Modify guild scheduled event.
    ///
    /// `PATCH /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild-scheduled-event#modify-guild-scheduled-event>
    pub fn update_guild_scheduled_event(
        &self,
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
        body: RestUpdateGuildScheduledEventBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGuildScheduledEvent, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .patch(Route::UpdateGuildScheduledEvent {
                    guild_id,
                    guild_scheduled_event_id,
                })
                .json(&body),
        )
    }

    /// Delete guild scheduled event.
    ///
    /// `DELETE /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild-scheduled-event#delete-guild-scheduled-event>
    pub fn delete_guild_scheduled_event(
        &self,
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .delete(Route::DeleteGuildScheduledEvent {
                    guild_id,
                    guild_scheduled_event_id,
                }),
        )
    }

    /// Get guild scheduled event users.
    ///
    /// `GET /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/users`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild-scheduled-event#get-guild-scheduled-event-users>
    pub fn list_guild_scheduled_event_users(
        &self,
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiGuildScheduledEventUser>, Error = RestError>,
        RestListGuildScheduledEventUsersQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::ListGuildScheduledEventUsers {
                    guild_id,
                    guild_scheduled_event_id,
                }),
        )
        .accept_query()
    }

    /// Count the users subscribed to a guild scheduled event.
    /// Not documented by Discord, so it may change at any time.
    ///
    /// `GET /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/users/counts`
    pub fn count_guild_scheduled_event_users(
        &self,
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestCountGuildScheduledEventUsersResponse, Error = RestError>,
        RestCountGuildScheduledEventUsersQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::CountGuildScheduledEventUsers {
                    guild_id,
                    guild_scheduled_event_id,
                }),
        )
        .accept_query()
    }

    /// Change or cancel a single occurrence of a recurring event.
    /// Not documented by Discord, so it may change at any time.
    ///
    /// `POST /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/exceptions`
    pub fn create_guild_scheduled_event_exception(
        &self,
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
        body: RestCreateGuildScheduledEventExceptionBody,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = ApiGuildScheduledEventException, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .post(Route::CreateGuildScheduledEventException {
                    guild_id,
                    guild_scheduled_event_id,
                })
                .json(&body),
        )
    }

    /// Modify the exception of a recurring event.
    /// Not documented by Discord, so it may change at any time.
    ///
    /// `PATCH /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/exceptions/{exception_id}`
    pub fn update_guild_scheduled_event_exception(
        &self,
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
        exception_id: ScheduledEventExceptionId,
        body: RestUpdateGuildScheduledEventExceptionBody,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = ApiGuildScheduledEventException, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .patch(Route::UpdateGuildScheduledEventException {
                    guild_id,
                    guild_scheduled_event_id,
                    exception_id,
                })
                .json(&body),
        )
    }

    /// Delete the exception of a recurring event.
    /// Not documented by Discord, so it may change at any time.
    ///
    /// `DELETE /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/exceptions/{exception_id}`
    pub fn delete_guild_scheduled_event_exception(
        &self,
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
        exception_id: ScheduledEventExceptionId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .delete(Route::DeleteGuildScheduledEventException {
                    guild_id,
                    guild_scheduled_event_id,
                    exception_id,
                }),
        )
    }

    /// Get the users subscribed to a single occurrence of a recurring event.
    /// Not documented by Discord, so it may change at any time.
    ///
    /// `GET /guilds/{guild_id}/scheduled-events/{guild_scheduled_event_id}/{guild_scheduled_event_exception_id}/users`
    pub fn list_guild_scheduled_event_exception_users(
        &self,
        guild_id: GuildId,
        guild_scheduled_event_id: ScheduledEventId,
        guild_scheduled_event_exception_id: ScheduledEventExceptionId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiGuildScheduledEventUser>, Error = RestError>,
        RestListGuildScheduledEventExceptionUsersQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::ListGuildScheduledEventExceptionUsers {
                    guild_id,
                    guild_scheduled_event_id,
                    guild_scheduled_event_exception_id,
                }),
        )
        .accept_query()
    }
}
