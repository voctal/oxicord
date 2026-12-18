use oxicord_api_types::v10::gateway::{
    GatewayDispatchEvent, GatewayGuildCreate, GatewayMessageCreate, GatewayRateLimitedDispatchData,
    GatewayReadyDispatchData,
};
use serde::Deserialize;
use serde_json::value::RawValue;

/// An event yielded by a [`Shard`](crate::Shard), before dispatch payload decoding.
#[derive(Debug)]
#[non_exhaustive]
pub enum RawGatewayEvent {
    /// The websocket is open, the shard is waiting for the `Hello`.
    Connected,
    /// The shard's gateway session became ready after `READY` or `RESUMED`.
    ///
    /// `resumed` is true when the existing session was resumed.
    /// This lifecycle event is emitted regardless of the dispatch event filter.
    Ready { resumed: bool },
    /// The connection was lost, the shard reconnects on the next poll.
    ///
    /// `code` is the close code of the connection when there was one, and
    /// `will_resume` whether the session is kept to be resumed.
    Disconnected {
        code: Option<u16>,
        will_resume: bool,
    },
    /// An event sent by Discord.
    Dispatch(Dispatch),
}

/// A dispatch event sent by Discord.
///
/// The payload is kept as raw JSON, so it is only deserialized, and into the
/// type you want, if you need it.
#[derive(Debug)]
pub struct Dispatch {
    kind: GatewayDispatchEvent,
    /// Name is not kept if kind.name() already has it.
    name: Option<Box<str>>,
    sequence: u64,
    data: Box<RawValue>,
}

impl Dispatch {
    pub(crate) fn new(name: &str, sequence: u64, data: Box<RawValue>) -> Self {
        let kind = GatewayDispatchEvent::from_name(name);
        let name = (kind == GatewayDispatchEvent::Unknown).then(|| name.into());

        Self {
            kind,
            name,
            sequence,
            data,
        }
    }

    pub fn kind(&self) -> GatewayDispatchEvent {
        self.kind
    }

    /// The name of the event, including the ones unknown to this version of the crate.
    pub fn name(&self) -> &str {
        self.name.as_deref().unwrap_or(self.kind.name())
    }

    /// The sequence number of the event.
    pub fn sequence(&self) -> u64 {
        self.sequence
    }

    /// The raw JSON of the event data.
    pub fn raw(&self) -> &RawValue {
        &self.data
    }

    pub fn into_raw(self) -> Box<RawValue> {
        self.data
    }

    /// Deserializes the event data. Borrowing types (`&str`, `Cow<str>`) work too.
    pub fn decode<'a, T: Deserialize<'a>>(&'a self) -> serde_json::Result<T> {
        serde_json::from_str(self.data.get())
    }
}

/// An event yielded by a [`Gateway`](crate::Gateway), with known dispatch payloads decoded.
#[derive(Debug)]
#[non_exhaustive]
pub enum GatewayEvent {
    /// The websocket is open, the shard is waiting for the `Hello`.
    Connected,
    /// The shard's gateway session became ready after `READY` or `RESUMED`.
    ///
    /// `resumed` is true when the existing session was resumed.
    Ready { resumed: bool },
    /// The connection was lost, the shard reconnects on the next poll.
    Disconnected {
        code: Option<u16>,
        will_resume: bool,
    },
    /// A Discord dispatch event.
    Dispatch(GatewayDispatch),
}

/// A dispatch event, with its event name and sequence number.
#[derive(Debug)]
pub struct GatewayDispatch {
    kind: GatewayDispatchEvent,
    sequence: u64,
    data: GatewayDispatchData,
}

impl GatewayDispatch {
    pub fn kind(&self) -> GatewayDispatchEvent {
        self.kind
    }

    /// The event name, including names unknown to this version of the crate.
    pub fn name(&self) -> &str {
        match &self.data {
            GatewayDispatchData::Raw(dispatch) => dispatch.name(),
            _ => self.kind.name(),
        }
    }

    pub fn sequence(&self) -> u64 {
        self.sequence
    }

    pub fn data(&self) -> &GatewayDispatchData {
        &self.data
    }
}

/// A typed dispatch payload, or the original raw dispatch when no type is available.
#[derive(Debug)]
#[non_exhaustive]
pub enum GatewayDispatchData {
    Ready(Box<GatewayReadyDispatchData>),
    RateLimited(GatewayRateLimitedDispatchData),
    GuildCreate(Box<GatewayGuildCreate>),
    MessageCreate(Box<GatewayMessageCreate>),
    Raw(Dispatch),
}

