use crate::discovery::ChildServices;
use crate::discovery::Owner;
use crate::discovery::ServiceMap;
use crate::listen::listen;
use futures_lite::StreamExt;
use process_manager_model::ProcessId;
use process_manager_model::ProcessInfo;
use process_manager_model::SmearorInterface;
use process_manager_runtime::ControlCommand;
use process_manager_runtime::EngineHandle;
use std::collections::HashMap;
use std::time::Duration;
use tokio::task::JoinHandle;
use tracing::debug;
use tracing::warn;
use zbus::Connection;
use zbus::fdo::DBusProxy;
use zbus::fdo::IntrospectableProxy;
use zbus::names::BusName;
use zbus::names::WellKnownName;

/// Watches the session bus for `io.smearor.*` service endpoints and
/// maintains the [`ServiceMap`] of managed processes.
///
/// The map is keyed by `ProcessId`, resolved by matching the owning
/// connection's PID (`GetConnectionUnixProcessID`) against the engine
/// snapshot - no cooperation from the child is needed. `forked`
/// children re-parented to a different PID stay undiscovered until the
/// app reports via `IO_SMEAROR_PROCESS_ID` (handled by the forwarding
/// layer, not this task).
pub struct Discovery {
    /// Session-bus connection shared with `serve` - zbus connections
    /// are cheap clones over one socket.
    connection: Connection,
    /// Runtime handle used to resolve owner PIDs to `ProcessId`s.
    handle: EngineHandle,
    /// The map this task maintains; cloned into the service for reads.
    map: ServiceMap,
    /// `PropertiesChanged` listener tasks per process, aborted when
    /// the endpoint re-scans, loses its name or stops serving smearor
    /// contracts - each listener feeds child-side writes back into
    /// the engine's desired state.
    watchers: HashMap<ProcessId, Vec<JoinHandle<()>>>,
}

impl Discovery {
    /// Creates the task bound to an existing connection; [`run`](Self::run) drives it.
    pub fn new(connection: Connection, handle: EngineHandle, map: ServiceMap) -> Self {
        Self {
            connection,
            handle,
            map,
            watchers: HashMap::new(),
        }
    }

    /// Seeds the map from `ListNames`, then follows `NameOwnerChanged`
    /// until the signal stream ends (connection closed or match removed).
    pub async fn run(mut self) {
        let dbus = match DBusProxy::new(&self.connection).await {
            Ok(proxy) => proxy,
            Err(error) => {
                warn!(%error, "service discovery cannot reach the session bus");
                return;
            }
        };
        match dbus.list_names().await {
            Ok(names) => {
                for name in &names {
                    self.rescan(&dbus, name.as_ref()).await;
                }
            }
            Err(error) => warn!(%error, "service discovery failed to list bus names"),
        }
        let mut changes = match dbus.receive_name_owner_changed().await {
            Ok(stream) => stream,
            Err(error) => {
                warn!(%error, "service discovery cannot subscribe to NameOwnerChanged");
                return;
            }
        };
        while let Some(signal) = changes.next().await {
            let Ok(args) = signal.args() else {
                continue;
            };
            if args.new_owner.is_none() {
                self.unwatch_bus_name(args.name.as_str());
                self.map.remove_bus_name(args.name.as_str());
                // A released name drops the adopted external - the
                // runtime emits its `Stopped` event from the removal.
                let _ = self.handle.try_send_command(ControlCommand::drop_external(args.name.as_str()));
            } else {
                self.rescan(&dbus, args.name).await;
            }
        }
        debug!("service discovery stopped (NameOwnerChanged stream closed)");
    }

