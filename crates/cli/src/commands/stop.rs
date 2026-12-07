//! `stop` - stop the selected process(es); prints the boolean
//! result and exits nonzero when nothing was stopped.

use process_manager_client::ClientError;
use process_manager_client::ProcessManagerClient;

use crate::args::StopArgs;
use crate::out;

/// Stops the selected process(es).
pub async fn run(client: &ProcessManagerClient, args: &StopArgs, json: bool) -> Result<(), ClientError> {
    let selector = args
        .selector
        .to_selector()
        .ok_or_else(|| ClientError::Protocol("provide a process id or --label".into()))?;
    let stopped = client.stop_process(&selector).await?;
    out::emit(json, &stopped, |stopped| println!("{stopped}"));
    stopped.then_some(()).ok_or_else(|| ClientError::Protocol("no process was stopped".into()))
}
