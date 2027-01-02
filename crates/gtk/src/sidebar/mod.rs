//! `sidebar` - the contract panel on the right of the process list:
//! one `adw::PreferencesGroup` per `io.smearor.*1` sub-interface
//! (Rotation / Style / Surface / Presentation), each row showing the
//! process's current contract state and pushing setter commands on
//! change.
//!
//! Rows read from a `ContractView` - canonical `ProcessInfo.*` /
//! `config.*` fields, or an instance's `info.instances[i]` +
//! `config.instances[i]` join - rebuilt by `apply` per pass. Edits
//! flow out as `UiCommand`s; a guard flag keeps the populate pass
//! from echoing values back.

mod context;
mod contract_report;
mod contract_view;
mod groups;
mod instance_section;
mod panel;
mod populate;
mod report_snapshot;
mod rotation_backend;
mod rows;

pub use panel::Sidebar;
