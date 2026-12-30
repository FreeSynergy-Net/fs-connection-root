//! What one call answered, without its body.
//!
//! Pattern: Value Object - made once by the implementation of the port from values it parsed strictly, then read by the kind. The
//! outcome is closed: a body (its bytes went to the sink and are counted in `length`), not modified (`304`, no body), or moved
//! (`301`, `302`, `303`, `307`, `308`: the checked `https` location, no body read). A move is never followed by the
//! implementation: the kind judges the location against its own allow list and asks a SECOND implementation pinned to that host.

use super::{Unreachable, UnreachableReason};
use crate::ServiceEndpoint;

/// The longest entity tag in bytes, quotes and weak prefix included.
const ENTITY_TAG_MAX: usize = 512;

/// The statuses of a move.
pub const MOVED_STATUSES: [u16; 5] = [301, 302, 303, 307, 308];

/// The one rule of an entity tag (RFC 9110 8.8.3, without obsolete text): an optional `W/`, then `"`, visible ASCII other than `"`,
/// then `"`; at most 512 bytes. The same rule judges an `ETag` that came and an `If-None-Match` that goes.
///
/// # Errors
/// `BadHeader`: the text breaks the rule.
pub fn check_entity_tag(text: &str) -> Result<(), Unreachable> {
    let opaque = text.strip_prefix("W/").unwrap_or(text);
    let inner = opaque
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'));
    let plain = inner.is_some_and(|inner| {
        inner
            .bytes()
            .all(|b| b == 0x21 || (0x23..=0x7e).contains(&b))
    });
    if plain && text.len() <= ENTITY_TAG_MAX {
        Ok(())
    } else {
        Err(Unreachable::new(UnreachableReason::BadHeader))
    }
}

/// What came instead of, or with, a body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A body (any status but a move and `304`); its bytes went to the sink.
    Body,
    /// `304`: the copy the kind holds is current; no body.
    NotModified,
    /// A move to `location` (an `https` address checked by the one address parser, at most 2 KiB); no body was read.
    Moved {
        /// Where the host says the thing is now.
        location: ServiceEndpoint,
    },
}

/// Pattern: Value Object - the status, the outcome, the counted length and the read headers of one call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Streamed {
    status: u16,
    outcome: Outcome,
    length: u64,
    etag: Option<String>,
    remaining: Option<u32>,
    reset: Option<i64>,
    retry_after: Option<u64>,
}

fn bad_header() -> Unreachable {
    Unreachable::new(UnreachableReason::BadHeader)
}

impl Streamed {
    fn of(status: u16, outcome: Outcome, length: u64) -> Self {
        Self {
            status,
            outcome,
            length,
            etag: None,
            remaining: None,
            reset: None,
            retry_after: None,
        }
    }

    /// A body of `length` bytes with `status`.
    ///
    /// # Errors
    /// `BadHeader`: the status is outside `100..=599`, `304` or a move (they have their own constructors).
    pub fn body(status: u16, length: u64) -> Result<Self, Unreachable> {
        if !(100..=599).contains(&status) || status == 304 || MOVED_STATUSES.contains(&status) {
            return Err(bad_header());
        }
        Ok(Self::of(status, Outcome::Body, length))
    }

    /// `304`, no body.
    #[must_use]
    pub fn not_modified() -> Self {
        Self::of(304, Outcome::NotModified, 0)
    }

    /// A move with `status` to `location`.
    ///
    /// # Errors
    /// `BadHeader`: the status is not one of [`MOVED_STATUSES`].
    pub fn moved(status: u16, location: ServiceEndpoint) -> Result<Self, Unreachable> {
        if !MOVED_STATUSES.contains(&status) {
            return Err(bad_header());
        }
        Ok(Self::of(status, Outcome::Moved { location }, 0))
    }

    /// The same with the entity tag `etag`.
    ///
    /// # Errors
    /// `BadHeader`: the tag breaks [`check_entity_tag`].
    pub fn with_etag(mut self, etag: &str) -> Result<Self, Unreachable> {
        check_entity_tag(etag)?;
        self.etag = Some(etag.to_owned());
        Ok(self)
    }

    /// The same with the requests left in the rate window (`x-ratelimit-remaining`).
    #[must_use]
    pub fn with_remaining(mut self, remaining: u32) -> Self {
        self.remaining = Some(remaining);
        self
    }

    /// The same with the end of the rate window (`x-ratelimit-reset`, seconds since the Unix epoch).
    #[must_use]
    pub fn with_reset(mut self, reset: i64) -> Self {
        self.reset = Some(reset);
        self
    }

    /// The same with the seconds to wait before the next call (`retry-after`).
    #[must_use]
    pub fn with_retry_after(mut self, seconds: u64) -> Self {
        self.retry_after = Some(seconds);
        self
    }

    /// The status code.
    #[must_use]
    pub fn status(&self) -> u16 {
        self.status
    }

    /// The outcome.
    #[must_use]
    pub fn outcome(&self) -> &Outcome {
        &self.outcome
    }

    /// The bytes of the body that went to the sink (0 for `304` and a move).
    #[must_use]
    pub fn length(&self) -> u64 {
        self.length
    }

    /// The entity tag (`ETag`), when one came.
    #[must_use]
    pub fn etag(&self) -> Option<&str> {
        self.etag.as_deref()
    }

    /// The requests left in the rate window, when the host said.
    #[must_use]
    pub fn remaining(&self) -> Option<u32> {
        self.remaining
    }

    /// The end of the rate window (seconds since the Unix epoch), when the host said.
    #[must_use]
    pub fn reset(&self) -> Option<i64> {
        self.reset
    }

    /// The seconds to wait before the next call, when the host said.
    #[must_use]
    pub fn retry_after(&self) -> Option<u64> {
        self.retry_after
    }
}
