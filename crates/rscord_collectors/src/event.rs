use rscord_api_types::v10::interactions::ApiInteraction;
#[cfg(feature = "gateway")]
use rscord_gateway::GatewayDispatchData;

/// An event offered to the collectors.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Event<'a> {
    /// An interaction, received from the gateway or over HTTP.
    ///
    /// `INTERACTION_CREATE` dispatches always use this variant, never `Dispatch`.
    Interaction(&'a ApiInteraction),
    /// Any other gateway dispatch.
    #[cfg(feature = "gateway")]
    Dispatch(&'a GatewayDispatchData),
}
