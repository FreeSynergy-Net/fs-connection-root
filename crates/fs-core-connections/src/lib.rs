//! The contract of the connections to outside services.
//!
//! Pattern: Template (the `Connection` trait: every method has a fail-closed default) + Port and Adapter (the kinds `fs-connection-*`
//! implement it; the egress door is the port they send through). A kind never sees an address or a credential: it gets a door
//! minted for ONE caller and ONE account, and the door reads the stored record (endpoint, lease) at call time. A credential exists here only as a reference
//! (`LeaseRef`); no method takes or returns a secret.
//!
//! The port `HttpGet` (module `http_get`) is the second way out, for a kind that only reads one allow-listed host: one HTTPS GET
//! whose body streams into a sink under a ceiling per call (`get_into`), answered by `Streamed` (a body, not modified, or moved:
//! never followed) or a closed `Unreachable`; `get_buffered` holds a small body whole. The kind owns no HTTP client, no address and no token; the one
//! implementation (`fs-connection-http`) is composed in.

mod connection;
mod endpoint;
mod http_get;
mod names;
mod refusal;
mod status;

pub use connection::{Ability, Answer, Capabilities, Connection, EgressDoor, MAX_BODY, Request};
pub use endpoint::{ENDPOINT_MAX, EndpointProblem, ServiceEndpoint};
pub use http_get::{
    ASSET_BODY_MAX, AcceptKind, ByteCeiling, ByteCeilingProblem, GET_BODY_MAX, GetOptions, HttpGet,
    MOVED_STATUSES, Outcome, Response, Sink, Stop, Streamed, Unreachable, UnreachableReason,
    check_entity_tag, get_buffered,
};
pub use names::{AccountId, LeaseRef, NAME_MAX, NameProblem, ServiceKind, WayName};
pub use refusal::{Refusal, RefusalCode};
pub use status::AccountStatus;
