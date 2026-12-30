//! `sidebar` - the contract panel on the right of the process list:
//! one `adw::PreferencesGroup` per `io.smearor.*1` sub-interface
//! (Rotation / Style / Surface / Presentation), each row showing the
//! process's current contract state and pushing setter commands on
//! change.
//!
//! Rows read from `ProcessInfo.config.*` (the desired-state the
//! daemon's contract getters serve) plus `ProcessInfo.rotation` for
//! the live orientation. Edits flow out as `UiCommand`s; a guard
//! flag keeps the populate pass from echoing values back.

mod context;
mod contract_report;
mod groups;
mod panel;
mod populate;
mod report_snapshot;
mod rotation_backend;
mod rows;

pub use panel::Sidebar;
