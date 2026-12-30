//! Live probe against a running `process-managerd` - lists processes,
//! spawns a `sleep`, streams events, stops it, shuts the daemon down.
//!
//! ```sh
//! cargo run -p process-manager-client --example probe
//! ```

use std::time::Duration;

use futures::StreamExt;
use process_manager_client::Endpoint;
use process_manager_client::ProcessEvent;
use process_manager_client::ProcessEventsFilter;
use process_manager_client::ProcessManagerClient;
use process_manager_client::ProcessSelector;
use process_manager_client::model::Label;
use process_manager_client::model::StartProcessArgs;

#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = ProcessManagerClient::new(Endpoint::resolve(None))?;

    let id = client
        .start_process(
            &Label::new("client-probe"),
            &StartProcessArgs {
                command: "sleep".to_string(),
                args: Some(vec!["60".to_string()]),
                ..Default::default()
            },
        )
        .await?;
    println!("started: id={}", id.raw());

    let mut events = Box::pin(client.events(&ProcessEventsFilter::all()).await?);
    tokio::spawn(async move {
        for _ in 0..3 {
            match events.next().await {
                Some(Ok(ProcessEvent::Domain { kind, data, .. })) => println!("event: {kind:?} pid={}", data.pid),
                Some(other) => println!("event: {other:?}"),
                None => break,
            }
        }
    });

    tokio::time::sleep(Duration::from_millis(500)).await;
    for process in client.processes().await? {
        println!("process: {} [{}] {:?}", process.label.as_str(), process.pid, process.state);
    }

    println!("stop: {}", client.stop_process(&ProcessSelector::id(id)).await?);
    println!("shutdown: {}", client.shutdown().await?);
    Ok(())
}
