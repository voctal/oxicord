use crate::{CacheModels, DefaultCacheModels};

mod resource_policy;

pub use resource_policy::ResourcePolicy;

/// Cache resources configuration.
#[derive(Clone, Debug)]
pub struct CacheConfig<M: CacheModels = DefaultCacheModels> {
    guilds: ResourcePolicy<M::Guild>,
    channels: ResourcePolicy<M::Channel>,
    users: ResourcePolicy<M::User>,
    messages: ResourcePolicy<M::Message>,
}

impl<M: CacheModels> CacheConfig<M> {
    /// Creates the default configuration, with all resources enabled.
    pub const fn new() -> Self {
        Self {
            guilds: ResourcePolicy::new(),
            channels: ResourcePolicy::new(),
            users: ResourcePolicy::new().with_capacity(10000),
            messages: ResourcePolicy::new().with_per_channel_capacity(100),
        }
    }

    /// Sets the policy for guilds.
    pub fn with_guilds(mut self, policy: ResourcePolicy<M::Guild>) -> Self {
        self.guilds = policy;
        self
    }

    /// Sets the policy for channels.
    pub fn with_channels(mut self, policy: ResourcePolicy<M::Channel>) -> Self {
        self.channels = policy;
        self
    }

    /// Sets the policy for users.
    pub fn with_users(mut self, policy: ResourcePolicy<M::User>) -> Self {
        self.users = policy;
        self
    }

    /// Sets the policy for messages.
    pub fn with_messages(mut self, policy: ResourcePolicy<M::Message>) -> Self {
        self.messages = policy;
        self
    }

    /// Returns the guild policy.
    pub const fn guilds(&self) -> &ResourcePolicy<M::Guild> {
        &self.guilds
    }

    /// Returns the channel policy.
    pub const fn channels(&self) -> &ResourcePolicy<M::Channel> {
        &self.channels
    }

    /// Returns the user policy.
    pub const fn users(&self) -> &ResourcePolicy<M::User> {
        &self.users
    }

    /// Returns the message policy.
    pub const fn messages(&self) -> &ResourcePolicy<M::Message> {
        &self.messages
    }
}

impl<M: CacheModels> Default for CacheConfig<M> {
    fn default() -> Self {
        Self::new()
    }
}
