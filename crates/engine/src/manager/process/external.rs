//! External adoption - `adopt_external`/`drop_external` for smearor apps
//! discovered via their `io.smearor.*` bus names instead of spawned.

use super::ProcessManager;
use crate::manager::ProcessManagerError;
use crate::process::ExternalProcess;
use crate::process::ProcIdentity;
use process_manager_model::BusName;
use process_manager_model::ProcessId;
use process_manager_model::ProcessInfo;
use std::sync::atomic::Ordering;
use tracing::debug;

impl ProcessManager {
    /// Adopts a discovered external process - a smearor app not spawned
    /// by the manager that owns `bus_name` on the session bus.
    ///
    /// Idempotent on `(bus_name, pid)`: re-adopting the same owner
    /// returns its existing `ProcessId`; a new owner of a known name
    /// replaces the stale entry. A `pid` already tracked as a managed
    /// child resolves to that child's `ProcessId` instead of
    /// adopting - the discovery's settle budget can expire mid-respawn
    /// while the snapshot still lacks the new incarnation. Fails with
    /// [`ProcessManagerError::ExternalGone`] when `/proc/<pid>` is
    /// already unreadable. Returns the `ProcessId` paired with the
    /// `external` flag so the discovery can tell a genuine adoption
    /// from a resolve onto a managed child.
    pub fn adopt_external(&self, pid: u32, bus_name: BusName) -> Result<(ProcessId, bool), ProcessManagerError> {
        if let Some(entry) = self.processes.iter().find(|entry| entry.pid == pid) {
            return Ok((*entry.key(), false));
        }
        // The owner already has an entry - record the additional
        // name on it (one process can hold several `io.smearor.*`
        // names).
        if let Some(mut entry) = self.externals.iter_mut().find(|entry| entry.pid == pid) {
            entry.bus_names.insert(bus_name.clone());
            return Ok((*entry.key(), true));
        }
        if let Some(entry) = self.externals.iter().find(|entry| entry.bus_names.contains(&bus_name)) {
            let stale = *entry.key();
            drop(entry);
            debug!("External process for {bus_name} changed owner pid - replacing entry");
            self.externals.remove(&stale);
        }
        let identity = ProcIdentity::read(pid).ok_or(ProcessManagerError::ExternalGone(pid))?;
        let id = ProcessId::new(self.next_id.fetch_add(1, Ordering::Relaxed));
        self.externals.insert(id, ExternalProcess::new(id, pid, bus_name.clone(), identity));
        debug!("Adopted external process {id} (pid={pid}) under {bus_name}");
        Ok((id, true))
    }

    /// Releases `bus_name` from the adopted external holding it -
    /// called when the name is released or a managed process takes it
    /// over. The entry survives while the process owns further names;
    /// only the last release removes it and returns the snapshot so
    /// the caller can emit the `Stopped` event.
    pub fn drop_external(&self, bus_name: &BusName) -> Option<ProcessInfo> {
        let (id, empty) = {
            let mut entry = self.externals.iter_mut().find(|entry| entry.bus_names.contains(bus_name))?;
            entry.bus_names.remove(bus_name);
            (*entry.key(), entry.bus_names.is_empty())
        };
        if !empty {
            debug!("External process {id} released {bus_name} - further names still held");
            return None;
        }
        let (_, process) = self.externals.remove(&id)?;
        let info = ProcessInfo::from(&process);
        debug!("Dropped external process {id} ({bus_name})");
        Some(info)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_geometry::Rotation;
    use smearor_rotation_model::RotationProperty;
    use smearor_rotation_model::SupportedProperties;

    /// Adopts the test process itself - `ProcIdentity::read` resolves
    /// `/proc/self` like any other pid.
    fn adopt_self(manager: &ProcessManager, bus_name: &str) -> ProcessId {
        manager.adopt_external(std::process::id(), BusName::new(bus_name)).expect("adopt own pid").0
    }

    #[test]
    fn test_adopt_and_drop_own_pid() {
        let manager = ProcessManager::new();
        let id = adopt_self(&manager, "io.smearor.TestApp");

        let info = manager.get_info(id).expect("external in list");
        assert!(info.external);
        assert_eq!(info.bus_name, Some(BusName::new("io.smearor.TestApp")));
        assert_eq!(info.label.as_str(), "TestApp");

        // A second name on the same pid merges - one entry, then the
        // entry survives until the last name is released.
        let (again, external) = manager.adopt_external(std::process::id(), BusName::new("io.smearor.TestApp.Board")).unwrap();
        assert_eq!(again, id);
        assert!(external);
        assert!(manager.drop_external(&BusName::new("io.smearor.TestApp.Board")).is_none());
        assert!(manager.get_info(id).is_some());

        let dropped = manager.drop_external(&BusName::new("io.smearor.TestApp")).expect("last release removes");
        assert_eq!(dropped.id, id);
        assert!(manager.get_info(id).is_none());
    }

    #[test]
    fn test_external_contract_write_back() {
        let manager = ProcessManager::new();
        let id = adopt_self(&manager, "io.smearor.Rotatable");

        // `set_*_property` covers externals: the desired merge feeds
        // the `RotationChanged` event the forwarder answers with a
        // `Properties.Set` on the recorded bus name.
        manager.set_rotation_property(id, None, RotationProperty::Rotation(90.0)).unwrap();
        assert_eq!(manager.get_rotation(id), Some(Rotation::from_degrees(90.0)));
        assert_eq!(manager.get_info(id).unwrap().config.rotation.as_ref().unwrap().rotation, Some(Rotation::from_degrees(90.0)));

        // Child-reported values mirror into the external's live report.
        manager
            .apply_rotation_report(id, None, RotationProperty::SupportedProperties(SupportedProperties::from(vec!["Rotation".to_string()])))
            .unwrap();
        assert_eq!(manager.get_info(id).unwrap().rotation_report.supported_properties, vec!["Rotation".to_string()]);

        manager.drop_external(&BusName::new("io.smearor.Rotatable"));
    }
}
