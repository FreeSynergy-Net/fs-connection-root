//! One bounded HTTPS GET against the one host a kind is allowed to read: the port, its answer and its closed failure.
//!
//! A kind (`fs-git-host-github`) builds the path from checked values and asks; the one HTTP implementation of the system
//! (`fs-connection-http`) answers. The kind owns no HTTP client, no address and no token. The body streams into a sink under a
//! ceiling per call; `get_buffered` holds a small body whole.

mod buffered;
mod ceiling;
mod options;
mod port;
mod streamed;
mod unreachable;

pub use buffered::{Response, get_buffered};
pub use ceiling::{ASSET_BODY_MAX, ByteCeiling, ByteCeilingProblem, GET_BODY_MAX};
pub use options::{AcceptKind, GetOptions};
pub use port::{HttpGet, Sink, Stop};
pub use streamed::{MOVED_STATUSES, Outcome, Streamed, check_entity_tag};
pub use unreachable::{Unreachable, UnreachableReason};
