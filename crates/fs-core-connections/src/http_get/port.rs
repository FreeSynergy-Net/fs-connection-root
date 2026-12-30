//! The port of one GET.
//!
//! Pattern: Port (hexagonal) - the kind calls it, the one HTTP implementation of the system implements it (https only, ONE
//! allow-listed host, the resolved address checked, bounded in bytes and time, the credential leased per call), rows use fakes.
//! The port takes no host, no address and no credential: whoever implements it was composed with them, so a kind can never
//! point a request elsewhere or pick a credential.

use async_trait::async_trait;

use super::{Response, Unreachable};

/// One GET against the API of the host the implementation is composed for.
#[async_trait]
pub trait HttpGet: Send + Sync {
    /// `path` is the part after the host (`/repos/<owner>/<name>/actions/runs?...`), built by the kind from checked values only;
    /// it starts with `/`. `if_none_match` is an entity tag the kind already holds (a `304` costs no rate budget).
    ///
    /// # Errors
    /// [`Unreachable`] with a closed reason when there is no answer; never text of the service, an address or a credential.
    async fn get(&self, path: &str, if_none_match: Option<&str>) -> Result<Response, Unreachable>;
}
