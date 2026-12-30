//! One bounded HTTPS GET against the one host a kind is allowed to read: the port, its answer and its closed failure.
//!
//! A kind (`fs-git-host-github`) builds the path from checked values and asks; the one HTTP implementation of the system
//! (`fs-connection-http`) answers. The kind owns no HTTP client, no address and no token.

mod port;
mod response;
mod unreachable;

pub use port::HttpGet;
pub use response::{GET_BODY_MAX, Response, check_entity_tag};
pub use unreachable::{Unreachable, UnreachableReason};
