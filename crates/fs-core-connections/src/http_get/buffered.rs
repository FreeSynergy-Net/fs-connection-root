//! A small GET held whole in memory.
//!
//! Pattern: Facade - [`get_buffered`] is [`HttpGet::get_into`] with the ceiling [`GET_BODY_MAX`], JSON and a sink that collects; there is
//! no second port and no second bound. [`Response`] is the head plus the body; `Debug` prints the status and the length only.

use std::fmt;

use super::{
    ByteCeiling, GET_BODY_MAX, GetOptions, HttpGet, Outcome, Stop, Streamed, Unreachable,
    UnreachableReason,
};

/// Pattern: Value Object - the head and the whole body (at most [`GET_BODY_MAX`]) of one GET.
#[derive(Clone, PartialEq, Eq)]
pub struct Response {
    head: Streamed,
    body: Vec<u8>,
}

impl Response {
    /// The answer of `head` with `body`.
    ///
    /// # Errors
    /// `TooLarge`: the body is over [`GET_BODY_MAX`]. `WrongLength`: the body is not `head.length()` bytes.
    pub fn new(head: Streamed, body: Vec<u8>) -> Result<Self, Unreachable> {
        let length = u64::try_from(body.len()).unwrap_or(u64::MAX);
        if length > GET_BODY_MAX {
            return Err(Unreachable::new(UnreachableReason::TooLarge));
        }
        if length != head.length() {
            return Err(Unreachable::new(UnreachableReason::WrongLength));
        }
        Ok(Self { head, body })
    }

    /// The head: status, outcome, length, entity tag, rate headers.
    #[must_use]
    pub fn head(&self) -> &Streamed {
        &self.head
    }

    /// The status code.
    #[must_use]
    pub fn status(&self) -> u16 {
        self.head.status()
    }

    /// The outcome.
    #[must_use]
    pub fn outcome(&self) -> &Outcome {
        self.head.outcome()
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
        write!(to, "Response({}, {} bytes)", self.status(), self.body.len())
    }
}

/// GETs `path` from `port` and holds the body whole (at most [`GET_BODY_MAX`]).
///
/// # Errors
/// What [`HttpGet::get_into`] answers.
pub async fn get_buffered(
    port: &dyn HttpGet,
    path: &str,
    if_none_match: Option<&str>,
) -> Result<Response, Unreachable> {
    let mut body = Vec::new();
    // the sink has its own bound: a body that would pass the ceiling is never held, whatever the port does
    let mut collect = |chunk: &[u8]| {
        let held = u64::try_from(body.len()).unwrap_or(u64::MAX);
        let more = u64::try_from(chunk.len()).unwrap_or(u64::MAX);
        if held.saturating_add(more) > GET_BODY_MAX {
            return Err(Stop::Refused);
        }
        body.extend_from_slice(chunk);
        Ok(())
    };
    let head = port
        .get_into(
            path,
            GetOptions::new(ByteCeiling::buffered()),
            if_none_match,
            &mut collect,
        )
        .await?;
    Response::new(head, body)
}
