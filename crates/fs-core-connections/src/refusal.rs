//! The closed answers of a refusal.
//!
//! Pattern: Value Object - a refusal is a CODE from a closed set, never text of the remote service, an address or a reference
//! (they could carry a secret or leak what is not for the caller).

use std::fmt;

/// Why a call or a check did not happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RefusalCode {
    /// This kind does not serve the word (the fail-closed default of every method).
    Unsupported,
    /// The caller has no right to it.
    Forbidden,
    /// The account is not ready (unlinked, paused, penalised, revoked or broken).
    NotReady,
    /// The request or the answer is over its bound in bytes.
    TooLarge,
    /// The time ceiling passed.
    TimedOut,
    /// The address was refused by the egress rules.
    BadAddress,
    /// The remote service did not do it.
    Failed,
}

impl RefusalCode {
    /// The stable text of the code.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unsupported => "unsupported",
            Self::Forbidden => "forbidden",
            Self::NotReady => "not-ready",
            Self::TooLarge => "too-large",
            Self::TimedOut => "timed-out",
            Self::BadAddress => "bad-address",
            Self::Failed => "failed",
        }
    }
}

/// Pattern: Value Object - a refusal; it holds the code and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal(RefusalCode);

impl Refusal {
    /// A refusal with `code`.
    #[must_use]
    pub fn new(code: RefusalCode) -> Self {
        Self(code)
    }

    /// The code.
    #[must_use]
    pub fn code(self) -> RefusalCode {
        self.0
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str(self.0.as_str())
    }
}

impl std::error::Error for Refusal {}
