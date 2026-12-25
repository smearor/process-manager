//! Variables for `process(id) { sendSignal }` /
//! `processes(label) { sendSignal }`.

use cynic::QueryVariables;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::Signal;

/// Variables for `process(id) { sendSignal(signal:) }`.
#[derive(Debug, Clone, QueryVariables)]
#[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
pub(crate) struct SendSignalIdVariables {
    /// The signal to deliver.
    pub signal: Signal,
    /// The process id.
    pub id: ProcessId,
}

/// Variables for `processes(label) { sendSignal(signal:) }`.
#[derive(Debug, Clone, QueryVariables)]
#[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
pub(crate) struct SendSignalLabelVariables {
    /// The signal to deliver.
    pub signal: Signal,
    /// The label.
    pub label: Label,
}
