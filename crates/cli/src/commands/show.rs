//! `show` - one process in detail (key-per-line; `--json` for the
//! full `ProcessInfo` including its config).

use process_manager_client::ClientError;
use process_manager_client::ProcessManagerClient;
use process_manager_client::model::ProcessInfo;

use crate::args::ShowArgs;
use crate::out;
use crate::parse;

/// Shows the selected process(es).
pub async fn run(client: &ProcessManagerClient, args: &ShowArgs, json: bool) -> Result<(), ClientError> {
    let selector = args
        .selector
        .to_selector()
        .ok_or_else(|| ClientError::Protocol("provide a process id or --label".into()))?;
    let processes = client.process(&selector).await?;
    if processes.is_empty() {
        return Err(ClientError::Protocol("no process matched the selector".into()));
    }
    out::emit(json, &processes, |processes| {
        let mut first = true;
        for info in processes {
            if !first {
                println!();
            }
            first = false;
            lines(info);
        }
    });
    Ok(())
}

/// The key-per-line rendering of one [`ProcessInfo`].
fn lines(info: &ProcessInfo) {
    println!("id: {}", info.id.raw());
    println!("pid: {}", info.pid);
    println!("label: {}", info.label.as_str());
    println!("program: {}", info.program_name);
    println!("state: {}", parse::wire_name(&info.state));
    println!("spawn_sequence: {}", info.spawn_sequence.raw());
    println!("spawned_at: {}", info.spawned_at.map(|s| s.to_string()).unwrap_or_else(|| "-".into()));
    println!("restart_count: {}", info.restart_count);
    println!("terminate_on_exit: {}", info.terminate_on_exit);
    println!("config: {}", serde_json::to_string_pretty(&info.config).unwrap_or_default());
}
