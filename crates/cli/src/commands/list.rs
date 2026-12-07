//! `list` - all managed processes as a table (`--json` for the
//! typed `ProcessInfo` list).

use process_manager_client::ClientError;
use process_manager_client::ProcessManagerClient;
use std::time::Duration;

use crate::out;
use crate::parse;

/// Compact uptime text: `42s`, `3m 12s`, `1h 05m`.
fn uptime_text(uptime: Duration) -> String {
    let secs = uptime.as_secs();
    match secs {
        s if s >= 3600 => format!("{}h {:02}m", s / 3600, (s % 3600) / 60),
        s if s >= 60 => format!("{}m {:02}s", s / 60, s % 60),
        s => format!("{s}s"),
    }
}

/// Lists all managed processes.
pub async fn run(client: &ProcessManagerClient, json: bool) -> Result<(), ClientError> {
    let processes = client.processes().await?;
    out::emit_table(json, &processes, &["ID", "PID", "LABEL", "PROGRAM", "STATE", "UPTIME", "RESTARTS"], |info| {
        vec![
            info.id.raw().to_string(),
            info.pid.to_string(),
            info.label.as_str().to_string(),
            info.program_name.clone(),
            parse::wire_name(&info.state),
            info.spawned_at
                .and_then(|spawned| spawned.elapsed())
                .map(uptime_text)
                .unwrap_or_else(|| "-".into()),
            info.restart_count.to_string(),
        ]
    });
    Ok(())
}
