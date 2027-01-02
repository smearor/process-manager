//! `listen` - live tracking of child-side contract changes.
//!
//! The complement of [`crate::forward`]: children apply their own
//! writes (controls-card picks, compositor-side toggles) and announce
//! them as `org.freedesktop.DBus.Properties.PropertiesChanged` on
//! their `io.smearor.*` interfaces. One task per discovered
//! (process, interface) pair decodes the changed properties into the
//! typed contract vocabulary and feeds them through the same
//! `ControlCommand::set_*_property` funnel as `Report*` calls - the
//! engine merges them into the desired state and publishes the
//! `*Changed` domain event subscribers (pm-gtk's sidebar) consume.
//!
//! Loops cannot form: a listener-fed change re-emits a `*Changed`
//! event which the forwarder writes back to the child, but the
//! child's setter no-ops on an unchanged value and emits no further
//! `PropertiesChanged`.

use futures_lite::StreamExt;
use process_manager_model::ProcessId;
use process_manager_model::SmearorInterface;
use process_manager_runtime::ControlCommand;
use process_manager_runtime::EngineHandle;
use smearor_presentation_model::PresentationProperty;
use smearor_rotation_model::RotationProperty;
use smearor_theme_model::StyleProperty;
use smearor_translucency_model::SurfaceProperty;
use tracing::debug;
use zbus::Connection;
use zbus::OwnedVariant;
use zbus::fdo::PropertiesProxy;
use zbus::names::WellKnownName;

use crate::discovery::ContractEndpoint;
use crate::properties::decode_variant;

/// Follows `PropertiesChanged` on `endpoint`'s object path at
/// `bus_name` until the stream ends (child unregisters the object,
/// drops the name or the connection dies) and folds every decoded
/// property into the engine's desired state - the canonical endpoint
/// (`instance: None`) writes the flat `*_report` mirrors, a named
/// instance endpoint its `info.instances[id]` slice.
pub(crate) async fn listen(connection: &Connection, handle: &EngineHandle, id: ProcessId, bus_name: &WellKnownName<'_>, endpoint: ContractEndpoint) {
    let interface = endpoint.interface;
    let proxy = PropertiesProxy::builder(connection)
        .destination(bus_name.as_str())
        .path(endpoint.path())
        .build()
        .await;
    let Ok(proxy) = proxy else {
        return;
    };
    let mut changes = match proxy.receive_properties_changed().await {
        Ok(changes) => changes,
        Err(_) => return,
    };
    while let Some(signal) = changes.next().await {
        let Ok(args) = signal.args() else {
            continue;
        };
        // The proxy watches the object path; `PropertiesChanged`
        // names the interface - other contracts on the same instance
        // path are filtered out.
        if args.interface_name.as_str() != interface.dbus_name() {
            continue;
        }
        for (name, value) in args.changed_properties.iter() {
            let Ok(value) = OwnedVariant::try_from(value) else {
                continue;
            };
            let Some(command) = property_command(id, &endpoint, name, &value) else {
                continue;
            };
            debug!(%id, interface = interface.dbus_name(), property = %name, "child-side contract change");
            if handle.send_command(command).await.is_err() {
                return;
            }
        }
    }
}

/// Decodes one changed property into the matching
/// `ControlCommand::apply_*_report` command - the child's reported
/// values mirror into the live reports, never into desired state;
/// unknown names and undecodable values yield `None`.
fn property_command(id: ProcessId, endpoint: &ContractEndpoint, name: &str, value: &OwnedVariant) -> Option<ControlCommand> {
    let instance = endpoint.instance.clone();
    match endpoint.interface {
        SmearorInterface::Rotation => {
            decode_variant::<RotationProperty>(name, value).map(|property| ControlCommand::apply_rotation_report(id, instance, property))
        }
        SmearorInterface::Surface => {
            decode_variant::<SurfaceProperty>(name, value).map(|property| ControlCommand::apply_surface_report(id, instance, property))
        }
        SmearorInterface::Style => decode_variant::<StyleProperty>(name, value).map(|property| ControlCommand::apply_style_report(id, instance, property)),
        SmearorInterface::Presentation => {
            decode_variant::<PresentationProperty>(name, value).map(|property| ControlCommand::apply_presentation_report(id, instance, property))
        }
    }
}
