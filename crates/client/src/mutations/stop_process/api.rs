//! `stop_process()` method of [`ProcessManagerClient`].

use process_manager_model::Label;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::ProcessSelector;
use crate::mutations::stop_process::query::StopProcessMutation;
use crate::mutations::stop_process::query::StopProcessesMutation;
use crate::mutations::stop_process::query::StopReply;
use crate::selector::LabelVariables;
use crate::selector::ProcessIdVariables;

impl ProcessManagerClient {
    /// Stops the selected process(es) - signals, waits, escalates
    /// (`process(id) { stop }` / `processes(label) { stop }`).
    pub async fn stop_process(&self, selector: &ProcessSelector) -> Result<bool, ClientError> {
        match selector.id {
            Some(id) if selector.label.is_none() => {
                let reply: StopReply = self.call_mutation::<StopProcessMutation, _, _>("process", ProcessIdVariables { id }).await?;
                Ok(reply.stop)
            }
            _ => {
                let label = selector.label.clone().unwrap_or_else(|| Label::new(""));
                let replies: Vec<StopReply> = self.call_mutation::<StopProcessesMutation, _, _>("processes", LabelVariables { label }).await?;
                Ok(replies.iter().all(|reply| reply.stop))
            }
        }
    }
}
