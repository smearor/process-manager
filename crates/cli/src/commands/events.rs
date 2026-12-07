//! `events` - follows the `processEvents` stream (reconnecting) and
//! prints one line per event until Ctrl+C; `--json` emits NDJSON.

use futures_lite::StreamExt;
use process_manager_client::ClientError;
use process_manager_client::ProcessEventsFilter;
use process_manager_client::ProcessManagerClient;
use process_manager_client::model::Label;

use crate::args::EventsArgs;
use crate::out;

/// Streams domain events to stdout until the stream ends or the
/// user interrupts.
pub async fn run(client: &ProcessManagerClient, args: &EventsArgs, json: bool) -> Result<(), ClientError> {
    let filter = ProcessEventsFilter {
        kinds: (!args.kind.is_empty()).then(|| args.kind.clone()),
        label: args.label.as_deref().map(Label::new),
    };
    let mut events = Box::pin(client.events(&filter).await?);
    while let Some(item) = events.next().await {
        let event = item?;
        if json {
            println!("{}", serde_json::to_string(&out::event_json(&event)).unwrap_or_default());
        } else {
            println!("{}", out::event_line(&event));
        }
    }
    Ok(())
}
