//! Domain-event to D-Bus signal mapping - `emit_signal` dispatches one
//! [`DomainEvent`] onto the matching `ProcessManagerService` signal.

use process_manager_model::DomainEvent;
use tracing::warn;
use zbus::object_server::SignalEmitter;

use crate::service::ProcessManagerService;

/// Maps one domain event onto the matching D-Bus signal - one signal
/// per [`EventKind`](process_manager_model::EventKind), each carrying
/// the typed [`ProcessEventData`](process_manager_model::ProcessEventData)
/// payload.
pub(crate) async fn emit_signal(emitter: &SignalEmitter<'_>, event: &DomainEvent) {
    let result = match event {
        DomainEvent::Spawned(data) => ProcessManagerService::process_spawned(emitter, data).await,
        DomainEvent::Running(data) => ProcessManagerService::process_running(emitter, data).await,
        DomainEvent::Stopped(data) => ProcessManagerService::process_stopped(emitter, data).await,
        DomainEvent::Crashed(data) => ProcessManagerService::process_crashed(emitter, data).await,
        DomainEvent::Restarted(data) => ProcessManagerService::process_restarted(emitter, data).await,
        DomainEvent::Failed(data) => ProcessManagerService::process_failed(emitter, data).await,
        DomainEvent::SignalSent(data) => ProcessManagerService::process_signal_sent(emitter, data).await,
        DomainEvent::RotationChanged { data, rotation } => ProcessManagerService::process_rotation_changed(emitter, data, rotation.degrees()).await,
        DomainEvent::HealthCheckFailed(data) => ProcessManagerService::process_health_check_failed(emitter, data).await,
    };
    if let Err(error) = result {
        warn!(%error, "failed to emit D-Bus signal");
    }
}

/// Emits the synthetic `ProcessLagged` signal when the broadcast channel
/// dropped events faster than the forwarder consumed them - subscribers
/// should re-read `ListProcesses`.
pub(crate) async fn emit_lagged(emitter: &SignalEmitter<'_>, skipped: u64) {
    if let Err(error) = ProcessManagerService::process_lagged(emitter, skipped).await {
        warn!(%error, "failed to emit ProcessLagged signal");
    }
}
