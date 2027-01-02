use crate::ControlCommand;
use crate::EngineHandle;
use crate::EngineSnapshot;
use crate::snapshot_fingerprint::SnapshotFingerprint;
use process_manager_engine::ContractProfileStore;
use process_manager_engine::ProcessManager;
use process_manager_engine::ProcessManagerError;
use process_manager_engine::ProfileStoreError;
use process_manager_model::ApplicationKey;
use process_manager_model::ContractProfile;
use process_manager_model::ContractProperty;
use process_manager_model::DomainEvent;
use process_manager_model::Label;
use process_manager_model::ProcessEventData;
use process_manager_model::ProcessExitEvent;
use process_manager_model::ProcessId;
use process_manager_model::ProcessInfo;
use process_manager_model::ProcessState;
use process_manager_model::ProfileName;
use process_manager_model::Signal;
use smearor_commons_daemon::RuntimeHub;
use smearor_commons_daemon::RuntimeLoop;
use std::collections::HashMap;
use std::sync::mpsc::Receiver;
use std::time::Duration;
use std::time::Instant;
use tracing::debug;

/// Default capacity of the broadcast domain-event channel.
///
/// Lagging receivers drop the oldest events (`RecvError::Lagged`); a full
/// channel never blocks the engine loop.
pub const EVENT_CHANNEL_CAPACITY: usize = 256;

/// Capacity of the control command channel back to the engine loop.
pub const COMMAND_CHANNEL_CAPACITY: usize = 32;

/// Interval between `/proc` utilization samples and the
/// `DomainEvent::Metrics` broadcasts carrying them - doubles as the
/// CPU delta window.
pub const METRICS_INTERVAL: Duration = Duration::from_secs(2);

/// Daemon-side runtime: owns the [`ProcessManager`], translates engine
/// activity into domain events and serves the control channel.
///
/// Created once per session; the cloneable [`EngineHandle`] is handed to
/// interface servers. [`EngineRuntime::run`] drives the loop - in the
/// daemon on a dedicated thread, embedded consumers may drive
/// [`EngineRuntime::pump`] from their own event loop.
///
/// # Event sources
///
/// - `Spawned`, `Running`, `Restarted` are derived by diffing consecutive
///   snapshots, so manual and restart-policy-driven transitions emit the
///   same events.
/// - `Stopped`, `Crashed`, `Failed` come from the reaper's
///   [`ProcessExitEvent`]s, which carry the exit status.
/// - `SignalSent` is emitted on command success since a signal produces
///   no state transition.
pub struct EngineRuntime {
    /// The managed engine - commands and snapshot queries are applied to it.
    manager: ProcessManager,
    /// Receiving half of the reaper's exit channel - exit events become
    /// domain events.
    exit_events: Receiver<ProcessExitEvent>,
    /// The engine-side half of the hub channels - events, snapshots and
    /// the control queue.
    hub: RuntimeHub<DomainEvent, EngineSnapshot, ControlCommand>,
    /// Process states of the last published snapshot - diffed against the
    /// next poll to derive transition events.
    last_states: HashMap<ProcessId, SnapshotFingerprint>,
    /// When `DomainEvent::Metrics` was last broadcast - throttles
    /// `/proc` sampling to `METRICS_INTERVAL`.
    last_metrics_emit: Option<Instant>,
    /// Shutdown flag set by [`ControlCommand::Shutdown`].
    shutdown: bool,
}

impl EngineRuntime {
    /// Creates the runtime around an existing [`ProcessManager`] and its
    /// reaper channel, returning the runtime and its consumer handle.
    ///
    /// `exit_events` is the receiving half of the channel passed to
    /// [`ProcessManager::with_reaper`]; events emitted there are
    /// translated into broadcast [`DomainEvent`]s.
    pub fn new(manager: ProcessManager, exit_events: Receiver<ProcessExitEvent>) -> (Self, EngineHandle) {
        let (hub, handle) = RuntimeHub::with_state_capacities(EVENT_CHANNEL_CAPACITY, COMMAND_CHANNEL_CAPACITY, Vec::new());
        let runtime = Self {
            manager,
            exit_events,
            hub,
            last_states: HashMap::new(),
            last_metrics_emit: None,
            shutdown: false,
        };
        (runtime, handle)
    }

