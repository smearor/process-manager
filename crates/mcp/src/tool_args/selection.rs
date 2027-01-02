//! `Selection` - the `id`/`label`/`instance` target triple the
//! contract setter tools share.

use process_manager_model::InstanceId;
use process_manager_model::Label;
use process_manager_model::ProcessId;

/// The process target plus the contract instance a setter addresses -
/// exactly one of `id`/`label` must be set; `instance = None` selects
/// the canonical contract surface.
#[derive(Debug)]
pub(crate) struct Selection {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// The contract instance the write targets - absent selects the
    /// canonical surface.
    pub instance: Option<InstanceId>,
}
