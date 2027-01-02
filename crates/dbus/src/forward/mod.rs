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

use crate::discovery::ChildServices;
use crate::discovery::ContractEndpoint;
use crate::discovery::ServiceMap;
use forward_target::forward_target;
use process_manager_model::DomainEvent;
use process_manager_model::InstanceId;
use process_manager_model::SmearorInterface;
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
    let Some(endpoint) = resolve_endpoint(&child, interface, &target.instance) else {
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

/// Finds the child's endpoint serving `interface` at `instance`
/// (`None` = canonical path) - the write only happens when discovery
/// confirmed that exact object.
fn resolve_endpoint<'a>(child: &'a ChildServices, interface: SmearorInterface, instance: &Option<InstanceId>) -> Option<&'a ContractEndpoint> {
    child
        .endpoints
        .iter()
        .find(|endpoint| endpoint.instance == *instance && endpoint.interface == interface)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::names::WellKnownName;

    fn endpoint(interface: SmearorInterface, instance: Option<&str>) -> ContractEndpoint {
        ContractEndpoint {
            interface,
            instance: instance.and_then(|id| InstanceId::from_id(id).ok()),
        }
    }

    fn child(endpoints: Vec<ContractEndpoint>) -> ChildServices {
        ChildServices {
            bus_name: WellKnownName::try_from("io.smearor.App").unwrap().into(),
            endpoints,
        }
    }

    #[test]
    fn resolve_endpoint_matches_instance_exactly() {
        let child = child(vec![endpoint(SmearorInterface::Surface, None), endpoint(SmearorInterface::Surface, Some("north"))]);
        let north = InstanceId::from_id("north").ok();
        assert_eq!(
            resolve_endpoint(&child, SmearorInterface::Surface, &north)
                .map(ContractEndpoint::path)
                .as_deref(),
            Some("/io/smearor/Surface/north")
        );
        assert_eq!(
            resolve_endpoint(&child, SmearorInterface::Surface, &None)
                .map(ContractEndpoint::path)
                .as_deref(),
            Some("/io/smearor/Surface")
        );
    }

    #[test]
    fn resolve_endpoint_missing_instance_is_none() {
        let child = child(vec![endpoint(SmearorInterface::Surface, None), endpoint(SmearorInterface::Surface, Some("north"))]);
        // `south` was never discovered - the write must not fall back
        // to the canonical object.
        let south = InstanceId::from_id("south").ok();
        assert!(resolve_endpoint(&child, SmearorInterface::Surface, &south).is_none());
        assert!(resolve_endpoint(&child, SmearorInterface::Style, &None).is_none());
    }
}
