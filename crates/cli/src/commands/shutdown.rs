//! `shutdown` - asks the daemon to stop all processes and exit.

use process_manager_client::ClientError;
use process_manager_client::ProcessManagerClient;

use crate::out;

/// Requests daemon shutdown.
pub async fn run(client: &ProcessManagerClient, json: bool) -> Result<(), ClientError> {
    let accepted = client.shutdown().await?;
    out::emit(json, &accepted, |accepted| println!("{accepted}"));
    Ok(())
}
