//! Why one GET has no answer.
//!
//! Pattern: Value Object - a closed reason, never text of the service, an address or a credential (they could carry a secret or
//! leak what is not for the kind).

use std::fmt;

/// Why a GET has no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UnreachableReason {
    /// The name did not resolve, the connection or the TLS handshake failed, or the stream broke.
    Network,
    /// The time ceiling (to connect, or for the whole exchange) passed.
    Timeout,
    /// The body is over the bound (by its announced length or by what came): refused, never cut.
    TooLarge,
    /// A status or a header of the answer (or the entity tag to send) breaks its rule: refused, never guessed.
    BadHeader,
    /// The credential could not be leased for this call; no anonymous call is made instead.
    LeaseRefused,
    /// The host resolved to an address that is not public (private, loopback, link-local, shared, multicast, reserved).
    RefusedAddress,
    /// The path is not a plain absolute path of visible ASCII (no CR, LF, space, `#`, byte outside ASCII).
    BadUrl,
}

impl UnreachableReason {
    /// The stable text of the reason.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Network => "network",
            Self::Timeout => "timeout",
            Self::TooLarge => "too-large",
            Self::BadHeader => "bad-header",
            Self::LeaseRefused => "lease-refused",
            Self::RefusedAddress => "refused-address",
            Self::BadUrl => "bad-url",
        }
    }
}

/// Pattern: Value Object - the host could not be read; it holds the reason and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Unreachable(UnreachableReason);

impl Unreachable {
    /// No answer, because of `reason`.
    #[must_use]
    pub fn new(reason: UnreachableReason) -> Self {
        Self(reason)
    }

    /// The reason.
    #[must_use]
    pub fn reason(self) -> UnreachableReason {
        self.0
    }
}

impl From<UnreachableReason> for Unreachable {
    fn from(reason: UnreachableReason) -> Self {
        Self(reason)
    }
}

impl fmt::Display for Unreachable {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str(self.0.as_str())
    }
}

impl std::error::Error for Unreachable {}
