/// Why a collector ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum EndReason {
    /// The maximum number of items was collected.
    #[error("the collector reached its limit")]
    Limit,
    /// The total time elapsed.
    #[error("the collector timed out")]
    Timeout,
    /// Nothing was collected for too long.
    #[error("the collector was idle for too long")]
    Idle,
    /// The collector was stopped or dropped.
    #[error("the collector was stopped")]
    Stopped,
    /// The message, channel, thread or guild it was scoped to was deleted.
    #[error("the target of the collector was deleted")]
    TargetDeleted,
    /// A filter (or the extraction of the item) panicked.
    #[error("a filter of the collector panicked")]
    FilterPanicked,
    /// The [`Collectors`](crate::Collectors) were closed or dropped.
    #[error("the collectors were closed")]
    Closed,
}
