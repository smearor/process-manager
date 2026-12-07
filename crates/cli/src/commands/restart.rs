//! `restart` - restart the selected process(es); prints the new
//! ids, one per line.

use process_manager_client::ClientError;
use process_manager_client::ProcessManagerClient;

use crate::args::RestartArgs;
use crate::out;

/// Restarts the selected process(es).
pub async fn run(client: &ProcessManagerClient, args: &RestartArgs, json: bool) -> Result<(), ClientError> {
    let selector = args
        .selector
        .to_selector()
        .ok_or_else(|| ClientError::Protocol("provide a process id or --label".into()))?;
    let ids = client.restart_process(&selector).await?;
    if ids.is_empty() {
        return Err(ClientError::Protocol("no process was restarted".into()));
    }
    out::emit(json, &ids, |ids| {
        for id in ids {
            println!("{}", id.raw());
        }
    });
    Ok(())
}