    /// Creates the runtime with a [`ProcessManager::with_reaper`] engine,
    /// wiring the reaper's channel internally.
    ///
    /// Convenience for the daemon and embedded consumers that do not need
    /// a preconfigured manager.
    pub fn with_reaper(reaper_interval: Duration) -> Result<(Self, EngineHandle), ProcessManagerError> {
        let (exit_sender, exit_events) = std::sync::mpsc::channel();
        let manager = ProcessManager::with_reaper(reaper_interval, exit_sender)?;
        Ok(Self::new(manager, exit_events))
    }

    /// The underlying [`ProcessManager`] - e.g. for daemon startup
    /// registration before the loop starts.
    pub fn manager(&self) -> &ProcessManager {
        &self.manager
    }

    /// Mutable access to the underlying [`ProcessManager`] - the daemon
    /// installs its [`process_manager_engine::ContractProfileStore`]
    /// before the loop starts.
    pub fn manager_mut(&mut self) -> &mut ProcessManager {
        &mut self.manager
    }
}

/// The [`RuntimeLoop`] steps for the process manager - `pump`/`run` and
/// `drain_commands` come from the trait's default implementations.
impl RuntimeLoop for EngineRuntime {
    type Event = DomainEvent;
    type Snapshot = EngineSnapshot;
    type Command = ControlCommand;

    fn hub(&mut self) -> &mut RuntimeHub<DomainEvent, EngineSnapshot, ControlCommand> {
        &mut self.hub
    }

    fn is_shutdown(&self) -> bool {
        self.shutdown
    }

