use std::{fmt, future::Future, time::Duration};

use rscord_api_types::v10::components::ComponentType;
use rscord_snowflake::{ChannelId, GuildId, MessageId, UserId};

use crate::{
    Collect, Collected, Collector, Collectors, Components, HasCustomId, HasMessage,
    entry::{Entry, Filter, Limits},
    scope::{CustomId, Scope},
};

/// The default total time of a collector, which is also how long an interaction can be used.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(15 * 60);

/// The default number of unread items a collector keeps.
pub const DEFAULT_BUFFER: usize = 64;

/// The options shared by every builder.
pub(crate) struct Options<K: Collect> {
    pub collectors: Collectors,
    pub scope: Scope,
    pub filters: Vec<Filter<K::Item>>,
    pub timeout: Option<Duration>,
    pub exclusive: bool,
}

impl<K: Collect> Options<K> {
    pub fn new(collectors: Collectors) -> Self {
        Self {
            collectors,
            scope: Scope::default(),
            filters: Vec::new(),
            timeout: Some(DEFAULT_TIMEOUT),
            exclusive: K::EXCLUSIVE,
        }
    }

    pub fn start(self, idle: Option<Duration>, max: Option<usize>, buffer: usize) -> Collector<K> {
        let limits = Limits {
            timeout: self.timeout,
            idle,
            max,
            buffer,
        };
        Collector::new(
            &self.collectors,
            Entry::new(self.scope, self.filters, self.exclusive, limits),
        )
    }
}

impl<K: Collect> fmt::Debug for Options<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Options")
            .field("scope", &self.scope)
            .field("filters", &self.filters.len())
            .field("timeout", &self.timeout)
            .field("exclusive", &self.exclusive)
            .finish_non_exhaustive()
    }
}

/// The methods shared by [`CollectorBuilder`] and [`AwaitOne`](crate::AwaitOne).
macro_rules! shared_options {
    ($builder:ident) => {
        impl<K: Collect> $builder<K> {
            /// Only collects in this guild.
            ///
            /// The collector ends if the bot leaves the guild.
            pub fn guild(mut self, id: GuildId) -> Self {
                self.options.scope.guild = Some(id);
                self
            }

            /// Only collects in this channel or thread.
            ///
            /// The collector ends if it is deleted.
            pub fn channel(mut self, id: ChannelId) -> Self {
                self.options.scope.channel = Some(id);
                self
            }

            /// Only collects from this user. Call it again to allow another one.
            pub fn user(self, id: UserId) -> Self {
                self.users([id])
            }

            /// Only collects from these users, in addition to the ones already allowed.
            pub fn users(mut self, ids: impl IntoIterator<Item = UserId>) -> Self {
                self.options.scope.users.get_or_insert_default().extend(ids);
                self
            }

            /// Only collects the items accepted by this filter.
            ///
            /// It runs in the event loop, so it must be fast. With several filters, all of
            /// them have to accept the item. The collector ends if one panics.
            pub fn filter(
                mut self,
                filter: impl Fn(&K::Item) -> bool + Send + Sync + 'static,
            ) -> Self {
                self.options.filters.push(Box::new(filter));
                self
            }

            /// Ends the collector after this time, which starts when it is registered.
            ///
            /// The default is [`DEFAULT_TIMEOUT`](crate::DEFAULT_TIMEOUT).
            pub fn timeout(mut self, timeout: Duration) -> Self {
                self.options.timeout = Some(timeout);
                self
            }

            /// Removes the time limit. The collector still ends when it is dropped.
            pub fn no_timeout(mut self) -> Self {
                self.options.timeout = None;
                self
            }

            /// Claims the collected events: no other exclusive collector receives them, and
            /// [`Outcome::is_claimed`](crate::Outcome::is_claimed) is true. The oldest
            /// collector has priority.
            ///
            /// This is the default for interactions, as they can only be answered once.
            pub fn exclusive(mut self) -> Self {
                self.options.exclusive = true;
                self
            }

            /// Receives the events without claiming them, whatever the other collectors do.
            ///
            /// This is the default, except for interactions.
            pub fn shared(mut self) -> Self {
                self.options.exclusive = false;
                self
            }
        }

        impl<K: HasMessage> $builder<K> {
            /// Only collects on this message.
            ///
            /// The collector ends if it is deleted.
            pub fn message(mut self, id: MessageId) -> Self {
                self.options.scope.message = Some(id);
                self
            }
        }

        impl<K: HasCustomId> $builder<K> {
            /// Only collects this custom ID. Call it again to allow another one.
            pub fn custom_id(self, id: impl Into<String>) -> Self {
                self.custom_ids([id])
            }

            /// Only collects these custom IDs, in addition to the ones already allowed.
            pub fn custom_ids(mut self, ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
                self.options
                    .scope
                    .custom_ids
                    .get_or_insert_default()
                    .extend(ids.into_iter().map(|id| CustomId::Exact(id.into())));
                self
            }

            /// Also allows every custom ID that starts with this prefix.
            pub fn custom_id_prefix(mut self, prefix: impl Into<String>) -> Self {
                self.options
                    .scope
                    .custom_ids
                    .get_or_insert_default()
                    .push(CustomId::Prefix(prefix.into()));
                self
            }
        }

        impl $builder<Components> {
            /// Only collects this type of component. Call it again to allow another one.
            pub fn component_type(mut self, kind: ComponentType) -> Self {
                self.options
                    .scope
                    .component_types
                    .get_or_insert_default()
                    .push(kind);
                self
            }
        }

        #[cfg(feature = "gateway")]
        impl $builder<crate::Messages> {
            /// Ignores the messages of bots and webhooks.
            pub fn exclude_bots(self) -> Self {
                self.filter(|event| {
                    event.message.author.bot != Some(true) && event.message.webhook_id.is_none()
                })
            }
        }
    };
}

pub(crate) use shared_options;

/// Configures a [`Collector`], which receives several items.
///
/// Use [`AwaitOne`](crate::AwaitOne) for a single one.
#[derive(Debug)]
#[must_use = "a collector does nothing until it is started"]
pub struct CollectorBuilder<K: Collect> {
    options: Options<K>,
    idle: Option<Duration>,
    max: Option<usize>,
    buffer: usize,
}

shared_options!(CollectorBuilder);

impl<K: Collect> CollectorBuilder<K> {
    pub(crate) fn new(collectors: Collectors) -> Self {
        Self {
            options: Options::new(collectors),
            idle: None,
            max: None,
            buffer: DEFAULT_BUFFER,
        }
    }

    /// Ends the collector when nothing was collected for this time.
    pub fn idle(mut self, idle: Duration) -> Self {
        self.idle = Some(idle);
        self
    }

    /// Ends the collector after this number of items.
    pub fn max(mut self, max: usize) -> Self {
        self.max = Some(max);
        self
    }

    /// Sets how many unread items are kept, at least 1.
    ///
    /// The default is [`DEFAULT_BUFFER`]. When it is full, new items are not collected
    /// (nor claimed) and are counted by [`Collector::dropped`].
    pub fn buffer(mut self, size: usize) -> Self {
        self.buffer = size;
        self
    }

    /// Registers the collector. It receives events from now on.
    pub fn start(self) -> Collector<K> {
        self.options.start(self.idle, self.max, self.buffer)
    }

    /// Registers the collector now, and returns a future that waits for its end.
    ///
    /// Items are buffered until the future is polled, see [`buffer`](Self::buffer).
    pub fn collect_all(self) -> impl Future<Output = Collected<K::Item>> + Send {
        self.start().collect_all()
    }
}
