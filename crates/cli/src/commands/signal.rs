//! `signal` - deliver a signal to the selected process(es); prints
//! the boolean result and exits nonzero when nothing was signaled.

use process_manager_client::ClientError;
use process_manager_client::ProcessManagerClient;

use crate::args::SignalArgs;
use crate::out;

/// Delivers `args.signal` to the selected process(es).
pub async fn run(client: &ProcessManagerClient, args: &SignalArgs, json: bool) -> Result<(), ClientError> {
    let selector = args
        .selector
        .to_selector()
        .ok_or_else(|| ClientError::Protocol("provide a process id or --label".into()))?;
    let sent = client.send_signal(&selector, args.signal).await?;
    out::emit(json, &sent, |sent| println!("{sent}"));
    sent.then_some(()).ok_or_else(|| ClientError::Protocol("no process was signaled".into()))
}
