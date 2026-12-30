//! Domain-event to D-Bus signal mapping - `emit_signal` dispatches one
//! [`DomainEvent`] onto the matching `ProcessManagerService` signal.

use process_manager_model::DomainEvent;
use smearor_commons_contract::DBusProperty;
use tracing::warn;
use zbus::object_server::SignalEmitter;

use crate::service::PresentationService;
use crate::service::ProcessManagerService;
use crate::service::RotationService;
use crate::service::StyleService;
use crate::service::SurfaceService;

/// Maps one domain event onto the matching D-Bus signal - one signal
/// per [`EventKind`](process_manager_model::EventKind), each carrying
/// the typed [`ProcessEventData`](process_manager_model::ProcessEventData)
/// payload. Lifecycle signals go out on `io.smearor.ProcessManager1`,
/// the `*Changed` ones on their contract sub-interface.
pub(crate) async fn emit_signal(emitter: &SignalEmitter<'_>, event: &DomainEvent) {
    let result = match event {
        DomainEvent::Spawned(data) => ProcessManagerService::process_spawned(emitter, data).await,
        DomainEvent::Running(data) => ProcessManagerService::process_running(emitter, data).await,
        DomainEvent::Stopped(data) => ProcessManagerService::process_stopped(emitter, data).await,
        DomainEvent::Crashed(data) => ProcessManagerService::process_crashed(emitter, data).await,
        DomainEvent::Restarted(data) => ProcessManagerService::process_restarted(emitter, data).await,
        DomainEvent::Failed(data) => ProcessManagerService::process_failed(emitter, data).await,
        DomainEvent::SignalSent(data) => ProcessManagerService::process_signal_sent(emitter, data).await,
        DomainEvent::RotationChanged { data, property } => {
            RotationService::process_rotation_changed(emitter, data, property.dbus_name().as_str(), &property.to_string()).await
        }
        DomainEvent::StyleChanged { data, property } => {
            StyleService::process_style_changed(emitter, data, property.dbus_name().as_str(), &property.to_string()).await
        }
        DomainEvent::SurfaceChanged { data, property } => {
            SurfaceService::process_surface_changed(emitter, data, property.dbus_name().as_str(), &property.to_string()).await
        }
        DomainEvent::PresentationChanged { data, property } => {
            PresentationService::process_presentation_changed(emitter, data, property.dbus_name().as_str(), &property.to_string()).await
        }
        DomainEvent::HealthCheckFailed(data) => ProcessManagerService::process_health_check_failed(emitter, data).await,
        // Utilization stays off the bus - volatile metrics belong to
        // the subscription stream, not the lifecycle signal surface.
        DomainEvent::Metrics { .. } => Ok(()),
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
