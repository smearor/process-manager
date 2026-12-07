//! `start` - spawn a process; prints its new [`ProcessId`] (bare on
//! stdout for `id=$(...)` scripting, `{"id": n}`-shaped under
//! `--json`).

use process_manager_client::ClientError;
use process_manager_client::ProcessManagerClient;

use crate::args::StartArgs;
use crate::out;

/// Spawns the configured process and prints its id.
pub async fn run(client: &ProcessManagerClient, args: &StartArgs, json: bool) -> Result<(), ClientError> {
    let id = client.start_process(&args.label(), &args.to_start_args()).await?;
    out::emit(json, &id, |id| println!("{}", id.raw()));
    Ok(())
}
