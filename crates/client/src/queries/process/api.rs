//! `process*()` methods of [`ProcessManagerClient`].

use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::ProcessInfo;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::ProcessSelector;
use crate::queries::process::query::ProcessByLabelQuery;
use crate::queries::process::query::ProcessQuery;
use crate::selector::LabelFilterVariables;
use crate::selector::ProcessIdVariables;
use crate::wire::ProcessWire;

impl ProcessManagerClient {
    /// Processes matching `id` or `label` - a label can match several
    /// processes (`process`/`processes` queries).
    pub async fn process(&self, selector: &ProcessSelector) -> Result<Vec<ProcessInfo>, ClientError> {
        match selector.id {
            Some(id) if selector.label.is_none() => {
                let process: Option<ProcessWire> = self.call_query::<ProcessQuery, _, _>("process", ProcessIdVariables { id }).await?;
                Ok(process.into_iter().map(ProcessInfo::from).collect())
            }
            _ => {
                let wires: Vec<ProcessWire> = self
                    .call_query::<ProcessByLabelQuery, _, _>("processes", LabelFilterVariables { label: selector.label.clone() })
                    .await?;
                Ok(wires.into_iter().map(ProcessInfo::from).collect())
            }
        }
    }

    /// The single process with this id - `None` when it does not
    /// exist.
    pub async fn process_by_id(&self, id: ProcessId) -> Result<Option<ProcessInfo>, ClientError> {
        Ok(self.process(&ProcessSelector::id(id)).await?.into_iter().next())
    }

    /// Every process running under this label.
    pub async fn processes_by_label(&self, label: &Label) -> Result<Vec<ProcessInfo>, ClientError> {
        self.process(&ProcessSelector::label(label)).await
    }
}
