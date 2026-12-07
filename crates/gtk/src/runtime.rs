//! The tokio side of the bridge - owns the `ProcessManagerClient`
//! and the `processEvents` subscription on a dedicated runtime
//! thread; commands arrive over `async_channel`, snapshots and
//! status flow back into the GTK main context.

use std::time::Duration;

use async_channel::Receiver;
use async_channel::Sender;
use futures_lite::StreamExt;
use process_manager_client::Endpoint;
use process_manager_client::ProcessEvent;
use process_manager_client::ProcessEventsFilter;
use process_manager_client::ProcessManagerClient;
use process_manager_client::ProcessSelector;
use tracing::debug;
use tracing::warn;

use crate::command::UiCommand;
use crate::ui_msg::UiMsg;

/// Pause between reconnect attempts after a dropped session.
const RETRY_DELAY: Duration = Duration::from_secs(3);

/// Runs the client session on its own tokio runtime - meant to be
/// spawned on a `std::thread` next to the GTK main loop. Reconnects
/// after transport failures until the UI side drops the channels.
pub fn run(endpoint: Endpoint, commands: Receiver<UiCommand>, ui: Sender<UiMsg>) {
    let runtime = match tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build() {
        Ok(runtime) => runtime,
        Err(error) => {
            let _ = ui.send_blocking(UiMsg::Error(error.to_string()));
            return;
        }
    };
    runtime.block_on(session_loop(endpoint, commands, ui));
}

/// Outer reconnect loop - every iteration builds a fresh client and
/// subscription; `session` returns when the event stream or the
/// command channel ends.
///
/// Deliberately uses [`ProcessManagerClient::event_stream`] (fail-fast)
/// over `events()`: the internally-reconnecting variant pins the token
/// resolved at client construction, so a restarted daemon - which
/// generates a new `auth.token` - would be retried with stale
/// credentials forever. Rebuilding the client here re-resolves the
/// token file on every attempt.
async fn session_loop(endpoint: Endpoint, commands: Receiver<UiCommand>, ui: Sender<UiMsg>) {
    // Identical failures repeat every RETRY_DELAY while the daemon is
    // down - toast once per distinct error, not per attempt.
    let mut last_error: Option<String> = None;
    loop {
        match ProcessManagerClient::new(endpoint.clone()).map_err(|e| e.to_string()) {
            Ok(client) => match client.event_stream(&ProcessEventsFilter::all()).await {
                Ok(events) => {
                    last_error = None;
                    if ui.send(UiMsg::Connected).await.is_err() {
                        return;
                    }
                    session(client, Box::pin(events), &commands, &ui).await;
                }
                Err(error) => report_once(&ui, &mut last_error, error.to_string()).await,
            },
            Err(error) => report_once(&ui, &mut last_error, error).await,
        }
        if ui.send(UiMsg::Disconnected).await.is_err() {
            return;
        }
        tokio::time::sleep(RETRY_DELAY).await;
    }
}

/// Sends `UiMsg::Error` only when the message differs from the last
/// reported one.
async fn report_once(ui: &Sender<UiMsg>, last_error: &mut Option<String>, error: String) {
    if last_error.as_deref() != Some(error.as_str()) {
        *last_error = Some(error.clone());
        let _ = ui.send(UiMsg::Error(error)).await;
    }
}

/// One connected session: dispatches UI commands and event-driven
/// snapshot refreshes until the stream or the UI goes away.
async fn session(
    client: ProcessManagerClient,
    mut events: std::pin::Pin<Box<impl futures_lite::Stream<Item = Result<ProcessEvent, process_manager_client::ClientError>>>>,
    commands: &Receiver<UiCommand>,
    ui: &Sender<UiMsg>,
) {
    refresh(&client, ui).await;
    // The allowlist feeds the start dialog's known-programs list - a
    // failure is non-fatal (older daemons lack the field).
    if let Ok(commands) = client.allowed_commands().await {
        debug!("allowed_commands: {} entries", commands.len());
        let _ = ui.send(UiMsg::AllowedCommands(commands)).await;
    }
    loop {
        tokio::select! {
            command = commands.recv() => match command {
                Ok(command) => {
                    handle(&client, command, ui).await;
                    refresh(&client, ui).await;
                }
                // UI closed - leave the whole loop.
                Err(_) => return,
            },
            item = events.next() => match item {
                // Any domain event (and every LAGGED notice) refreshes
                // the snapshot - cheaper than tracking per-row deltas
                // and always consistent after a gap.
                Some(Ok(ProcessEvent::Domain { .. })) | Some(Ok(ProcessEvent::Lagged { .. })) => refresh(&client, ui).await,
                // Reconnect attempts inside `events()` surface as items.
                Some(Err(error)) => {
                    if ui.send(UiMsg::Error(error.to_string())).await.is_err() {
                        return;
                    }
                }
                // Stream ended (server closed) - reconnect outside.
                None => return,
            },
        }
    }
}

/// Executes one UI command and reports the outcome.
async fn handle(client: &ProcessManagerClient, command: UiCommand, ui: &Sender<UiMsg>) {
    let result = match command {
        UiCommand::Refresh => {
            refresh(client, ui).await;
            return;
        }
        UiCommand::Start { label, input } => client.start_process(&label, &input).await.map(|_| Some("status-started")),
        UiCommand::Stop(id) => client
            .stop_process(&ProcessSelector::id(id))
            .await
            .map(|stopped| stopped.then_some("status-stopped")),
        UiCommand::Restart(id) => client
            .restart_process(&ProcessSelector::id(id))
            .await
            .map(|ids| (!ids.is_empty()).then_some("status-restarted")),
        UiCommand::SendSignal(id, signal) => client
            .send_signal(&ProcessSelector::id(id), signal)
            .await
            .map(|sent| sent.then_some("status-signal-sent")),
    };
    let message = match result {
        Ok(Some(key)) => UiMsg::ActionDone(key),
        // `false` means the daemon reached the engine but nothing
        // matched - surface it like a failure.
        Ok(None) => UiMsg::Error("nothing matched".into()),
        Err(error) => UiMsg::Error(error.to_string()),
    };
    let _ = ui.send(message).await;
}

/// Fetches `processes()` and pushes the snapshot to the UI.
async fn refresh(client: &ProcessManagerClient, ui: &Sender<UiMsg>) {
    match client.processes().await {
        Ok(processes) => {
            debug!("snapshot: {} processes", processes.len());
            let _ = ui.send(UiMsg::Snapshot(processes)).await;
        }
        Err(error) => {
            warn!("processes() failed: {error}");
            let _ = ui.send(UiMsg::Error(error.to_string())).await;
        }
    }
}