    /// Re-evaluates one bus name: records the smearor contracts its
    /// owner serves - managed owners additionally get `PropertiesChanged`
    /// write-back watchers, foreign owners are adopted as external
    /// processes when the probe finds contracts.
    async fn rescan(&mut self, dbus: &DBusProxy<'_>, name: BusName<'_>) {
        let BusName::WellKnown(well_known) = name.clone() else {
            return;
        };
        let Some(owner) = self.resolve_settling(dbus, &well_known).await else {
            self.unwatch_bus_name(well_known.as_str());
            return;
        };
        // `adopt` returns its probe alongside the resolved owner - the
        // name is introspected exactly once either way.
        let (id, external, interfaces) = match owner {
            Owner::Known(id, external) => (id, external, self.probe_settling(&well_known).await),
            Owner::Foreign(pid) => {
                let Some(resolved) = self.adopt(&well_known, pid).await else {
                    // Nothing adoptable holds the name now - drop a
                    // stale claim (a non-smearor process may have
                    // taken over an adopted `io.smearor.*` name).
                    self.map.remove_bus_name(well_known.as_str());
                    let _ = self.handle.try_send_command(ControlCommand::drop_external(well_known.as_str()));
                    return;
                };
                resolved
            }
        };
        if interfaces.is_empty() {
            debug!(%id, bus_name = %well_known, "no smearor services found");
            // Only the recorded endpoint may clear the entry: a pid
            // can own further `io.smearor.*` names serving no
            // contracts (memod's `io.smearor.memo.Board` beside
            // `io.smearor.memo`), and their rescan must not wipe a
            // sibling name's discovered state.
            if self.map.clears_entry(id, &well_known) {
                self.unwatch(id);
                self.map.remove(id);
            }
            return;
        }
        debug!(%id, bus_name = %well_known, ?interfaces, "discovered smearor services");
        // Any prior holder's entry goes - the name has exactly one
        // owner, so whichever process records it now is authoritative.
        self.map.remove_bus_name(well_known.as_str());
        if external {
            // No write-back watchers for externals: there is no
            // recorded config the reports could mutate.
            self.map.insert(
                id,
                ChildServices {
                    bus_name: well_known.to_owned().into(),
                    interfaces,
                },
            );
            return;
        }
        // A managed child owns the name - clear a stale external
        // claim first (the name may have changed hands).
        let _ = self.handle.try_send_command(ControlCommand::drop_external(well_known.as_str()));
        self.unwatch(id);
        self.map.insert(
            id,
            ChildServices {
                bus_name: well_known.to_owned().into(),
                interfaces: interfaces.clone(),
            },
        );
        let watchers = interfaces
            .iter()
            .map(|interface| {
                let connection = self.connection.clone();
                let handle = self.handle.clone();
                let bus_name = well_known.to_owned();
                let interface = *interface;
                tokio::spawn(async move { listen(&connection, &handle, id, &bus_name, interface).await })
            })
            .collect();
        self.watchers.insert(id, watchers);
    }

    /// Adopts a foreign `io.smearor.*` name owner serving smearor
    /// contracts: hands `pid` to the engine (`AdoptExternal`) and
    /// returns the resolved `ProcessId`, the `external` flag (`false`
    /// when the pid landed on a managed child mid-respawn - the
    /// caller then walks the managed path) and the probed interfaces.
    /// `None` on every failure: the name serves no contracts, is not
    /// `io.smearor.*`, the engine rejected it or the runtime is
    /// shutting down.
    async fn adopt(&mut self, well_known: &WellKnownName<'_>, pid: u32) -> Option<(ProcessId, bool, Vec<SmearorInterface>)> {
        if !well_known.as_str().starts_with("io.smearor.") {
            return None;
        }
        let interfaces = self.probe_settling(well_known).await;
        if interfaces.is_empty() {
            return None;
        }
        let (command, reply) = ControlCommand::adopt_external(pid, well_known.as_str());
        if let Err(error) = self.handle.send_command(command).await {
            debug!(%error, bus_name = %well_known, "adoption command dropped - runtime shutting down");
            return None;
        }
        match reply.await {
            Ok(Ok((id, external))) => {
                debug!(%id, bus_name = %well_known, ?interfaces, external, "adopted smearor name owner");
                Some((id, external, interfaces))
            }
            Ok(Err(error)) => {
                debug!(bus_name = %well_known, %error, "external adoption failed");
                None
            }
            Err(_) => {
                debug!(bus_name = %well_known, "adoption reply dropped - runtime shutting down");
                None
            }
        }
    }

    /// Aborts every `PropertiesChanged` listener of `id`.
    fn unwatch(&mut self, id: ProcessId) {
        if let Some(watchers) = self.watchers.remove(&id) {
            for watcher in watchers {
                watcher.abort();
            }
        }
    }

    /// Aborts the listeners of whichever process currently owns
    /// `bus_name` in the map.
    fn unwatch_bus_name(&mut self, bus_name: &str) {
        let ids: Vec<ProcessId> = self.watchers.keys().copied().collect();
        for id in ids {
            if self.map.get(id).is_some_and(|services| services.bus_name.as_str() == bus_name) {
                self.unwatch(id);
            }
        }
    }

