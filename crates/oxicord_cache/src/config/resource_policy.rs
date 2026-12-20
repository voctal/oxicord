use std::{fmt, sync::Arc, time::Duration};

type ModelFilter<T> = Arc<dyn Fn(&T) -> bool + Send + Sync>;

/// A cached resource policy. Enablement, filtering, and retention settings.
pub struct ResourcePolicy<T = ()> {
    enabled: bool,
    ttl: Option<Duration>,
    capacity: Option<usize>,
    per_channel_capacity: Option<usize>,
    filter: Option<ModelFilter<T>>,
}

impl<T> ResourcePolicy<T> {
    /// Creates an enabled policy without expiration or capacity limits.
    pub const fn new() -> Self {
        Self {
            enabled: true,
            ttl: None,
            capacity: None,
            per_channel_capacity: None,
            filter: None,
        }
    }

    /// Enables or disables this resource kind.
    pub const fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Sets a time-to-live for values inserted under this policy.
    pub const fn with_ttl(mut self, ttl: Duration) -> Self {
        self.ttl = Some(ttl);
        self
    }

    /// Sets the maximum total number of entries retained under this policy.
    ///
    /// The in-memory backend evicts the oldest inserted entries first.
    pub const fn with_capacity(mut self, capacity: usize) -> Self {
        self.capacity = Some(capacity);
        self
    }

    /// Sets a maximum number of messages retained per channel.
    ///
    /// This setting is used only by the message resource policy.
    pub const fn with_per_channel_capacity(mut self, capacity: usize) -> Self {
        self.per_channel_capacity = Some(capacity);
        self
    }

    /// Sets a predicate that decides whether an incoming model is cached.
    ///
    /// If a later insert fails the filter, any existing entry with the same
    /// ID is removed.
    pub fn with_filter<F>(mut self, filter: F) -> Self
    where
        F: Fn(&T) -> bool + Send + Sync + 'static,
    {
        self.filter = Some(Arc::new(filter));
        self
    }

    /// Returns whether this resource kind is enabled.
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// Returns the configured time-to-live.
    pub const fn ttl(&self) -> Option<Duration> {
        self.ttl
    }

    /// Returns the configured maximum total entry count.
    pub const fn capacity(&self) -> Option<usize> {
        self.capacity
    }

    /// Returns the configured per-channel message count.
    pub const fn per_channel_capacity(&self) -> Option<usize> {
        self.per_channel_capacity
    }

    pub(crate) fn accepts(&self, value: &T) -> bool {
        if !self.enabled {
            return false;
        }

        match &self.filter {
            Some(filter) => filter(value),
            None => true,
        }
    }
}

impl<T> Clone for ResourcePolicy<T> {
    fn clone(&self) -> Self {
        Self {
            enabled: self.enabled,
            ttl: self.ttl,
            capacity: self.capacity,
            per_channel_capacity: self.per_channel_capacity,
            filter: self.filter.clone(),
        }
    }
}

impl<T> Default for ResourcePolicy<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> fmt::Debug for ResourcePolicy<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ResourcePolicy")
            .field("enabled", &self.enabled)
            .field("ttl", &self.ttl)
            .field("capacity", &self.capacity)
            .field("per_channel_capacity", &self.per_channel_capacity)
            .field("has_filter", &self.filter.is_some())
            .finish()
    }
}
