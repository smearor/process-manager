use crate::discovery::ChildServices;
use crate::discovery::ContractEndpoint;
use dashmap::DashMap;
use process_manager_model::InstanceId;
use process_manager_model::ProcessId;
use process_manager_model::SmearorInterface;
use std::sync::Arc;
use zbus::names::WellKnownName;

/// Shared `ProcessId` → smearor endpoint map.
///
/// Written by the [`Discovery`](crate::discovery::Discovery) task,
/// read by [`ProcessManagerService`](crate::ProcessManagerService) for
/// the `capabilities` overlay and later by the property-forwarding
/// layer to route `Set*` calls to the child's bus name.
#[derive(Clone, Debug, Default)]
pub struct ServiceMap {
    /// The endpoints keyed by managed process id - `DashMap` keeps the
    /// watcher's hot path lock-free.
    entries: Arc<DashMap<ProcessId, ChildServices>>,
}

impl ServiceMap {
    /// Records (or replaces) the endpoint set `id` serves.
    pub fn insert(&self, id: ProcessId, services: ChildServices) {
        self.entries.insert(id, services);
    }

    /// Drops the endpoint of `id` - a process stopped serving smearor
    /// contracts or stopped being managed.
    pub fn remove(&self, id: ProcessId) {
        self.entries.remove(&id);
    }

    /// Drops every entry owned by `bus_name` - a released name either
    /// means the app quit or the name changed hands; the next
    /// `NameOwnerChanged` rescan re-adds it if the new owner is managed.
    pub fn remove_bus_name(&self, bus_name: &str) {
        self.entries.retain(|_, services| services.bus_name.as_str() != bus_name);
    }

    /// `true` when an empty probe of `bus_name` may clear `id`'s
    /// entry - only the recorded endpoint may: a pid can own further
    /// `io.smearor.*` names serving no contracts (memod's
    /// `io.smearor.memo.Board` beside `io.smearor.memo`), and their
    /// rescan must not wipe a sibling name's discovered state.
    pub fn clears_entry(&self, id: ProcessId, bus_name: &WellKnownName<'_>) -> bool {
        self.entries.get(&id).is_some_and(|services| services.bus_name.as_str() == bus_name.as_str())
    }