    /// pid -> `ProcessId` resolution, retried while the claim
    /// settles: a respawned child re-registers its bus name before
    /// the fingerprint-gated engine snapshot necessarily republishes
    /// the new pid, and the claim is stable - a single failed
    /// resolve would lose the process for the name's whole lifetime
    /// (no second `NameOwnerChanged` follows). Only `io.smearor.*`
    /// owners earn the settle budget; foreign name owners resolve in
    /// one pass and surface as [`Owner::Foreign`] for adoption.
    async fn resolve_settling(&self, dbus: &DBusProxy<'_>, bus_name: &WellKnownName<'_>) -> Option<Owner> {
        const ATTEMPTS: u32 = 5;
        let earns_settle = bus_name.as_str().starts_with("io.smearor.");
        for attempt in 1..=ATTEMPTS {
            let exhausted = attempt == ATTEMPTS || !earns_settle;
            match dbus.get_connection_unix_process_id(BusName::WellKnown(bus_name.clone())).await {
                Ok(pid) => match resolve_process_id(&self.handle.snapshot().state, pid) {
                    Some((id, external)) => return Some(Owner::Known(id, external)),
                    None if exhausted => return Some(Owner::Foreign(pid)),
                    None => {}
                },
                Err(_) if exhausted => return None,
                Err(_) => {}
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        None
    }

    /// Retries the introspection probe while the child is still
    /// registering its objects - name acquisition and `serve_at` are
    /// separate steps in the child's startup, so the first probe
    /// regularly races ahead of registration.
    async fn probe_settling(&self, bus_name: &WellKnownName<'_>) -> Vec<SmearorInterface> {
        const ATTEMPTS: u32 = 5;
        for attempt in 1..=ATTEMPTS {
            let interfaces = self.probe(bus_name).await;
            if !interfaces.is_empty() {
                return interfaces;
            }
            if attempt < ATTEMPTS {
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        }
        Vec::new()
    }

    /// Introspects every well-known `/io/smearor/*` path on `bus_name`
    /// and returns the contracts present.
    async fn probe(&self, bus_name: &WellKnownName<'_>) -> Vec<SmearorInterface> {
        let mut interfaces = Vec::new();
        for interface in SmearorInterface::ALL {
            if self.serves(bus_name, interface).await {
                interfaces.push(interface);
            }
        }
        interfaces
    }

    /// `true` when `bus_name` exposes `interface` at its fixed object
    /// path - any introspection error (no such object, no such method)
    /// counts as absent.
    async fn serves(&self, bus_name: &WellKnownName<'_>, interface: SmearorInterface) -> bool {
        let Ok(proxy) = IntrospectableProxy::builder(&self.connection)
            .destination(bus_name)
            .path(interface.object_path())
            .build()
            .await
        else {
            return false;
        };
        match proxy.introspect().await {
            Ok(xml) => xml.contains(interface.dbus_name()),
            Err(_) => false,
        }
    }
}

/// The `ProcessId` whose current incarnation owns `pid`, paired with
/// its `external` flag - `None` for foreign processes and during
/// restarts while no child is alive.
fn resolve_process_id(infos: &[ProcessInfo], pid: u32) -> Option<(ProcessId, bool)> {
    infos.iter().find(|info| info.pid == pid).map(|info| (info.id, info.external))
}

#[cfg(test)]
mod tests {
    use super::*;
    use process_manager_model::Label;
    use process_manager_model::ProcessConfig;
    use process_manager_model::ProcessState;
    use process_manager_model::SpawnSequence;
    use process_manager_model::SpawnedAt;
    use smearor_presentation_model::PresentationReport;
    use smearor_rotation_model::RotationReport;
    use smearor_theme_model::StyleReport;
    use smearor_translucency_model::SurfaceReport;
    use std::sync::Arc;

    fn info(id: u64, pid: u32) -> ProcessInfo {
        ProcessInfo {
            id: ProcessId::new(id),
            pid,
            program_name: "app".to_string(),
            label: Label::new("test"),
            terminate_on_exit: true,
            config: Arc::new(ProcessConfig::builder().command("app").build()),
            rotation: None,
            state: ProcessState::Running,
            spawn_sequence: SpawnSequence::new(0),
            spawned_at: Some(SpawnedAt::now()),
            restart_count: 0,
            capabilities: Vec::new(),
            rotation_report: RotationReport::default(),
            presentation_report: PresentationReport::default(),
            style_report: StyleReport::default(),
            surface_report: SurfaceReport::default(),
            external: false,
            bus_name: None,
        }
    }

    #[test]
    fn test_resolve_process_id() {
        let infos = vec![info(1, 1000), info(2, 2000)];
        assert_eq!(resolve_process_id(&infos, 2000), Some((ProcessId::new(2), false)));
        assert_eq!(resolve_process_id(&infos, 3000), None);
    }

    #[test]
    fn test_resolve_process_id_empty() {
        assert_eq!(resolve_process_id(&[], 1), None);
    }
}
