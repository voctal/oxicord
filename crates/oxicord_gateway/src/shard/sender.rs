use oxicord_api_types::v10::gateway::GatewayCommand;
use tokio::sync::mpsc;

use crate::{GatewayError, MAX_PAYLOAD_SIZE};

/// Sends commands to a shard, such as presence updates or guild member requests.
///
/// Commands are queued until the shard has an active session and the rate limit
/// of the connection (120 commands per minute) allows them.
#[derive(Clone, Debug)]
pub struct ShardSender {
    tx: mpsc::Sender<String>,
}

impl ShardSender {
    pub(crate) fn new(tx: mpsc::Sender<String>) -> Self {
        Self { tx }
    }

    /// Queues a command, waiting if the queue is full.
    pub async fn send<C: GatewayCommand>(&self, command: &C) -> Result<(), GatewayError> {
        let payload = checked_payload(command)?;
        self.tx
            .send(payload)
            .await
            .map_err(|_| GatewayError::SenderClosed)
    }

    /// Queues a command, failing instead of waiting if the queue is full.
    pub fn try_send<C: GatewayCommand>(&self, command: &C) -> Result<(), GatewayError> {
        let payload = checked_payload(command)?;
        self.tx.try_send(payload).map_err(|e| match e {
            mpsc::error::TrySendError::Full(_) => GatewayError::CommandQueueFull,
            mpsc::error::TrySendError::Closed(_) => GatewayError::SenderClosed,
        })
    }

    /// Whether the shard stopped, so commands can't be sent anymore.
    pub fn is_closed(&self) -> bool {
        self.tx.is_closed()
    }
}

/// Discord closes the connection when a payload is too large, so it is refused here.
fn checked_payload<C: GatewayCommand>(command: &C) -> Result<String, GatewayError> {
    let payload = command.to_payload()?;
    if payload.len() > MAX_PAYLOAD_SIZE {
        return Err(GatewayError::PayloadTooLarge { len: payload.len() });
    }
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use oxicord_api_types::v10::gateway::{
        GatewayActivity, GatewayPresenceStatus, GatewayUpdatePresence,
    };

    use super::*;

    #[tokio::test]
    async fn queues_serialized_commands() {
        let (tx, mut rx) = mpsc::channel(4);
        let sender = ShardSender::new(tx);

        let presence = GatewayUpdatePresence::new(GatewayPresenceStatus::Online);
        sender.send(&presence).await.unwrap();

        assert_eq!(rx.recv().await.unwrap(), presence.to_payload().unwrap());
    }

    #[tokio::test]
    async fn refuses_oversized_payloads() {
        let (tx, _rx) = mpsc::channel(4);
        let sender = ShardSender::new(tx);

        let presence = GatewayUpdatePresence::new(GatewayPresenceStatus::Online)
            .with_activity(GatewayActivity::playing("x".repeat(MAX_PAYLOAD_SIZE)));

        assert!(matches!(
            sender.send(&presence).await,
            Err(GatewayError::PayloadTooLarge { .. })
        ));
    }

    #[tokio::test]
    async fn reports_a_stopped_shard() {
        let (tx, rx) = mpsc::channel(1);
        let sender = ShardSender::new(tx);
        drop(rx);

        let presence = GatewayUpdatePresence::new(GatewayPresenceStatus::Online);
        assert!(sender.is_closed());
        assert!(matches!(
            sender.send(&presence).await,
            Err(GatewayError::SenderClosed)
        ));
        assert!(matches!(
            sender.try_send(&presence),
            Err(GatewayError::SenderClosed)
        ));
    }
}
