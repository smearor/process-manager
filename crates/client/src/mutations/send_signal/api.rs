//! `send_signal()` method of [`ProcessManagerClient`].

use process_manager_model::Label;
use process_manager_model::Signal;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::ProcessSelector;
use crate::mutations::send_signal::query::SendSignalMutation;
use crate::mutations::send_signal::query::SendSignalProcessesMutation;
use crate::mutations::send_signal::query::SendSignalReply;
use crate::mutations::send_signal::variables::SendSignalIdVariables;
use crate::mutations::send_signal::variables::SendSignalLabelVariables;

impl ProcessManagerClient {
    /// Delivers `signal` to the selected process(es); emits a
    /// `SIGNAL_SENT` event per process (`process(id) { sendSignal }` /
    /// `processes(label) { sendSignal }`).
    pub async fn send_signal(&self, selector: &ProcessSelector, signal: Signal) -> Result<bool, ClientError> {
        match selector.id {
            Some(id) if selector.label.is_none() => {
                let reply: SendSignalReply = self
                    .call_mutation::<SendSignalMutation, _, _>("process", SendSignalIdVariables { signal, id })
                    .await?;
                Ok(reply.send_signal)
            }
            _ => {
                let label = selector.label.clone().unwrap_or_else(|| Label::new(""));
                let replies: Vec<SendSignalReply> = self
                    .call_mutation::<SendSignalProcessesMutation, _, _>("processes", SendSignalLabelVariables { signal, label })
                    .await?;
                Ok(replies.iter().all(|reply| reply.send_signal))
            }
        }
    }
}
