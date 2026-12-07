//! `list` - all managed processes as a table (`--json` for the
//! typed `ProcessInfo` list).

use process_manager_client::ClientError;
use process_manager_client::ProcessManagerClient;

use crate::out;
use crate::parse;

/// Lists all managed processes.
pub async fn run(client: &ProcessManagerClient, json: bool) -> Result<(), ClientError> {
    let processes = client.processes().await?;
    out::emit_table(json, &processes, &["ID", "PID", "LABEL", "PROGRAM", "STATE"], |info| {
        vec![
            info.id.raw().to_string(),
            info.pid.to_string(),
            info.label.as_str().to_string(),
            info.program_name.clone(),
            parse::wire_name(&info.state),
        ]
    });
    Ok(())
}
