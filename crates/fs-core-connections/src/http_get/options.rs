//! What one call asks besides its path.
//!
//! Pattern: Value Object - the ceiling of the body, the kind of answer asked for and the length the caller knows. The kind of answer
//! is a CLOSED list: the implementation maps each to its exact `Accept` header, so a caller never writes header text.

use super::ByteCeiling;

/// The kind of answer a call asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AcceptKind {
    /// The API's own JSON (the `Accept` value the implementation was composed with).
    #[default]
    Json,
    /// The raw bytes of an asset (`application/octet-stream`); an API answers it with a move to where the bytes are.
    OctetStream,
}

/// Pattern: Value Object - the options of one call: a ceiling, [`AcceptKind::Json`] and no expected length unless said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GetOptions {
    ceiling: ByteCeiling,
    accept: AcceptKind,
    expected_len: Option<u64>,
}

impl GetOptions {
    /// The options with `ceiling`, asking for JSON, no expected length.
    #[must_use]
    pub fn new(ceiling: ByteCeiling) -> Self {
        Self {
            ceiling,
            accept: AcceptKind::Json,
            expected_len: None,
        }
    }

    /// The same asking for `accept`.
    #[must_use]
    pub fn with_accept(mut self, accept: AcceptKind) -> Self {
        self.accept = accept;
        self
    }

    /// The same with the length the caller knows.
    #[must_use]
    pub fn with_expected_len(mut self, length: u64) -> Self {
        self.expected_len = Some(length);
        self
    }

    /// The ceiling of the body.
    #[must_use]
    pub fn ceiling(&self) -> ByteCeiling {
        self.ceiling
    }

    /// The kind of answer asked for.
    #[must_use]
    pub fn accept(&self) -> AcceptKind {
        self.accept
    }

    /// The length the caller knows, when it knows one.
    #[must_use]
    pub fn expected_len(&self) -> Option<u64> {
        self.expected_len
    }
}