impl RawGatewayEvent {
    pub(crate) fn into_typed(self) -> serde_json::Result<GatewayEvent> {
        match self {
            Self::Connected => Ok(GatewayEvent::Connected),
            Self::Ready { resumed } => Ok(GatewayEvent::Ready { resumed }),
            Self::Disconnected { code, will_resume } => {
                Ok(GatewayEvent::Disconnected { code, will_resume })
            }
            Self::Dispatch(dispatch) => {
                let kind = dispatch.kind();
                let sequence = dispatch.sequence();
                let data = match kind {
                    GatewayDispatchEvent::Ready => GatewayDispatchData::Ready(dispatch.decode()?),
                    GatewayDispatchEvent::RateLimited => {
                        GatewayDispatchData::RateLimited(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildCreate => {
                        GatewayDispatchData::GuildCreate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::MessageCreate => {
                        GatewayDispatchData::MessageCreate(dispatch.decode()?)
                    }
                    _ => GatewayDispatchData::Raw(dispatch),
                };
                Ok(GatewayEvent::Dispatch(GatewayDispatch {
                    kind,
                    sequence,
                    data,
                }))
            }
        }
    }
}

// One bit per event, `Unknown` included.
const _: () = assert!(GatewayDispatchEvent::Unknown.index() < 128);

/// The set of dispatch events a shard yields.
///
/// The other events are dropped before their data is copied, which is a
/// cheap way to ignore the unused ones.
///
/// `READY` and `RESUMED` are always handled by the shard, whether they are
/// part of the set or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventFilter(u128);

impl EventFilter {
    /// Every event, including the unknown ones.
    pub const ALL: Self = Self(u128::MAX);

    pub const NONE: Self = Self(0);

    /// Exactly these events.
    pub const fn of(events: &[GatewayDispatchEvent]) -> Self {
        let mut bits = 0;
        let mut i = 0;
        while i < events.len() {
            bits |= 1 << events[i].index();
            i += 1;
        }
        Self(bits)
    }

    pub const fn contains(self, event: GatewayDispatchEvent) -> bool {
        self.0 & (1 << event.index()) != 0
    }

    pub const fn with(self, event: GatewayDispatchEvent) -> Self {
        Self(self.0 | (1 << event.index()))
    }

    pub const fn without(self, event: GatewayDispatchEvent) -> Self {
        Self(self.0 & !(1 << event.index()))
    }
}

impl Default for EventFilter {
    fn default() -> Self {
        Self::ALL
    }
}

impl FromIterator<GatewayDispatchEvent> for EventFilter {
    fn from_iter<I: IntoIterator<Item = GatewayDispatchEvent>>(events: I) -> Self {
        events
            .into_iter()
            .fold(Self::NONE, |filter, event| filter.with(event))
    }
}

#[cfg(test)]
mod tests {
    use GatewayDispatchEvent::*;

    use super::*;

    #[test]
    fn filter_membership() {
        let filter = EventFilter::of(&[MessageCreate, Ready]);

        assert!(filter.contains(MessageCreate));
        assert!(!filter.contains(TypingStart));
        assert!(!filter.contains(Unknown));
        assert!(filter.with(TypingStart).contains(TypingStart));
        assert!(!filter.without(Ready).contains(Ready));
        assert!(EventFilter::ALL.contains(Unknown));
        assert!(!EventFilter::NONE.contains(Ready));
    }

    #[test]
    fn filter_from_iterator() {
        let filter: EventFilter = [GuildCreate, GuildDelete].into_iter().collect();
        assert_eq!(filter, EventFilter::of(&[GuildCreate, GuildDelete]));
    }

    #[test]
    fn dispatch_keeps_the_name_of_unknown_events() {
        let data = RawValue::from_string("{}".into()).unwrap();

        let known = Dispatch::new("MESSAGE_CREATE", 3, data.clone());
        assert_eq!(known.kind(), MessageCreate);
        assert_eq!(known.name(), "MESSAGE_CREATE");

        let unknown = Dispatch::new("BRAND_NEW_EVENT", 4, data);
        assert_eq!(unknown.kind(), Unknown);
        assert_eq!(unknown.name(), "BRAND_NEW_EVENT");
        assert_eq!(unknown.sequence(), 4);
    }

    #[test]
    fn dispatch_decodes_borrowed_data() {
        #[derive(Deserialize)]
        struct Content<'a> {
            content: &'a str,
        }

        let data = RawValue::from_string(r#"{"content":"hi"}"#.into()).unwrap();
        let dispatch = Dispatch::new("MESSAGE_CREATE", 1, data);

        assert_eq!(dispatch.decode::<Content<'_>>().unwrap().content, "hi");
    }

    #[test]
    fn typed_dispatch_decodes_message_create_without_a_type_parameter() {
        let data = RawValue::from_string(
            r#"{
                "id":"2",
                "channel_id":"3",
                "author":{"id":"1","username":"bot","discriminator":"0","global_name":null,"avatar":null},
                "content":"hello",
                "timestamp":"2026-01-01T00:00:00Z",
                "edited_timestamp":null,
                "tts":false,
                "mention_everyone":false,
                "mentions":[],
                "mention_roles":[],
                "attachments":[],
                "embeds":[],
                "pinned":false,
                "type":0,
                "guild_id":"5",
                "channel_type":0
            }"#
            .into(),
        )
        .unwrap();
        let raw = RawGatewayEvent::Dispatch(Dispatch::new("MESSAGE_CREATE", 7, data));

        let GatewayEvent::Dispatch(dispatch) = raw.into_typed().unwrap() else {
            panic!("expected a dispatch");
        };
        assert_eq!(dispatch.kind(), GatewayDispatchEvent::MessageCreate);
        assert_eq!(dispatch.name(), "MESSAGE_CREATE");
        assert_eq!(dispatch.sequence(), 7);
        assert!(matches!(
            dispatch.data(),
            GatewayDispatchData::MessageCreate(message) if message.message.content == "hello"
        ));
    }

    #[test]
    fn typed_dispatch_preserves_unmodeled_payloads() {
        let data = RawValue::from_string(r#"{"value":1}"#.into()).unwrap();
        let raw = RawGatewayEvent::Dispatch(Dispatch::new("SOMETHING_NEW", 8, data));

        let GatewayEvent::Dispatch(dispatch) = raw.into_typed().unwrap() else {
            panic!("expected a dispatch");
        };
        assert_eq!(dispatch.kind(), GatewayDispatchEvent::Unknown);
        assert_eq!(dispatch.name(), "SOMETHING_NEW");
        assert_eq!(dispatch.sequence(), 8);
        assert!(matches!(
            dispatch.data(),
            GatewayDispatchData::Raw(raw) if raw.raw().get() == r#"{"value":1}"#
        ));
    }
}