    /// The **canonical** interfaces `id` currently serves, empty when
    /// unmanaged or non-integrating.
    ///
    /// Named-instance endpoints deliberately do not count: a process
    /// serving exclusively `/io/smearor/<Contract>/<segment>` has no
    /// canonical contract group whose writes would land. Clients
    /// needing the aggregate union combine `capabilities` with
    /// `instances`' per-instance interfaces.
    pub fn capabilities(&self, id: ProcessId) -> Vec<SmearorInterface> {
        self.entries
            .get(&id)
            .map(|entry| {
                entry
                    .endpoints
                    .iter()
                    .filter(|endpoint| endpoint.instance.is_none())
                    .map(|endpoint| endpoint.interface)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Every confirmed endpoint of `id` - canonical and named
    /// instances mixed; the `contract_state`/`forward` routing input.
    pub fn endpoints(&self, id: ProcessId) -> Vec<ContractEndpoint> {
        self.entries.get(&id).map(|entry| entry.endpoints.clone()).unwrap_or_default()
    }

    /// The distinct named instance segments `id` serves across all
    /// contracts, in discovery order - the discovery-side input for
    /// `ProcessInfo.instances` and selector validation.
    pub fn instances(&self, id: ProcessId) -> Vec<InstanceId> {
        let mut segments: Vec<InstanceId> = Vec::new();
        if let Some(entry) = self.entries.get(&id) {
            for segment in entry.endpoints.iter().filter_map(|endpoint| endpoint.instance.as_ref()) {
                if !segments.contains(segment) {
                    segments.push(segment.clone());
                }
            }
        }
        segments
    }

    /// The full endpoint of `id`, when discovered.
    pub fn get(&self, id: ProcessId) -> Option<ChildServices> {
        self.entries.get(&id).map(|entry| entry.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn endpoint(interface: SmearorInterface, instance: Option<&str>) -> ContractEndpoint {
        ContractEndpoint {
            interface,
            instance: instance.and_then(|id| InstanceId::from_id(id).ok()),
        }
    }

    fn services(bus_name: &str, endpoints: Vec<ContractEndpoint>) -> ChildServices {
        ChildServices {
            bus_name: zbus::names::WellKnownName::try_from(bus_name).unwrap().into(),
            endpoints,
        }
    }

    #[test]
    fn test_insert_and_capabilities() {
        let map = ServiceMap::default();
        map.insert(
            ProcessId::new(1),
            services(
                "io.smearor.NewsFlash",
                vec![endpoint(SmearorInterface::Style, None), endpoint(SmearorInterface::Rotation, None)],
            ),
        );
        assert_eq!(map.capabilities(ProcessId::new(1)), vec![SmearorInterface::Style, SmearorInterface::Rotation]);
        assert!(map.capabilities(ProcessId::new(2)).is_empty());
    }

    #[test]
    fn capabilities_stay_canonical_under_named_instances() {
        // `Surface` canonical + `Surface@north` still union to
        // `[Surface]` once; a *solely* instanced contract does not
        // light up a canonical capability at all.
        let map = ServiceMap::default();
        map.insert(
            ProcessId::new(1),
            services(
                "io.smearor.App",
                vec![
                    endpoint(SmearorInterface::Surface, None),
                    endpoint(SmearorInterface::Surface, Some("north")),
                    endpoint(SmearorInterface::Style, Some("north")),
                ],
            ),
        );
        assert_eq!(map.capabilities(ProcessId::new(1)), vec![SmearorInterface::Surface]);
    }

    #[test]
    fn endpoints_returns_canonical_and_named_mixed() {
        let map = ServiceMap::default();
        map.insert(
            ProcessId::new(1),
            services(
                "io.smearor.App",
                vec![endpoint(SmearorInterface::Surface, None), endpoint(SmearorInterface::Surface, Some("north"))],
            ),
        );
        let endpoints = map.endpoints(ProcessId::new(1));
        assert_eq!(endpoints.len(), 2);
        assert_eq!(endpoints[1].path(), "/io/smearor/Surface/north");
        assert!(map.endpoints(ProcessId::new(2)).is_empty());
    }

    #[test]
    fn instances_dedupes_named_segments_across_contracts() {
        let map = ServiceMap::default();
        map.insert(
            ProcessId::new(1),
            services(
                "io.smearor.App",
                vec![
                    endpoint(SmearorInterface::Surface, None),
                    endpoint(SmearorInterface::Surface, Some("north")),
                    endpoint(SmearorInterface::Style, Some("north")),
                    endpoint(SmearorInterface::Style, Some("south")),
                ],
            ),
        );
        let instances = map.instances(ProcessId::new(1));
        let segments: Vec<&str> = instances.iter().map(InstanceId::as_str).collect();
        assert_eq!(segments, ["north", "south"]);
        assert!(map.instances(ProcessId::new(2)).is_empty());
    }

    #[test]
    fn test_remove_bus_name() {
        let map = ServiceMap::default();
        map.insert(ProcessId::new(1), services("io.smearor.App", vec![endpoint(SmearorInterface::Surface, None)]));
        map.insert(ProcessId::new(2), services("io.smearor.Other", vec![endpoint(SmearorInterface::Style, None)]));
        map.remove_bus_name("io.smearor.App");
        assert!(map.get(ProcessId::new(1)).is_none());
        assert!(map.get(ProcessId::new(2)).is_some());
    }

    #[test]
    fn test_remove() {
        let map = ServiceMap::default();
        map.insert(ProcessId::new(7), services("io.smearor.App", Vec::new()));
        map.remove(ProcessId::new(7));
        assert!(map.get(ProcessId::new(7)).is_none());
    }

    #[test]
    fn test_clears_entry() {
        let map = ServiceMap::default();
        let id = ProcessId::new(1);
        map.insert(id, services("io.smearor.memo", vec![endpoint(SmearorInterface::Surface, None)]));
        // A sibling name's empty probe keeps the discovery.
        let sibling = WellKnownName::try_from("io.smearor.memo.Board").unwrap();
        assert!(!map.clears_entry(id, &sibling));
        // The recorded endpoint's own empty probe clears it.
        let recorded = WellKnownName::try_from("io.smearor.memo").unwrap();
        assert!(map.clears_entry(id, &recorded));
    }
}