    /// Applies a single control command to the engine and answers its
    /// reply channel.
    fn handle_command(&mut self, command: ControlCommand) {
        match command {
            ControlCommand::Start { label, config, reply } => {
                let _ = reply.send(self.manager.start(label, &config));
            }
            ControlCommand::Stop { id, reply } => {
                let _ = reply.send(self.manager.stop(id));
            }
            ControlCommand::StopLabel { label, reply } => {
                let _ = reply.send(self.manager.stop_label(label));
            }
            ControlCommand::Restart { id, reply } => {
                let _ = reply.send(self.manager.restart(id));
            }
            ControlCommand::RestartLabel { label, reply } => {
                let _ = reply.send(self.manager.restart_label(label));
            }
            ControlCommand::SendSignal { id, signal, reply } => {
                let result = self.manager.send_signal(id, signal);
                if result.is_ok()
                    && let Some(info) = self.manager.get_info(id)
                {
                    self.emit_signal_sent(&info, signal);
                }
                let _ = reply.send(result);
            }
            ControlCommand::SendSignalLabel { label, signal, reply } => {
                let result = self.manager.send_signal_label(label.clone(), signal);
                if result.is_ok() {
                    for info in self.manager.get_by_label(label) {
                        self.emit_signal_sent(&info, signal);
                    }
                }
                let _ = reply.send(result);
            }
            ControlCommand::SetRotationProperty { id, instance, property, reply } => {
                let result = self.manager.set_rotation_property(id, instance.clone(), property.clone());
                if result.is_ok()
                    && let Some(info) = self.manager.get_info(id)
                {
                    self.hub.publish_event(DomainEvent::RotationChanged {
                        data: ProcessEventData::from(&info),
                        instance: instance.clone(),
                        property,
                    });
                }
                let _ = reply.send(result);
            }
            ControlCommand::SetRotationPropertyLabel {
                label,
                instance,
                property,
                reply,
            } => {
                let ids = self.manager.set_rotation_property_label(label, instance.clone(), property.clone());
                for id in &ids {
                    if let Some(info) = self.manager.get_info(*id) {
                        self.hub.publish_event(DomainEvent::RotationChanged {
                            data: ProcessEventData::from(&info),
                            instance: instance.clone(),
                            property: property.clone(),
                        });
                    }
                }
                let _ = reply.send(Ok(ids));
            }
            ControlCommand::SetStyleProperty { id, instance, property, reply } => {
                let result = self.manager.set_style_property(id, instance.clone(), property.clone());
                if result.is_ok()
                    && let Some(info) = self.manager.get_info(id)
                {
                    self.hub.publish_event(DomainEvent::StyleChanged {
                        data: ProcessEventData::from(&info),
                        instance: instance.clone(),
                        property,
                    });
                }
                let _ = reply.send(result);
            }
            ControlCommand::SetStylePropertyLabel {
                label,
                instance,
                property,
                reply,
            } => {
                let ids = self.manager.set_style_property_label(label, instance.clone(), property.clone());
                for id in &ids {
                    if let Some(info) = self.manager.get_info(*id) {
                        self.hub.publish_event(DomainEvent::StyleChanged {
                            data: ProcessEventData::from(&info),
                            instance: instance.clone(),
                            property: property.clone(),
                        });
                    }
                }
                let _ = reply.send(Ok(ids));
            }
            ControlCommand::SetSurfaceProperty { id, instance, property, reply } => {
                let result = self.manager.set_surface_property(id, instance.clone(), property.clone());
                if result.is_ok()
                    && let Some(info) = self.manager.get_info(id)
                {
                    self.hub.publish_event(DomainEvent::SurfaceChanged {
                        data: ProcessEventData::from(&info),
                        instance: instance.clone(),
                        property,
                    });
                }
                let _ = reply.send(result);
            }
            ControlCommand::SetSurfacePropertyLabel {
                label,
                instance,
                property,
                reply,
            } => {
                let ids = self.manager.set_surface_property_label(label, instance.clone(), property.clone());
                for id in &ids {
                    if let Some(info) = self.manager.get_info(*id) {
                        self.hub.publish_event(DomainEvent::SurfaceChanged {
                            data: ProcessEventData::from(&info),
                            instance: instance.clone(),
                            property: property.clone(),
                        });
                    }
                }
                let _ = reply.send(Ok(ids));
            }
            ControlCommand::SetPresentationProperty { id, instance, property, reply } => {
                let result = self.manager.set_presentation_property(id, instance.clone(), property.clone());
                if result.is_ok()
                    && let Some(info) = self.manager.get_info(id)
                {
                    self.hub.publish_event(DomainEvent::PresentationChanged {
                        data: ProcessEventData::from(&info),
                        instance: instance.clone(),
                        property,
                    });
                }
                let _ = reply.send(result);
            }
            ControlCommand::SetPresentationPropertyLabel {
                label,
                instance,
                property,
                reply,
            } => {
                let ids = self.manager.set_presentation_property_label(label, instance.clone(), property.clone());
                for id in &ids {
                    if let Some(info) = self.manager.get_info(*id) {
                        self.hub.publish_event(DomainEvent::PresentationChanged {
                            data: ProcessEventData::from(&info),
                            instance: instance.clone(),
                            property: property.clone(),
                        });
                    }
                }
                let _ = reply.send(Ok(ids));
            }
            // The child's `PropertiesChanged` ingest: reported values
            // only mirror into the live reports - desired state stays
            // untouched so nothing forwards a stale desired value back
            // to the child. Every report emits its `*Changed` event so
            // subscribers see child-initiated writes; for writable
            // properties the forwarder answers with a `Properties.Set`
            // of the reported value, which the child's setter no-ops
            // on (unchanged -> no notify -> no further
            // `PropertiesChanged`), keeping the loop closed.
            ControlCommand::ApplyRotationReport { id, instance, property } => {
                if self.manager.apply_rotation_report(id, instance.clone(), property.clone()).is_ok()
                    && let Some(info) = self.manager.get_info(id)
                {
                    self.hub.publish_event(DomainEvent::RotationChanged {
                        data: ProcessEventData::from(&info),
                        instance: instance.clone(),
                        property,
                    });
                }
            }
            ControlCommand::ApplyStyleReport { id, instance, property } => {
                if self.manager.apply_style_report(id, instance.clone(), property.clone()).is_ok()
                    && let Some(info) = self.manager.get_info(id)
                {
                    self.hub.publish_event(DomainEvent::StyleChanged {
                        data: ProcessEventData::from(&info),
                        instance: instance.clone(),
                        property,
                    });
                }
            }
            ControlCommand::ApplySurfaceReport { id, instance, property } => {
                if self.manager.apply_surface_report(id, instance.clone(), property.clone()).is_ok()
                    && let Some(info) = self.manager.get_info(id)
                {
                    self.hub.publish_event(DomainEvent::SurfaceChanged {
                        data: ProcessEventData::from(&info),
                        instance: instance.clone(),
                        property,
                    });
                }
            }
            ControlCommand::ApplyPresentationReport { id, instance, property } => {
                if self.manager.apply_presentation_report(id, instance.clone(), property.clone()).is_ok()
                    && let Some(info) = self.manager.get_info(id)
                {
                    self.hub.publish_event(DomainEvent::PresentationChanged {
                        data: ProcessEventData::from(&info),
                        instance: instance.clone(),
                        property,
                    });
                }
            }
            ControlCommand::AdoptExternal { pid, bus_name, reply } => {
                let _ = reply.send(self.manager.adopt_external(pid, bus_name));
            }
            ControlCommand::DropExternal { bus_name } => {
                // The adopted entry is gone with the bus name - report
                // it `Stopped` so subscribers refresh the list.
                if let Some(info) = self.manager.drop_external(&bus_name) {
                    self.hub.publish_event(DomainEvent::Stopped(ProcessEventData::from(&info)));
                }
            }
            ControlCommand::SaveContractProfile { id, name, reply } => {
                let result = self
                    .manager
                    .get_info(id)
                    .ok_or(ProcessManagerError::NotFound(id))
                    .and_then(|info| {
                        ContractProfile::capture(&info, name)
                            .map_err(ProfileStoreError::from)
                            .map_err(ProcessManagerError::from)
                    })
                    .and_then(|profile| self.profile_store().and_then(|store| store.save(&profile).map_err(ProcessManagerError::from)));
                let _ = reply.send(result);
            }
            ControlCommand::ApplyContractProfile { label, name, reply } => match self.load_contract_profile(&label, &name) {
                Ok(profile) => {
                    let ids: Vec<ProcessId> = self.manager.get_by_label(label).iter().map(|info| info.id).collect();
                    for id in &ids {
                        if let Ok(applied) = self.manager.apply_profile(*id, &profile) {
                            for property in applied {
                                self.publish_contract_property(*id, &property);
                            }
                        }
                    }
                    let _ = reply.send(Ok(ids));
                }
                Err(error) => {
                    let _ = reply.send(Err(error));
                }
            },
            ControlCommand::DeleteContractProfile { application, name, reply } => {
                let result = self
                    .profile_store()
                    .and_then(|store| store.delete(&application, &name).map_err(ProcessManagerError::from));
                let _ = reply.send(result);
            }
            ControlCommand::ListContractProfiles { application, reply } => {
                let result = self.profile_store().map(|store| store.list(&application));
                let _ = reply.send(result);
            }
            ControlCommand::GetContractProfile { application, name, reply } => {
                let result = self
                    .profile_store()
                    .and_then(|store| store.load(&application, &name).map_err(ProcessManagerError::from));
                let _ = reply.send(result);
            }
            ControlCommand::Shutdown => {
                self.shutdown = true;
            }
        }
    }

