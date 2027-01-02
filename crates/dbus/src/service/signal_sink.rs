//! `SignalSink` - the [`EventSink`] for the process manager's
//! broadcast domain events: `emit` maps one [`DomainEvent`] onto the
//! matching service signal, then forwards `*Changed` events to the
//! managed child's contract object.

use crate::discovery::ServiceMap;
use crate::forward::forward;
use crate::service::InstanceRegistry;
use crate::service::PresentationService;
use crate::service::ProcessManagerService;
use crate::service::RotationService;
use crate::service::StyleService;
use crate::service::SurfaceService;
use process_manager_model::DomainEvent;
use process_manager_model::InstanceId;
use smearor_commons_contract::DBusProperty;
use smearor_commons_daemon::EventSink;
use zbus::Connection;
use zbus::object_server::SignalEmitter;

/// The signal-emitting side of the D-Bus forwarder - carries the
/// session connection and the service map that [`forward`] needs to
/// route `*Changed` events to managed children.
pub(crate) struct SignalSink {
    /// The session connection `forward` issues `Properties.Set`
    /// calls on.
    connection: Connection,
    /// Child-service discovery map - routes `*Changed` events to
    /// the managed child's contract object.
    services: ServiceMap,
    /// Serves the contract sub-interfaces under
    /// `<OBJECT_PATH>/<segment>` - instance events register their
    /// object before its signal goes out.
    registry: InstanceRegistry,
}

impl SignalSink {
    /// The sink over the session `connection`, the discovery
    /// `services` map and the per-instance object `registry`.
    pub(crate) fn new(connection: Connection, services: ServiceMap, registry: InstanceRegistry) -> Self {
        Self {
            connection,
            services,
            registry,
        }
    }

    /// The emitter a `*Changed` event goes out on - the canonical
    /// object for `None`, the instance's own object path for
    /// `Some(segment)` (registered first so the signal never leaves
    /// a path without its object).
    async fn changed_emitter(&self, instance: &Option<InstanceId>) -> zbus::Result<SignalEmitter<'static>> {
        let Some(segment) = instance else {
            return SignalEmitter::new(&self.connection, crate::OBJECT_PATH);
        };
        self.registry.ensure(segment).await;
        SignalEmitter::new(&self.connection, InstanceRegistry::object_path(segment))
    }
}

impl EventSink for SignalSink {
    type Event = DomainEvent;
    type Error = zbus::Error;

    /// Maps one domain event onto the matching D-Bus signal - one
    /// signal per [`EventKind`](process_manager_model::EventKind),
    /// each carrying the typed
    /// [`ProcessEventData`](process_manager_model::ProcessEventData)
    /// payload. Lifecycle signals go out on
    /// `io.smearor.ProcessManager1`, the `*Changed` ones on their
    /// contract sub-interface; [`forward`] then routes the event to
    /// the managed child's object - best-effort, delivery gaps are
    /// `warn!`ed inside it.
    async fn emit(&self, emitter: &SignalEmitter<'_>, event: &DomainEvent) -> zbus::Result<()> {
        let result = match event {
            DomainEvent::Spawned(data) => ProcessManagerService::process_spawned(emitter, data).await,
            DomainEvent::Running(data) => ProcessManagerService::process_running(emitter, data).await,
            DomainEvent::Stopped(data) => ProcessManagerService::process_stopped(emitter, data).await,
            DomainEvent::Crashed(data) => ProcessManagerService::process_crashed(emitter, data).await,
            DomainEvent::Restarted(data) => ProcessManagerService::process_restarted(emitter, data).await,
            DomainEvent::Failed(data) => ProcessManagerService::process_failed(emitter, data).await,
            DomainEvent::SignalSent(data) => ProcessManagerService::process_signal_sent(emitter, data).await,
            DomainEvent::RotationChanged { data, instance, property } => {
                let emitter = self.changed_emitter(instance).await?;
                RotationService::process_rotation_changed(&emitter, data, instance_segment(instance), property.dbus_name().as_str(), &property.to_string())
                    .await
            }
            DomainEvent::StyleChanged { data, instance, property } => {
                let emitter = self.changed_emitter(instance).await?;
                StyleService::process_style_changed(&emitter, data, instance_segment(instance), property.dbus_name().as_str(), &property.to_string()).await
            }
            DomainEvent::SurfaceChanged { data, instance, property } => {
                let emitter = self.changed_emitter(instance).await?;
                SurfaceService::process_surface_changed(&emitter, data, instance_segment(instance), property.dbus_name().as_str(), &property.to_string()).await
            }
            DomainEvent::PresentationChanged { data, instance, property } => {
                let emitter = self.changed_emitter(instance).await?;
                PresentationService::process_presentation_changed(
                    &emitter,
                    data,
                    instance_segment(instance),
                    property.dbus_name().as_str(),
                    &property.to_string(),
                )
                .await
            }
            DomainEvent::HealthCheckFailed(data) => ProcessManagerService::process_health_check_failed(emitter, data).await,
            // Utilization stays off the bus - volatile metrics belong
            // to the subscription stream, not the lifecycle signal
            // surface.
            DomainEvent::Metrics { .. } => Ok(()),
        };
        forward(&self.connection, &self.services, event).await;
        result
    }

    /// Emits the synthetic `ProcessLagged` signal when the broadcast
    /// channel dropped events faster than the forwarder consumed
    /// them - subscribers should re-read `ListProcesses`.
    async fn lagged(&self, emitter: &SignalEmitter<'_>, skipped: u64) -> zbus::Result<()> {
        ProcessManagerService::process_lagged(emitter, skipped).await
    }
}

/// The `instance` argument of the `Process*Changed` signals - the
/// segment for named instances, the empty string for the canonical
/// contract surface.
fn instance_segment(instance: &Option<InstanceId>) -> &str {
    instance.as_ref().map(InstanceId::as_str).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instance_segment_maps_none_to_the_empty_wire_value() {
        assert_eq!(instance_segment(&None), "");
        assert_eq!(instance_segment(&InstanceId::from_id("north").ok()), "north");
    }
}
