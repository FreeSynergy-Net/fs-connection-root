//! The ceiling of the body of one call.
//!
//! Pattern: Value Object - checked once: 1 byte to [`ASSET_BODY_MAX`] (64 MiB). The caller picks it per call (an API answer:
//! [`GET_BODY_MAX`], an asset: its size); an implementation refuses a body over it, never cuts one.

/// The most bytes the body of any call may hold (64 MiB).
pub const ASSET_BODY_MAX: u64 = 64 * 1024 * 1024;

/// The ceiling of a buffered GET (1 MiB): [`get_buffered`](crate::get_buffered) holds the whole body in memory.
pub const GET_BODY_MAX: u64 = 1024 * 1024;

/// Why a number is no ceiling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ByteCeilingProblem {
    /// Zero bytes.
    Zero,
    /// More than [`ASSET_BODY_MAX`].
    OverMax,
}

/// Pattern: Value Object - the most bytes the body of one call may hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ByteCeiling(u64);

impl ByteCeiling {
    /// The ceiling of `bytes`.
    ///
    /// # Errors
    /// The number is zero or over [`ASSET_BODY_MAX`].
    pub fn new(bytes: u64) -> Result<Self, ByteCeilingProblem> {
        match bytes {
            0 => Err(ByteCeilingProblem::Zero),
            over if over > ASSET_BODY_MAX => Err(ByteCeilingProblem::OverMax),
            fine => Ok(Self(fine)),
        }
    }

    /// The ceiling of a buffered GET, [`GET_BODY_MAX`].
    #[must_use]
    pub fn buffered() -> Self {
        Self(GET_BODY_MAX)
    }

    /// The bytes.
    #[must_use]
    pub fn bytes(self) -> u64 {
        self.0
    }
}
