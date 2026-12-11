use std::fmt;

use oxicord_snowflake::GuildId;

/// Identifies a shard: `number` out of `total` shards.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShardId {
    number: u32,
    total: u32,
}

impl ShardId {
    /// # Panics
    ///
    /// Panics if `total` is `0` or `number` is not lower than `total`.
    pub const fn new(number: u32, total: u32) -> Self {
        assert!(total > 0, "the total number of shards must be positive");
        assert!(
            number < total,
            "the shard number must be lower than the total"
        );

        Self { number, total }
    }

    /// The shard that receives the events of a guild.
    ///
    /// # Panics
    ///
    /// Panics if `total` is `0`.
    pub const fn for_guild(guild_id: GuildId, total: u32) -> Self {
        Self::new(((guild_id.get() >> 22) % total as u64) as u32, total)
    }

    pub const fn number(self) -> u32 {
        self.number
    }

    pub const fn total(self) -> u32 {
        self.total
    }

    /// The identify bucket of this shard, see [`IdentifyRequest::bucket`](crate::IdentifyRequest::bucket).
    pub const fn bucket(self, max_concurrency: u32) -> u32 {
        self.number % max_concurrency
    }
}

impl fmt::Display for ShardId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.number, self.total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guild_routing_matches_the_documented_formula() {
        let guild = GuildId::new(197038439483310086);
        assert_eq!(
            ShardId::for_guild(guild, 3).number(),
            ((197038439483310086u64 >> 22) % 3) as u32
        );
    }

    #[test]
    fn buckets() {
        assert_eq!(ShardId::new(17, 32).bucket(16), 1);
        assert_eq!(ShardId::new(5, 32).bucket(1), 0);
    }

    #[test]
    #[should_panic]
    fn number_must_be_lower_than_total() {
        ShardId::new(2, 2);
    }
}