    /// Translates pending reaper exit events into domain events and
    /// broadcasts them.
    fn drain_engine_events(&mut self) {
        while let Ok(event) = self.exit_events.try_recv() {
            let domain_event = DomainEvent::from(&event);
            debug!("Runtime: emitting {} event for process {} ({})", event_kind_name(&domain_event), event.id, event.program_name);
            self.hub.publish_event(domain_event);
        }
        self.emit_metrics();
    }

    /// Rebuilds the snapshot from the engine, broadcasts transition
    /// events for new processes and state changes, then publishes the
    /// snapshot if the process set changed.
    fn publish_snapshot(&mut self) {
        let processes: Vec<ProcessInfo> = self.manager.ids().iter().filter_map(|id| self.manager.get_info(*id)).collect();
        let states: HashMap<ProcessId, SnapshotFingerprint> = processes.iter().map(|info| (info.id, SnapshotFingerprint::from(info))).collect();
        if states == self.last_states {
            return;
        }
        self.emit_transitions(&processes);
        self.last_states = states;
        self.hub.publish_state(processes);
    }
}

impl EngineRuntime {
    /// The daemon's contract-profile store or
    /// [`ProcessManagerError::ProfileStoreUnavailable`].
    fn profile_store(&self) -> Result<&ContractProfileStore, ProcessManagerError> {
        self.manager.profiles().ok_or(ProcessManagerError::ProfileStoreUnavailable)
    }

