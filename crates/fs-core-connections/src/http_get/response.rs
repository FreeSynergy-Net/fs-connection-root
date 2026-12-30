//! What one GET answered.
//!
//! Pattern: Value Object - made once by the implementation of the port from values it parsed strictly, then read by the kind. The
//! body is bounded by [`GET_BODY_MAX`] (refused, never cut) and never holds the credential; `Debug` prints the status and the length
//! of the body only.

use std::fmt;

use super::{Unreachable, UnreachableReason};

/// The most bytes the body of one GET answer may hold (1 MiB). An implementation may bound lower, never higher.
pub const GET_BODY_MAX: usize = 1024 * 1024;

/// The longest entity tag in bytes, quotes and weak prefix included.
const ENTITY_TAG_MAX: usize = 512;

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

/// Pattern: Value Object - the status, the read headers and the bounded body of one GET.
#[derive(Clone, PartialEq, Eq)]
pub struct Response {
    status: u16,
    etag: Option<String>,
    remaining: Option<u32>,
    reset: Option<i64>,
    retry_after: Option<u64>,
    body: Vec<u8>,
}

impl Response {
    /// The answer with `status` and `body`, no header read yet. A redirect (`3xx`) is an answer like any other: it is never followed.
    ///
    /// # Errors
    /// `BadHeader`: the status is outside `100..=599`. `TooLarge`: the body is longer than [`GET_BODY_MAX`].
    pub fn new(status: u16, body: Vec<u8>) -> Result<Self, Unreachable> {
        if !(100..=599).contains(&status) {
            return Err(Unreachable::new(UnreachableReason::BadHeader));
        }
        if body.len() > GET_BODY_MAX {
            return Err(Unreachable::new(UnreachableReason::TooLarge));
        }
        Ok(Self {
            status,
            etag: None,
            remaining: None,
            reset: None,
            retry_after: None,
            body,
        })
    }

    /// The same answer with the entity tag `etag`.
    ///
    /// # Errors
    /// `BadHeader`: the tag breaks [`check_entity_tag`].
    pub fn with_etag(mut self, etag: &str) -> Result<Self, Unreachable> {
        check_entity_tag(etag)?;
        self.etag = Some(etag.to_owned());
        Ok(self)
    }

    /// The same answer with the requests left in the rate window (`x-ratelimit-remaining`).
    #[must_use]
    pub fn with_remaining(mut self, remaining: u32) -> Self {
        self.remaining = Some(remaining);
        self
    }

    /// The same answer with the end of the rate window (`x-ratelimit-reset`, seconds since the Unix epoch).
    #[must_use]
    pub fn with_reset(mut self, reset: i64) -> Self {
        self.reset = Some(reset);
        self
    }

    /// The same answer with the seconds to wait before the next call (`retry-after`).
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

    /// The body.
    #[must_use]
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// The body, taken.
    #[must_use]
    pub fn into_body(self) -> Vec<u8> {
        self.body
    }
}

impl fmt::Debug for Response {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "Response({}, {} bytes)", self.status, self.body.len())
    }
}
