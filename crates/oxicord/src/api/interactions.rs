use oxicord_api_types::v10::{interactions::RestCreateInteractionResponseBody, routes::Route};
use oxicord_cache::{CacheBackend, CacheModels};
use oxicord_rest::RestError;
use oxicord_snowflake::InteractionId;

use super::Api;

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Sends the initial callback response for an interaction.
    pub async fn create_interaction_response(
        &self,
        interaction_id: InteractionId,
        interaction_token: &str,
        body: RestCreateInteractionResponseBody,
    ) -> Result<(), RestError> {
        self.rest
            .post(
                Route::CreateInteractionResponse {
                    interaction_id,
                    interaction_token,
                },
                &body,
            )
            .await
    }
}