    /// Loads `<label>/<name>` from the profile store - the label doubles
    /// as the application directory key.
    fn load_contract_profile(&self, label: &Label, name: &ProfileName) -> Result<ContractProfile, ProcessManagerError> {
        let store = self.profile_store()?;
        let application = ApplicationKey::new(label.as_str()).map_err(ProfileStoreError::from)?;
        store.load(&application, name)?.ok_or_else(|| {
            ProcessManagerError::from(ProfileStoreError::NotFound {
                application,
                name: name.clone(),
            })
        })
    }

    /// Publishes the `*Changed` domain event matching `property`'s
    /// interface - the event half of `apply_profile`'s funnel ride.
    fn publish_contract_property(&mut self, id: ProcessId, property: &ContractProperty) {
        let Some(info) = self.manager.get_info(id) else {
            return;
        };
        let data = ProcessEventData::from(&info);
        match property {
            ContractProperty::Rotation(property) => {
                self.hub.publish_event(DomainEvent::RotationChanged {
                    data,
                    instance: None,
                    property: property.clone(),
                });
            }
            ContractProperty::Style(property) => {
                self.hub.publish_event(DomainEvent::StyleChanged {
                    data,
                    instance: None,
                    property: property.clone(),
                });
            }
            ContractProperty::Surface(property) => {
                self.hub.publish_event(DomainEvent::SurfaceChanged {
                    data,
                    instance: None,
                    property: property.clone(),
                });
            }
            ContractProperty::Presentation(property) => {
                self.hub.publish_event(DomainEvent::PresentationChanged {
                    data,
                    instance: None,
                    property: property.clone(),
                });
            }
        }
    }

    /// Samples `/proc` utilization for all managed processes once per
    /// `METRICS_INTERVAL` and broadcasts one [`DomainEvent::Metrics`]
    /// per process - the CPU delta window spans the previous emission.
    /// Volatile metrics stay off the snapshot fingerprint, so this is
    /// the only channel carrying them.
    fn emit_metrics(&mut self) {
        if self.last_metrics_emit.is_some_and(|emit| emit.elapsed() < METRICS_INTERVAL) {
            return;
        }
        self.last_metrics_emit = Some(Instant::now());
        for (info, metrics) in self.manager.sample_metrics() {
            self.hub.publish_event(DomainEvent::Metrics {
                data: ProcessEventData::from(&info),
                metrics,
            });
        }
    }

    /// Derives lifecycle transition events by diffing `processes` against
    /// the last published state map.
    ///
    /// Terminal transitions (`Stopped`, `Crashed`, `Failed`) are not
    /// derived here - the reaper's exit events cover them with exit
    /// status data.
    fn emit_transitions(&mut self, processes: &[ProcessInfo]) {
        for info in processes {
            match self.last_states.get(&info.id) {
                None => {
                    debug!("Runtime: emitting spawned for process {}", info.id);
                    self.hub.publish_event(DomainEvent::Spawned(ProcessEventData::from(info)));
                    if info.state == ProcessState::Running {
                        self.hub.publish_event(DomainEvent::Running(ProcessEventData::from(info)));
                    }
                }
                Some(previous) if previous.state != info.state => {
                    let event = match info.state {
                        ProcessState::Running => Some(DomainEvent::Running(ProcessEventData::from(info))),
                        ProcessState::Restarting => Some(DomainEvent::Restarted(ProcessEventData::from(info))),
                        _ => None,
                    };
                    if let Some(event) = event {
                        debug!("Runtime: emitting transition for process {}", info.id);
                        self.hub.publish_event(event);
                    }
                }
                _ => {}
            }
        }
    }

