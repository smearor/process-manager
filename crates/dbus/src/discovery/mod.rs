//! Child-service discovery - watches the session bus for
//! `io.smearor.*` endpoints served by managed processes and maintains
//! the `ProcessId` → [`ChildServices`] map used for the `capabilities`
//! overlay and later for property forwarding.
//!
//! Matching is PID-based (`GetConnectionUnixProcessID` against the
//! engine snapshot), so no cooperation from the child is needed; the
//! `IO_SMEAROR_PROCESS_ID` env injected at spawn covers `forked`
//! children whose owner PID no longer matches.

mod child_services;
mod contract_endpoint;
mod owner;
mod service_map;
mod watch;

pub use child_services::ChildServices;
pub use contract_endpoint::ContractEndpoint;
pub(crate) use owner::Owner;
pub use service_map::ServiceMap;
pub use watch::Discovery;
