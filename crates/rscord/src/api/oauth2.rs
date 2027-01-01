use super::{Api, Execute, PendingRequest, send};
use rscord_api_types::v10::{
    application::ApiApplication,
    oauth2::{
        RestGetMyOauth2AuthorizationResponse, RestGetOpenidConnectUserinfoResponse,
        RestGetPublicKeysResponse,
    },
    routes::Route,
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Get current bot application information.
    ///
    /// `GET /oauth2/applications/@me`
    ///
    /// See: <https://docs.discord.com/developers/topics/oauth2#get-current-bot-application-information>
    pub fn get_my_oauth2_application(
        &self,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiApplication, Error = RestError>> {
        send(self.rest.request().get(Route::GetMyOauth2Application))
    }

    /// Get current authorization information. Requires a `Bearer` token.
    ///
    /// `GET /oauth2/@me`
    ///
    /// See: <https://docs.discord.com/developers/topics/oauth2#get-current-authorization-information>
    pub fn get_my_oauth2_authorization(
        &self,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestGetMyOauth2AuthorizationResponse, Error = RestError>,
    > {
        send(self.rest.request().get(Route::GetMyOauth2Authorization))
    }

    /// Get the public keys verifying the OpenID Connect tokens.
    ///
    /// `GET /oauth2/keys`
    ///
    /// See: <https://docs.discord.com/developers/topics/oauth2#openid-connect>
    pub fn get_public_keys(
        &self,
    ) -> PendingRequest<'_, impl Execute<'_, Output = RestGetPublicKeysResponse, Error = RestError>>
    {
        send(self.rest.request().get(Route::GetPublicKeys))
    }

    /// Get the OpenID Connect information of the user. Requires a `Bearer` token.
    ///
    /// `GET /oauth2/userinfo`
    ///
    /// See: <https://docs.discord.com/developers/topics/oauth2#openid-connect>
    pub fn get_openid_connect_userinfo(
        &self,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestGetOpenidConnectUserinfoResponse, Error = RestError>,
    > {
        send(self.rest.request().get(Route::GetOpenidConnectUserinfo))
    }
}
