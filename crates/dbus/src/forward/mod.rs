//! Property forwarding - routes `*Changed` domain events to the
//! managed child's `io.smearor.*` object via
//! `org.freedesktop.DBus.Properties.Set`.
//!
//! The domain-event stream is the single funnel every interface
//! (D-Bus, GraphQL, MCP) feeds into, so forwarding at this level
//! covers all callers. Delivery is best-effort: a child that does not
//! serve the contract keeps only the stored desired state (re-injected
//! at the next spawn), and `ServiceUnknown`/`UnknownObject` downgrade
//! to `warn!` - never an error back at the caller.

mod contract_property;
mod forward_target;

use crate::discovery::ServiceMap;
use forward_target::forward_target;
use process_manager_model::DomainEvent;
use tracing::debug;
use tracing::warn;
use zbus::Connection;

/// Forwards `event` to the child serving the matching contract - a
/// no-op for events that carry no contract property, for unmanaged or
/// non-integrating children, and for children that lack the endpoint
/// (the canonical interface or the named instance's).
pub(crate) async fn forward(connection: &Connection, services: &ServiceMap, event: &DomainEvent) {
    let Some(target) = forward_target(event) else { return };
    let Some(child) = services.get(target.id) else { return };
    let interface = target.property.interface();
    let Some(endpoint) = child
        .endpoints
        .iter()
        .find(|endpoint| endpoint.instance == target.instance && endpoint.interface == interface)
    else {
        debug!(
            "not forwarding {}.{} to {} - child serves no {:?} endpoint for instance {:?}",
            interface.dbus_name(),
            target.property.dbus_name(),
            child.bus_name,
            interface,
            target.instance
        );
        return;
    };
    let result = connection
        .call_method(
            Some(child.bus_name.as_str()),
            endpoint.path(),
            Some("org.freedesktop.DBus.Properties"),
            "Set",
            &(interface.dbus_name(), target.property.dbus_name().as_str(), target.property.to_variant()),
        )
        .await;
    match result {
        Ok(_) => {
            debug!(
                "forwarded {}.{} = '{}' to {} ({})",
                interface.dbus_name(),
                target.property.dbus_name(),
                target.property,
                child.bus_name,
                endpoint.path()
            )
        }
        Err(error) => warn!("forward of {}.{} to {} failed: {}", interface.dbus_name(), target.property.dbus_name(), child.bus_name, error),
    }
}