    /// Broadcasts a `SignalSent` event built from `info` - signals are
    /// emitted on command success since they produce no state transition.
    fn emit_signal_sent(&mut self, info: &ProcessInfo, signal: Signal) {
        let mut data = ProcessEventData::from(info);
        data.signal = Some(signal);
        self.hub.publish_event(DomainEvent::SignalSent(data));
    }
}

/// Human-readable name of a domain event's kind, for log messages.
fn event_kind_name(event: &DomainEvent) -> &'static str {
    match event {
        DomainEvent::Spawned(_) => "spawned",
        DomainEvent::Running(_) => "running",
        DomainEvent::Stopped(_) => "stopped",
        DomainEvent::Crashed(_) => "crashed",
        DomainEvent::Restarted(_) => "restarted",
        DomainEvent::Failed(_) => "failed",
        DomainEvent::SignalSent(_) => "signal-sent",
        DomainEvent::RotationChanged { .. } => "rotation-changed",
        DomainEvent::StyleChanged { .. } => "style-changed",
        DomainEvent::SurfaceChanged { .. } => "surface-changed",
        DomainEvent::PresentationChanged { .. } => "presentation-changed",
        DomainEvent::HealthCheckFailed(_) => "health-check-failed",
        DomainEvent::Metrics { .. } => "metrics",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CommandReply;
    use process_manager_engine::ProcessConfig;
    use process_manager_engine::StdioConfig;
    use process_manager_model::EventKind;
    use process_manager_model::ExitCode;
    use process_manager_model::InstanceId;
    use smearor_commons_daemon::DaemonSnapshotRevision;
    use smearor_commons_daemon::RuntimeLoop;
    use smearor_presentation_model::PresentationProperty;
    use smearor_translucency_model::SurfaceProperty;
    use std::thread;
    use std::time::Instant;
    use tokio::sync::broadcast;

    /// Compile-time guard: `ControlCommand` carries `oneshot` replies
    /// and cannot be `Clone`, yet interface servers each need their
    /// own handle clone - the hub's manual `Clone` impl must not
    /// regress to a `C: Clone` bound.
    #[allow(dead_code)]
    fn engine_handle_is_clone(handle: &EngineHandle) -> EngineHandle {
        handle.clone()
    }

    fn sleep_config() -> ProcessConfig {
        ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["0.5".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .terminate_on_exit(true)
            .build()
    }

    fn failing_config() -> ProcessConfig {
        ProcessConfig::builder()
            .command("false".to_string())
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .terminate_on_exit(true)
            .build()
    }

    /// Pumps the runtime until `condition` matches an event on the
    /// receiver or `timeout` elapses - returns the matched event.
    fn wait_for_event(runtime: &mut EngineRuntime, receiver: &mut broadcast::Receiver<DomainEvent>, kind: EventKind, timeout: Duration) -> DomainEvent {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            runtime.pump();
            while let Ok(event) = receiver.try_recv() {
                if event.kind() == kind {
                    return event;
                }
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("timed out waiting for {:?} event", kind);
    }

    #[test]
    fn new_runtime_exposes_empty_snapshot() {
        let (_runtime, handle) = EngineRuntime::with_reaper(Duration::from_millis(10)).unwrap();
        assert!(handle.snapshot().state.is_empty());
        assert_eq!(handle.snapshot().revision, DaemonSnapshotRevision::ZERO);
    }

    #[test]
    fn start_command_replies_with_id_and_emits_spawned() {
        let (mut runtime, handle) = EngineRuntime::with_reaper(Duration::from_millis(10)).unwrap();
        let mut receiver = handle.subscribe();

        let CommandReply { command, reply } = ControlCommand::start("test", sleep_config());
        handle.try_send_command(command).unwrap();
        runtime.pump();

        let id = reply.blocking_recv().unwrap().unwrap();
        assert!(handle.snapshot().state.iter().any(|info| info.id == id));

        let event = wait_for_event(&mut runtime, &mut receiver, EventKind::Spawned, Duration::from_secs(1));
        assert_eq!(event.data().id, id);
        assert_eq!(event.data().label, "test");
        assert_eq!(event.data().program_name, "sleep");
    }

    #[test]
    fn running_event_follows_spawned() {
        let (mut runtime, handle) = EngineRuntime::with_reaper(Duration::from_millis(10)).unwrap();
        let mut receiver = handle.subscribe();

        let CommandReply { command, reply } = ControlCommand::start("test", sleep_config());
        handle.try_send_command(command).unwrap();
        runtime.pump();
        let _ = reply.blocking_recv().unwrap().unwrap();

        let event = wait_for_event(&mut runtime, &mut receiver, EventKind::Running, Duration::from_secs(2));
        assert_eq!(event.data().state, ProcessState::Running);
    }

    #[test]
    fn crashed_exit_event_becomes_domain_event() {
        let (mut runtime, handle) = EngineRuntime::with_reaper(Duration::from_millis(10)).unwrap();
        let mut receiver = handle.subscribe();

        let _ = runtime.manager().start("test", &failing_config()).unwrap();

        let event = wait_for_event(&mut runtime, &mut receiver, EventKind::Crashed, Duration::from_secs(3));
        assert_eq!(event.data().program_name, "false");
        assert_ne!(event.data().exit_code, Some(ExitCode::new(0)));
    }

    #[test]
    fn stopped_exit_event_becomes_domain_event() {
        let (mut runtime, handle) = EngineRuntime::with_reaper(Duration::from_millis(10)).unwrap();
        let mut receiver = handle.subscribe();

        let _ = runtime.manager().start("test", &sleep_config()).unwrap();
        let _ = wait_for_event(&mut runtime, &mut receiver, EventKind::Running, Duration::from_secs(2));

        let event = wait_for_event(&mut runtime, &mut receiver, EventKind::Stopped, Duration::from_secs(3));
        assert_eq!(event.data().exit_code, Some(ExitCode::new(0)));
    }

    #[test]
    fn send_signal_emits_signal_sent() {
        let (mut runtime, handle) = EngineRuntime::with_reaper(Duration::from_millis(10)).unwrap();
        let mut receiver = handle.subscribe();

        let id = runtime.manager().start("test", &sleep_config()).unwrap();
        let _ = wait_for_event(&mut runtime, &mut receiver, EventKind::Running, Duration::from_secs(2));

        let CommandReply { command, reply } = ControlCommand::send_signal(id, Signal::Sigusr1);
        handle.try_send_command(command).unwrap();
        runtime.pump();
        reply.blocking_recv().unwrap().unwrap();

        let event = wait_for_event(&mut runtime, &mut receiver, EventKind::SignalSent, Duration::from_secs(1));
        assert_eq!(event.data().id, id);
        assert_eq!(event.data().signal, Some(Signal::Sigusr1));
    }

    #[test]
    fn shutdown_command_stops_run_loop() {
        let (mut runtime, handle) = EngineRuntime::with_reaper(Duration::from_millis(10)).unwrap();
        handle.try_send_command(ControlCommand::Shutdown).unwrap();

        runtime.run(Duration::from_millis(10));
        assert!(runtime.is_shutdown());
    }

    /// The child's `PropertiesChanged` ingest mirrors into the live
    /// report only: a reported writable property leaves desired state
    /// untouched but still emits its `*Changed` event (subscribers see
    /// child-initiated writes; the forwarded `Properties.Set` of the
    /// reported value no-ops on the child's setter), exactly like a
    /// reported read-only property.
    #[test]
    fn apply_report_never_touches_desired_state() {
        let (mut runtime, handle) = EngineRuntime::with_reaper(Duration::from_millis(10)).unwrap();
        let id = runtime.manager().start("test", &sleep_config()).unwrap();
        let mut receiver = handle.subscribe();

        // Writable report: desired stays empty, but the
        // `PresentationChanged` event still leaves the runtime.
        handle
            .try_send_command(ControlCommand::apply_presentation_report(id, None, PresentationProperty::OnAllWorkspaces(true)))
            .unwrap();
        let event = wait_for_event(&mut runtime, &mut receiver, EventKind::PresentationChanged, Duration::from_secs(1));
        assert_eq!(event.data().id, id);
        let info = runtime.manager().get_info(id).unwrap();
        assert!(info.config.presentation.is_none());

        // Read-only report: lands on the report mirror and still
        // emits `PresentationChanged` for live-state consumers.
        handle
            .try_send_command(ControlCommand::apply_presentation_report(id, None, PresentationProperty::IsLayer(true)))
            .unwrap();
        let event = wait_for_event(&mut runtime, &mut receiver, EventKind::PresentationChanged, Duration::from_secs(1));
        assert_eq!(event.data().id, id);
        let info = runtime.manager().get_info(id).unwrap();
        assert_eq!(info.presentation_report.is_layer, Some(true));
        assert!(info.config.presentation.is_none());

        // The desired-state path is unaffected: `set_*_property`
        // still merges into `config` and emits the event.
        let CommandReply { command, reply } = ControlCommand::set_presentation_property(id, PresentationProperty::OnAllWorkspaces(true));
        handle.try_send_command(command).unwrap();
        runtime.pump();
        reply.blocking_recv().unwrap().unwrap();
        let info = runtime.manager().get_info(id).unwrap();
        assert_eq!(info.config.presentation.as_ref().and_then(|config| config.on_all_workspaces), Some(true));
    }

    /// A report tagged with a named instance grows
    /// `info.instances[segment]` on first observation and leaves the
    /// canonical flat mirrors untouched - the bus is authoritative,
    /// not `config.instances`.
    #[test]
    fn instance_report_grows_instances_and_leaves_flat_untouched() {
        let (mut runtime, handle) = EngineRuntime::with_reaper(Duration::from_millis(10)).unwrap();
        let id = runtime.manager().start("test", &sleep_config()).unwrap();
        let mut receiver = handle.subscribe();

        let north = InstanceId::from_id("north").unwrap();
        handle
            .try_send_command(ControlCommand::apply_presentation_report(id, Some(north.clone()), PresentationProperty::IsLayer(true)))
            .unwrap();
        let event = wait_for_event(&mut runtime, &mut receiver, EventKind::PresentationChanged, Duration::from_secs(1));
        assert_eq!(event.data().id, id);

        let info = runtime.manager().get_info(id).unwrap();
        let instance = info.instance(&north).expect("first instance observation grows the entry");
        assert_eq!(instance.presentation_report.is_layer, Some(true));
        assert_eq!(info.presentation_report.is_layer, None);

        // Canonical reports keep landing on the flat fields.
        handle
            .try_send_command(ControlCommand::apply_presentation_report(id, None, PresentationProperty::IsLayer(false)))
            .unwrap();
        let _ = wait_for_event(&mut runtime, &mut receiver, EventKind::PresentationChanged, Duration::from_secs(1));
        let info = runtime.manager().get_info(id).unwrap();
        assert_eq!(info.presentation_report.is_layer, Some(false));
        assert_eq!(info.instance(&north).unwrap().presentation_report.is_layer, Some(true));
    }

    #[test]
    fn instance_set_command_event_carries_the_segment() {
        let (mut runtime, handle) = EngineRuntime::with_reaper(Duration::from_millis(10)).unwrap();
        let id = runtime.manager().start("test", &sleep_config()).unwrap();
        let mut receiver = handle.subscribe();
        let north = InstanceId::from_id("north").unwrap();

        let CommandReply { command, reply: _ } = ControlCommand::set_surface_property_at(id, Some(north.clone()), SurfaceProperty::Hidden(true));
        handle.try_send_command(command).unwrap();
        let event = wait_for_event(&mut runtime, &mut receiver, EventKind::SurfaceChanged, Duration::from_secs(1));
        match event {
            DomainEvent::SurfaceChanged { instance, .. } => assert_eq!(instance, Some(north)),
            other => panic!("expected SurfaceChanged, got {other:?}"),
        }
    }
}
