//! `SendSignalVariables` - the variables for `sendSignal`.

use cynic::QueryVariables;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::Signal;

/// Variables for `sendSignal(signal:, id:, label:)`.
#[derive(Debug, Clone, QueryVariables)]
#[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
pub(crate) struct SendSignalVariables {
    /// The signal to deliver.
    pub signal: Signal,
    /// Select by process id.
    pub id: Option<ProcessId>,
    /// Select by label.
    pub label: Option<Label>,
}
