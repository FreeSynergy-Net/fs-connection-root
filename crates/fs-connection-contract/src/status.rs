//! The status of an account.
//!
//! Pattern: Value Object - a closed set. A kind READS a status (`check` answers one); it is written only by the module's own words
//! (checks and penalties), never by a caller, and this crate offers no way to set one on an account.

/// Where an account stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AccountStatus {
    /// Created but not linked to the outside account yet.
    Unlinked,
    /// Usable.
    Ready,
    /// Paused by the holder.
    Paused,
    /// Held back by the service's limits until a later time (seconds since the Unix epoch).
    Penalised {
        /// The time it ends.
        until: u64,
    },
    /// The lease or the account was revoked.
    Revoked,
    /// The last check failed.
    Broken,
}

impl AccountStatus {
    /// Whether a call may go out.
    #[must_use]
    pub fn ready(self) -> bool {
        matches!(self, Self::Ready)
    }
}
