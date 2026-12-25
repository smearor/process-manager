//! `restart_process()` method of [`ProcessManagerClient`].

use process_manager_model::Label;
use process_manager_model::ProcessId;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::ProcessSelector;
use crate::mutations::restart_process::query::RestartProcessMutation;
use crate::mutations::restart_process::query::RestartProcessesMutation;
use crate::mutations::restart_process::query::RestartReply;
use crate::selector::LabelVariables;
use crate::selector::ProcessIdVariables;

impl ProcessManagerClient {
    /// Restarts the selected process(es), returning the new
    /// [`ProcessId`]s (`process(id) { restart }` /
    /// `processes(label) { restart }`).
    pub async fn restart_process(&self, selector: &ProcessSelector) -> Result<Vec<ProcessId>, ClientError> {
        match selector.id {
            Some(id) if selector.label.is_none() => {
                let reply: RestartReply = self.call_mutation::<RestartProcessMutation, _, _>("process", ProcessIdVariables { id }).await?;
                Ok(vec![reply.restart])
            }
            _ => {
                let label = selector.label.clone().unwrap_or_else(|| Label::new(""));
                let replies: Vec<RestartReply> = self
                    .call_mutation::<RestartProcessesMutation, _, _>("processes", LabelVariables { label })
                    .await?;
                Ok(replies.into_iter().map(|reply| reply.restart).collect())
            }
        }
    }
}
