use crate::discovery::ChildServices;
use dashmap::DashMap;
use process_manager_model::ProcessId;
use process_manager_model::SmearorInterface;
use std::sync::Arc;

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

    /// The interfaces `id` currently serves, empty when unmanaged or
    /// non-integrating.
    pub fn capabilities(&self, id: ProcessId) -> Vec<SmearorInterface> {
        self.entries.get(&id).map(|entry| entry.interfaces.clone()).unwrap_or_default()
    }

    /// The full endpoint of `id`, when discovered.
    pub fn get(&self, id: ProcessId) -> Option<ChildServices> {
        self.entries.get(&id).map(|entry| entry.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn services(bus_name: &str, interfaces: Vec<SmearorInterface>) -> ChildServices {
        ChildServices {
            bus_name: zbus::names::WellKnownName::try_from(bus_name).unwrap().into(),
            interfaces,
        }
    }

    #[test]
    fn test_insert_and_capabilities() {
        let map = ServiceMap::default();
        map.insert(ProcessId::new(1), services("io.smearor.NewsFlash", vec![SmearorInterface::Style, SmearorInterface::Rotation]));
        assert_eq!(map.capabilities(ProcessId::new(1)), vec![SmearorInterface::Style, SmearorInterface::Rotation]);
        assert!(map.capabilities(ProcessId::new(2)).is_empty());
    }

    #[test]
    fn test_remove_bus_name() {
        let map = ServiceMap::default();
        map.insert(ProcessId::new(1), services("io.smearor.App", vec![SmearorInterface::Surface]));
        map.insert(ProcessId::new(2), services("io.smearor.Other", vec![SmearorInterface::Style]));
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
}
