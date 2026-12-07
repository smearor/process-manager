//! `ProcessSelector` - the `id`/`label` choice shared by the `process`
//! query and the `stopProcess`/`restartProcess`/`sendSignal`
//! mutations. It doubles as the cynic `QueryVariables` carrier for all
//! four operations.

use cynic::QueryVariables;
use process_manager_model::Label;
use process_manager_model::ProcessId;

/// Selects one process by id or a group by label - the schema demands
/// exactly one of the two.
#[derive(Debug, Clone, QueryVariables)]
#[cynic(schema_module = "process_manager_model::schema", rename_all = "camelCase")]
pub struct ProcessSelector {
    /// Select by process id - matches at most one process.
    pub id: Option<ProcessId>,
    /// Select by label - can match several processes.
    pub label: Option<Label>,
}

impl ProcessSelector {
    /// Selects exactly the process with this id.
    pub fn id(id: ProcessId) -> Self {
        Self { id: Some(id), label: None }
    }

    /// Selects every process running under this label.
    pub fn label(label: &Label) -> Self {
        Self {
            id: None,
            label: Some(label.clone()),
        }
    }
}
