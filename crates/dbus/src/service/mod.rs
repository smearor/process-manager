//! D-Bus service - `process_manager_service` holds the object type,
//! `interface` the `#[interface]` wire surface, `signals` the
//! domain-event mapping.

mod interface;
mod process_manager_service;
pub(crate) mod signals;

pub use process_manager_service::ProcessManagerService;
