use oxicord_api_types::v10::gateway::GatewayDispatchEvent;
use serde::Deserialize;
use serde_json::value::RawValue;

/// An event yielded by a [`Shard`](crate::Shard).
#[derive(Debug)]
#[non_exhaustive]
pub enum GatewayEvent {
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
}
