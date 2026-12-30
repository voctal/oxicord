use std::{
    collections::BTreeMap,
    fmt,
    sync::{Arc, Mutex, Weak},
};

use rscord_api_types::v10::{gateway::GatewayDispatchEvent, interactions::ApiInteraction};
#[cfg(feature = "gateway")]
use rscord_gateway::{GatewayDispatch, GatewayDispatchData};

use crate::{
    AwaitOne, Collect, CollectorBuilder, Components, EndReason, Event, Interactions, Modals,
    entry::{Slot, lock},
    scope::Target,
};
#[cfg(feature = "gateway")]
use crate::{Messages, Reactions};

/// Creates collectors, and gives them the events.
///
/// Cloning it is cheap, and every clone shares the same collectors. They end with
/// [`EndReason::Closed`] once every clone is dropped.
///
/// Collectors only receive the events given to [`dispatch`](Self::dispatch) or
/// [`interaction`](Self::interaction), so the handlers that wait for a collector must not
/// block the loop that calls them.
#[derive(Clone, Default)]
pub struct Collectors {
    registry: Arc<Registry>,
}

macro_rules! kinds {
    ($($(#[$meta:meta])* $kind:ident: $many:ident, $one:ident, $name:literal;)*) => {
        $(
            $(#[$meta])*
            #[doc = concat!("Collects several ", $name, "s.")]
            pub fn $many(&self) -> CollectorBuilder<$kind> {
                self.event()
            }

            $(#[$meta])*
            #[doc = concat!("Waits for a single ", $name, ".")]
            pub fn $one(&self) -> AwaitOne<$kind> {
                self.await_event()
            }
        )*
    };
}

impl Collectors {
    /// Creates an empty set of collectors.
    pub fn new() -> Self {
        Self::default()
    }

    kinds! {
        Components: components, await_component, "component interaction";
        Modals: modals, await_modal, "modal submission";
        Interactions: interactions, await_interaction, "interaction";
        #[cfg(feature = "gateway")]
        Messages: messages, await_message, "message";
        #[cfg(feature = "gateway")]
        Reactions: reactions, await_reaction, "added or removed reaction";
    }

    /// Collects several items of any [kind](Collect).
    pub fn event<K: Collect>(&self) -> CollectorBuilder<K> {
        CollectorBuilder::new(self.clone())
    }

    /// Waits for a single item of any [kind](Collect).
    pub fn await_event<K: Collect>(&self) -> AwaitOne<K> {
        AwaitOne::new(self.clone())
    }

    /// Gives a gateway event to the collectors. This never waits.
    ///
    /// Call it with every event, in the order they are received. Events hidden by the
    /// `EventFilter` of the gateway, or by missing intents, can't be collected.
    #[cfg(feature = "gateway")]
    pub fn dispatch(&self, dispatch: &GatewayDispatch) -> Outcome {
        self.dispatch_data(dispatch.kind(), dispatch.data())
    }

    /// Like [`dispatch`](Self::dispatch), for payloads that don't come from a `Gateway`.
    #[cfg(feature = "gateway")]
    pub fn dispatch_data(&self, kind: GatewayDispatchEvent, data: &GatewayDispatchData) -> Outcome {
        match data {
            GatewayDispatchData::InteractionCreate(interaction) => self.interaction(interaction),
            data => self.registry.offer(kind, Event::Dispatch(data)),
        }
    }

    /// Gives an interaction to the collectors, for the ones received over HTTP.
    ///
    /// Gateway interactions are already handled by `dispatch`.
    pub fn interaction(&self, interaction: &ApiInteraction) -> Outcome {
        self.registry.offer(
            GatewayDispatchEvent::InteractionCreate,
            Event::Interaction(interaction),
        )
    }

    /// The number of running collectors.
    pub fn active(&self) -> usize {
        lock(&self.registry.slots)
            .entries
            .values()
            .filter(|slot| slot.end_reason().is_none())
            .count()
    }

    /// Ends every collector with [`EndReason::Closed`].
    ///
    /// Collectors can still be created afterwards.
    pub fn close(&self) {
        self.registry.close();
    }

    pub(crate) fn register(&self, slot: Arc<dyn Slot>) -> Registration {
        let mut slots = lock(&self.registry.slots);
        let id = slots.next_id;
        slots.next_id += 1;
        slots.entries.insert(id, Arc::clone(&slot));
        drop(slots);

        Registration {
            registry: Arc::downgrade(&self.registry),
            slot,
            id,
        }
    }
}

impl fmt::Debug for Collectors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Collectors")
            .field("active", &self.active())
            .finish()
    }
}

/// What happened to an event given to the [`Collectors`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[must_use = "a claimed event should not be handled again"]
pub struct Outcome {
    collected: usize,
    claimed: bool,
}

impl Outcome {
    /// Whether an exclusive collector took the event.
    ///
    /// It is responsible for it: an interaction, for example, can only be answered once.
    pub fn is_claimed(self) -> bool {
        self.claimed
    }

    /// How many collectors received the event.
    pub fn collected(self) -> usize {
        self.collected
    }
}

#[derive(Default)]
struct Registry {
    slots: Mutex<Slots>,
}

#[derive(Default)]
struct Slots {
    next_id: u64,
    /// Ordered, so the oldest exclusive collector has priority.
    entries: BTreeMap<u64, Arc<dyn Slot>>,
}

impl Registry {
    /// Filters are user code, which can use the registry again: they must run without its
    /// lock. For the same reason, slots must not be dropped while it is held.
    fn offer(&self, kind: GatewayDispatchEvent, event: Event<'_>) -> Outcome {
        let target = Target::of(event);
        let mut candidates = Vec::new();
        let mut deleted = Vec::new();

        for (&id, slot) in &lock(&self.slots).entries {
            if slot.events().contains(&kind) && slot.scope().matches(&target) {
                candidates.push((id, Arc::clone(slot)));
            }
            if slot.scope().is_deleted_by(event) {
                deleted.push((id, Arc::clone(slot)));
            }
        }

        let mut outcome = Outcome::default();
        for (id, slot) in &candidates {
            if slot.exclusive() && outcome.claimed {
                continue;
            }
            if slot.offer(event) {
                outcome.collected += 1;
                outcome.claimed |= slot.exclusive();
            }
            if slot.end_reason().is_some() {
                self.remove(*id);
            }
        }

        for (id, slot) in &deleted {
            slot.end(EndReason::TargetDeleted);
            self.remove(*id);
        }

        outcome
    }

    fn remove(&self, id: u64) {
        let slot = lock(&self.slots).entries.remove(&id);
        drop(slot);
    }

    fn close(&self) {
        let entries = std::mem::take(&mut lock(&self.slots).entries);
        for slot in entries.values() {
            slot.end(EndReason::Closed);
        }
    }
}

impl Drop for Registry {
    fn drop(&mut self) {
        self.close();
    }
}

/// The link between a collector and the registry.
#[derive(Clone)]
pub(crate) struct Registration {
    registry: Weak<Registry>,
    slot: Arc<dyn Slot>,
    id: u64,
}

impl Registration {
    pub fn end(&self, reason: EndReason) {
        self.slot.end(reason);
        self.unregister();
    }

    pub fn unregister(&self) {
        if let Some(registry) = self.registry.upgrade() {
            registry.remove(self.id);
        }
    }

    pub fn end_reason(&self) -> Option<EndReason> {
        self.slot.end_reason()
    }
}
