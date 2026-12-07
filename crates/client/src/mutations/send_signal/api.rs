//! `send_signal()` method of [`ProcessManagerClient`].

use process_manager_model::Signal;

use crate::ClientError;
use crate::ProcessManagerClient;
use crate::ProcessSelector;
use crate::mutations::send_signal::query::SendSignalMutation;
use crate::mutations::send_signal::variables::SendSignalVariables;

impl ProcessManagerClient {
    /// Delivers `signal` to the selected process(es); emits a
    /// `SIGNAL_SENT` event per process (`sendSignal` mutation).
    pub async fn send_signal(&self, selector: &ProcessSelector, signal: Signal) -> Result<bool, ClientError> {
        self.call_mutation::<SendSignalMutation, _, _>(
            "sendSignal",
            SendSignalVariables {
                signal,
                id: selector.id,
                label: selector.label.clone(),
            },
        )
        .await
    }
}
