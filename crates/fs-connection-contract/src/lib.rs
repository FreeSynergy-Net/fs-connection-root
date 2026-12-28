//! The contract of the connections to outside services.
//!
//! Pattern: Template (the `Connection` trait: every method has a fail-closed default) + Port and Adapter (the kinds `fs-connection-*`
//! implement it; the egress door is the port they send through). A kind never sees an address or a credential: it gets a door
//! minted for ONE caller and ONE account, and the door reads the stored record (endpoint, lease) at call time. A credential exists here only as a reference
//! (`LeaseRef`); no method takes or returns a secret.

mod connection;
mod endpoint;
mod names;
mod refusal;
mod status;

pub use connection::{Ability, Answer, Capabilities, Connection, EgressDoor, MAX_BODY, Request};
pub use endpoint::{ENDPOINT_MAX, EndpointProblem, ServiceEndpoint};
pub use names::{AccountId, LeaseRef, NAME_MAX, NameProblem, ServiceKind, WayName};
pub use refusal::{Refusal, RefusalCode};
pub use status::AccountStatus;
