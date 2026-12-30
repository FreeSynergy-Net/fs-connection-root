//! The port of one GET whose body streams into a sink.
//!
//! Pattern: Port (hexagonal) - the kind calls it, the one HTTP implementation of the system implements it (https only, ONE
//! allow-listed host, the resolved address checked, the ceiling per call, a deadline and a minimum speed, the credential leased per
//! call), rows use fakes. The port takes no host, no address and no credential: whoever implements it was composed with them, so
//! a kind can never point a request elsewhere or pick a credential. A move is an answer ([`Outcome::Moved`](super::Outcome)), never
//! followed.

use async_trait::async_trait;

use super::{GetOptions, Streamed, Unreachable};

/// The sink said stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The sink refuses more bytes (a hash already differs, a file cannot be written): the call ends with `stopped`.
    Refused,
}

/// Where the bytes of a body go, chunk by chunk, in order. It is synchronous and never sees more than one chunk at a time.
pub type Sink<'a> = dyn FnMut(&[u8]) -> Result<(), Stop> + Send + 'a;

/// One GET against the API of the host the implementation is composed for.
#[async_trait]
pub trait HttpGet: Send + Sync {
    /// Streams the body of `path` into `sink`. `path` is the part after the host (`/repos/<owner>/<name>/actions/runs?...`),
    /// built by the kind from checked values only; it starts with `/`. `options` hold the ceiling of this call, the kind of answer
    /// asked for (a closed list the implementation maps to its exact `Accept` header) and the length the kind knows, when it knows
    /// one; `if_none_match` is an entity tag the kind already holds (a `304` costs no rate budget).
    ///
    /// The bytes already given to the sink are NOT a result: only `Ok` says the body came whole. A caller that hashes or writes
    /// keeps the bytes aside and trusts them only after `Ok` (and its own hash check).
    ///
    /// # Errors
    /// [`Unreachable`] with a closed reason; never text of the service, an address or a credential. `too-large` (over
    /// the ceiling, by the expected or the announced length before a byte is read, or at the first byte over it), `wrong-length`
    /// (shorter or longer than the expected or the announced length), `stopped` (the sink said stop), `deadline`, `too-slow`.
    async fn get_into(
        &self,
        path: &str,
        options: GetOptions,
        if_none_match: Option<&str>,
        sink: &mut Sink<'_>,
    ) -> Result<Streamed, Unreachable>;
}
