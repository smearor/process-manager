use super::Reply;
use super::ReplyReceiver;
use process_manager_engine::ProcessConfig;
use process_manager_engine::StopManyError;
use process_manager_model::ApplicationKey;
use process_manager_model::BusName;
use process_manager_model::ContractProfile;
use process_manager_model::InstanceId;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::ProfileName;
use process_manager_model::Signal;
use smearor_presentation_model::PresentationProperty;
use smearor_rotation_model::RotationProperty;
use smearor_theme_model::StyleProperty;
use smearor_translucency_model::SurfaceProperty;

/// Control command sent by an interface to the runtime's engine loop.
///
/// Commands are drained once per iteration by [`crate::EngineRuntime::run`]
/// and applied to the [`process_manager_engine::ProcessManager`]; variants
/// with a `reply` channel answer the caller with the engine operation's
/// result.
#[derive(Debug)]
pub enum ControlCommand {
    /// Start a new process under `label` with `config`.
    Start {
        /// The label grouping the process.
        label: Label,
        /// The configuration the process is spawned with - boxed:
        /// `ProcessConfig` is large; boxing keeps `ControlCommand` small
        /// for the channel.
        config: Box<ProcessConfig>,
        /// Receives the new `ProcessId` on success.
        reply: Reply<ProcessId>,
    },
    /// Stop a single process - signals and waits for termination.
    Stop {
        /// The process to stop.
        id: ProcessId,
        /// Receives the stop result.
        reply: Reply<()>,
    },
    /// Stop all processes running under `label`.
    StopLabel {
        /// The label whose processes are stopped.
        label: Label,
        /// Receives the stop result.
        reply: Reply<()>,
    },
    /// Restart a single process - replies with the new `ProcessId`.
    Restart {
        /// The process to restart.
        id: ProcessId,
        /// Receives the new `ProcessId` on success.
        reply: Reply<ProcessId>,
    },
    /// Restart all processes under `label` - replies with the new IDs.
    RestartLabel {
        /// The label whose processes are restarted.
        label: Label,
        /// Receives the new `ProcessId`s on success.
        reply: Reply<Vec<ProcessId>>,
    },
    /// Deliver `signal` to a process - emits a `SignalSent` domain event.
    SendSignal {
        /// The process to signal.
        id: ProcessId,
        /// The signal to deliver.
        signal: Signal,
        /// Receives the signal result.
        reply: Reply<()>,
    },
    /// Deliver `signal` to all processes under `label` - emits one
    /// `SignalSent` domain event per process.
    SendSignalLabel {
        /// The label whose processes are signalled.
        label: Label,
        /// The signal to deliver.
        signal: Signal,
        /// Receives the signal result.
        reply: Reply<(), StopManyError>,
    },
    /// Apply one `io.smearor.Rotation1` property to a process's desired
    /// state - emits a `RotationChanged` domain event on success.
    /// [`RotationProperty::Rotation`] covers the `SetRotation` case.
    SetRotationProperty {
        /// The process to update.
        id: ProcessId,
        /// The named instance to write - `None` targets the canonical
        /// contract surface.
        instance: Option<InstanceId>,
        /// The `io.smearor.Rotation1` property with its new value.
        property: RotationProperty,
        /// Receives the result.
        reply: Reply<()>,
    },
    /// Apply one `io.smearor.Rotation1` property to the desired state
    /// of every process under `label` - emits one `RotationChanged`
    /// domain event per process and replies with the affected
    /// `ProcessId`s.
    SetRotationPropertyLabel {
        /// The label whose processes are updated.
        label: Label,
        /// The named instance to write on each labelled process -
        /// `None` targets the canonical contract surface.
        instance: Option<InstanceId>,
        /// The `io.smearor.Rotation1` property with its new value.
        property: RotationProperty,
        /// Receives the affected `ProcessId`s.
        reply: Reply<Vec<ProcessId>>,
    },
    /// Apply one `io.smearor.Style1` property to a process's desired
    /// state - emits a `StyleChanged` domain event on success.
    SetStyleProperty {
        /// The process to update.
        id: ProcessId,
        /// The named instance to write - `None` targets the canonical
        /// contract surface.
        instance: Option<InstanceId>,
        /// The `io.smearor.Style1` property with its new value.
        property: StyleProperty,
        /// Receives the outcome - `NotFound` when `id` is unmanaged.
        reply: Reply<()>,
    },
    /// Apply one `io.smearor.Style1` property to the desired state of
    /// every process under `label` - emits one `StyleChanged` domain
    /// event per process.
    SetStylePropertyLabel {
        /// The label whose processes are updated.
        label: Label,
        /// The named instance to write on each labelled process -
        /// `None` targets the canonical contract surface.
        instance: Option<InstanceId>,
        /// The `io.smearor.Style1` property with its new value.
        property: StyleProperty,
        /// Receives the `ProcessId`s whose config changed.
        reply: Reply<Vec<ProcessId>>,
    },
    /// Apply one `io.smearor.Surface1` property to a process's desired
    /// state - emits a `SurfaceChanged` domain event on success.
    SetSurfaceProperty {
        /// The process to update.
        id: ProcessId,
        /// The named instance to write - `None` targets the canonical
        /// contract surface.
        instance: Option<InstanceId>,
        /// The `io.smearor.Surface1` property with its new value.
        property: SurfaceProperty,
        /// Receives the outcome - `NotFound` when `id` is unmanaged.
        reply: Reply<()>,
    },
    /// Apply one `io.smearor.Surface1` property to the desired state
    /// of every process under `label` - emits one `SurfaceChanged`
    /// domain event per process.
    SetSurfacePropertyLabel {
        /// The label whose processes are updated.
        label: Label,
        /// The named instance to write on each labelled process -
        /// `None` targets the canonical contract surface.
        instance: Option<InstanceId>,
        /// The `io.smearor.Surface1` property with its new value.
        property: SurfaceProperty,
        /// Receives the `ProcessId`s whose config changed.
        reply: Reply<Vec<ProcessId>>,
    },
    /// Apply one `io.smearor.Presentation1` property to a process's
    /// desired state - emits a `PresentationChanged` domain event on
    /// success.
    SetPresentationProperty {
        /// The process to update.
        id: ProcessId,
        /// The named instance to write - `None` targets the canonical
        /// contract surface.
        instance: Option<InstanceId>,
        /// The `io.smearor.Presentation1` property with its new value.
        property: PresentationProperty,
        /// Receives the outcome - `NotFound` when `id` is unmanaged.
        reply: Reply<()>,
    },
    /// Apply one `io.smearor.Presentation1` property to the desired
    /// state of every process under `label` - emits one
    /// `PresentationChanged` domain event per process.
    SetPresentationPropertyLabel {
        /// The label whose processes are updated.
        label: Label,
        /// The named instance to write on each labelled process -
        /// `None` targets the canonical contract surface.
        instance: Option<InstanceId>,
        /// The `io.smearor.Presentation1` property with its new value.
        property: PresentationProperty,
        /// Receives the `ProcessId`s whose config changed.
        reply: Reply<Vec<ProcessId>>,
    },
    /// Apply one reported `io.smearor.Rotation1` property to the
    /// process's live report mirror - the child's `PropertiesChanged`
    /// ingest, which never touches desired state and never echoes a
    /// `Properties.Set` back. A `RotationChanged` domain event is
    /// emitted only for read-only properties.
    ApplyRotationReport {
        /// The process the report belongs to.
        id: ProcessId,
        /// `None` = the canonical endpoint's report; `Some` = the
        /// named instance the `PropertiesChanged` arrived on.
        instance: Option<InstanceId>,
        /// The `io.smearor.Rotation1` property the child reported.
        property: RotationProperty,
    },
    /// Apply one reported `io.smearor.Style1` property to the
    /// process's live report mirror. Same semantics as
    /// [`ControlCommand::ApplyRotationReport`].
    ApplyStyleReport {
        /// The process the report belongs to.
        id: ProcessId,
        /// `None` = the canonical endpoint's report; `Some` = the
        /// named instance the `PropertiesChanged` arrived on.
        instance: Option<InstanceId>,
        /// The `io.smearor.Style1` property the child reported.
        property: StyleProperty,
    },
    /// Apply one reported `io.smearor.Surface1` property to the
    /// process's live report mirror. Same semantics as
    /// [`ControlCommand::ApplyRotationReport`].
    ApplySurfaceReport {
        /// The process the report belongs to.
        id: ProcessId,
        /// `None` = the canonical endpoint's report; `Some` = the
        /// named instance the `PropertiesChanged` arrived on.
        instance: Option<InstanceId>,
        /// The `io.smearor.Surface1` property the child reported.
        property: SurfaceProperty,
    },
    /// Apply one reported `io.smearor.Presentation1` property to the
    /// process's live report mirror. Same semantics as
    /// [`ControlCommand::ApplyRotationReport`].
    ApplyPresentationReport {
        /// The process the report belongs to.
        id: ProcessId,
        /// `None` = the canonical endpoint's report; `Some` = the
        /// named instance the `PropertiesChanged` arrived on.
        instance: Option<InstanceId>,
        /// The `io.smearor.Presentation1` property the child reported.
        property: PresentationProperty,
    },
    /// Adopt a discovered external process - a smearor app not spawned
    /// by the manager that owns `bus_name` on the session bus. Replies
    /// with the `ProcessId` assigned (idempotent on `(bus_name, pid)`).
    AdoptExternal {
        /// The bus-name owner's PID (`GetConnectionUnixProcessID`).
        pid: u32,
        /// The well-known bus name the process was discovered under.
        bus_name: BusName,
        /// Receives the resolved `ProcessId` paired with the
        /// `external` flag (`false` when the pid resolved onto a
        /// managed child mid-respawn).
        reply: Reply<(ProcessId, bool)>,
    },
    /// Drop an adopted external - the bus name was released or taken
    /// over by a managed process. Fire-and-forget like the report
    /// ingests; the runtime emits the `Stopped` event on removal.
    DropExternal {
        /// The released well-known bus name.
        bus_name: BusName,
    },
    /// Capture the four desired `*Config` sections of process `id` as a
    /// named contract profile under the process's label - the profile
    /// file lands in the daemon's profile store.
    SaveContractProfile {
        /// The process whose desired contract state is captured.
        id: ProcessId,
        /// The profile's name within the process's application directory.
        name: ProfileName,
        /// Receives the save result.
        reply: Reply<()>,
    },
    /// Apply the contract profile `<label>/<name>` to every process
    /// running under `label` - each profile property flows through the
    /// `set_*_property` path and emits its `*Changed` domain event.
    /// Profiles address applications, not process instances, so the
    /// label fan-out is intentional.
    ApplyContractProfile {
        /// The label selecting both the profile's application
        /// directory and the target processes.
        label: Label,
        /// The profile's name within the application directory.
        name: ProfileName,
        /// Receives the `ProcessId`s the profile applied to.
        reply: Reply<Vec<ProcessId>>,
    },
    /// Delete the contract profile `<application>/<name>` - replies
    /// `true` when a file was removed.
    DeleteContractProfile {
        /// The application directory the profile lives under.
        application: ApplicationKey,
        /// The profile's name.
        name: ProfileName,
        /// Receives whether a file was removed.
        reply: Reply<bool>,
    },
    /// List the contract profiles stored under `application`.
    ListContractProfiles {
        /// The application directory to list.
        application: ApplicationKey,
        /// Receives the stored profiles.
        reply: Reply<Vec<ContractProfile>>,
    },
    /// Load the contract profile `<application>/<name>` - `Ok(None)`
    /// when it does not exist.
    GetContractProfile {
        /// The application directory the profile lives under.
        application: ApplicationKey,
        /// The profile's name.
        name: ProfileName,
        /// Receives the stored profile.
        reply: Reply<Option<ContractProfile>>,
    },
    /// Shut the runtime down - the loop exits and the engine drops,
    /// terminating processes marked `terminate_on_exit`.
    Shutdown,
}

impl ControlCommand {
    /// Creates a [`ControlCommand::Start`] command and the receiving half
    /// of its reply channel.
    pub fn start<L: Into<Label>>(label: L, config: ProcessConfig) -> (Self, ReplyReceiver<ProcessId>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (
            Self::Start {
                label: label.into(),
                config: Box::new(config),
                reply,
            },
            receiver,
        )
    }

    /// Creates a [`ControlCommand::Stop`] command and the receiving half
    /// of its reply channel.
    pub fn stop(id: ProcessId) -> (Self, ReplyReceiver<()>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::Stop { id, reply }, receiver)
    }

    /// Creates a [`ControlCommand::StopLabel`] command and the receiving
    /// half of its reply channel.
    pub fn stop_label<L: Into<Label>>(label: L) -> (Self, ReplyReceiver<()>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::StopLabel { label: label.into(), reply }, receiver)
    }

    /// Creates a [`ControlCommand::Restart`] command and the receiving
    /// half of its reply channel.
    pub fn restart(id: ProcessId) -> (Self, ReplyReceiver<ProcessId>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::Restart { id, reply }, receiver)
    }

    /// Creates a [`ControlCommand::RestartLabel`] command and the
    /// receiving half of its reply channel.
    pub fn restart_label<L: Into<Label>>(label: L) -> (Self, ReplyReceiver<Vec<ProcessId>>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::RestartLabel { label: label.into(), reply }, receiver)
    }

    /// Creates a [`ControlCommand::SendSignal`] command and the receiving
    /// half of its reply channel.
    pub fn send_signal(id: ProcessId, signal: Signal) -> (Self, ReplyReceiver<()>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::SendSignal { id, signal, reply }, receiver)
    }

    /// Creates a [`ControlCommand::SetRotationProperty`] command and the
    /// receiving half of its reply channel.
    pub fn set_rotation_property(id: ProcessId, property: RotationProperty) -> (Self, ReplyReceiver<()>) {
        Self::set_rotation_property_at(id, None, property)
    }

    /// Creates a [`ControlCommand::SetRotationProperty`] command
    /// addressed at a named instance (`None` = canonical contract
    /// surface) and the receiving half of its reply channel.
    pub fn set_rotation_property_at(id: ProcessId, instance: Option<InstanceId>, property: RotationProperty) -> (Self, ReplyReceiver<()>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::SetRotationProperty { id, instance, property, reply }, receiver)
    }

    /// Creates a [`ControlCommand::SetRotationPropertyLabel`] command
    /// and the receiving half of its reply channel.
    pub fn set_rotation_property_label<L: Into<Label>>(label: L, property: RotationProperty) -> (Self, ReplyReceiver<Vec<ProcessId>>) {
        Self::set_rotation_property_label_at(label, None, property)
    }

    /// Creates a [`ControlCommand::SetRotationPropertyLabel`] command
    /// addressed at a named instance (`None` = canonical contract
    /// surface) of every labelled process and the receiving half of
    /// its reply channel.
    pub fn set_rotation_property_label_at<L: Into<Label>>(
        label: L,
        instance: Option<InstanceId>,
        property: RotationProperty,
    ) -> (Self, ReplyReceiver<Vec<ProcessId>>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (
            Self::SetRotationPropertyLabel {
                label: label.into(),
                instance,
                property,
                reply,
            },
            receiver,
        )
    }

    /// Creates a [`ControlCommand::SendSignalLabel`] command and the
    /// receiving half of its reply channel.
    pub fn send_signal_label<L: Into<Label>>(label: L, signal: Signal) -> (Self, ReplyReceiver<(), StopManyError>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (
            Self::SendSignalLabel {
                label: label.into(),
                signal,
                reply,
            },
            receiver,
        )
    }

    /// Creates a [`ControlCommand::SetStyleProperty`] command and the
    /// receiving half of its reply channel.
    pub fn set_style_property(id: ProcessId, property: StyleProperty) -> (Self, ReplyReceiver<()>) {
        Self::set_style_property_at(id, None, property)
    }

    /// Creates a [`ControlCommand::SetStyleProperty`] command
    /// addressed at a named instance (`None` = canonical contract
    /// surface) and the receiving half of its reply channel.
    pub fn set_style_property_at(id: ProcessId, instance: Option<InstanceId>, property: StyleProperty) -> (Self, ReplyReceiver<()>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::SetStyleProperty { id, instance, property, reply }, receiver)
    }

    /// Creates a [`ControlCommand::SetStylePropertyLabel`] command and
    /// the receiving half of its reply channel.
    pub fn set_style_property_label<L: Into<Label>>(label: L, property: StyleProperty) -> (Self, ReplyReceiver<Vec<ProcessId>>) {
        Self::set_style_property_label_at(label, None, property)
    }

    /// Creates a [`ControlCommand::SetStylePropertyLabel`] command
    /// addressed at a named instance (`None` = canonical contract
    /// surface) of every labelled process and the receiving half of
    /// its reply channel.
    pub fn set_style_property_label_at<L: Into<Label>>(
        label: L,
        instance: Option<InstanceId>,
        property: StyleProperty,
    ) -> (Self, ReplyReceiver<Vec<ProcessId>>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (
            Self::SetStylePropertyLabel {
                label: label.into(),
                instance,
                property,
                reply,
            },
            receiver,
        )
    }

    /// Creates a [`ControlCommand::SetSurfaceProperty`] command and the
    /// receiving half of its reply channel.
    pub fn set_surface_property(id: ProcessId, property: SurfaceProperty) -> (Self, ReplyReceiver<()>) {
        Self::set_surface_property_at(id, None, property)
    }

    /// Creates a [`ControlCommand::SetSurfaceProperty`] command
    /// addressed at a named instance (`None` = canonical contract
    /// surface) and the receiving half of its reply channel.
    pub fn set_surface_property_at(id: ProcessId, instance: Option<InstanceId>, property: SurfaceProperty) -> (Self, ReplyReceiver<()>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::SetSurfaceProperty { id, instance, property, reply }, receiver)
    }

    /// Creates a [`ControlCommand::SetSurfacePropertyLabel`] command and
    /// the receiving half of its reply channel.
    pub fn set_surface_property_label<L: Into<Label>>(label: L, property: SurfaceProperty) -> (Self, ReplyReceiver<Vec<ProcessId>>) {
        Self::set_surface_property_label_at(label, None, property)
    }

    /// Creates a [`ControlCommand::SetSurfacePropertyLabel`] command
    /// addressed at a named instance (`None` = canonical contract
    /// surface) of every labelled process and the receiving half of
    /// its reply channel.
    pub fn set_surface_property_label_at<L: Into<Label>>(
        label: L,
        instance: Option<InstanceId>,
        property: SurfaceProperty,
    ) -> (Self, ReplyReceiver<Vec<ProcessId>>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (
            Self::SetSurfacePropertyLabel {
                label: label.into(),
                instance,
                property,
                reply,
            },
            receiver,
        )
    }

    /// Creates a [`ControlCommand::SetPresentationProperty`] command and
    /// the receiving half of its reply channel.
    pub fn set_presentation_property(id: ProcessId, property: PresentationProperty) -> (Self, ReplyReceiver<()>) {
        Self::set_presentation_property_at(id, None, property)
    }

    /// Creates a [`ControlCommand::SetPresentationProperty`] command
    /// addressed at a named instance (`None` = canonical contract
    /// surface) and the receiving half of its reply channel.
    pub fn set_presentation_property_at(id: ProcessId, instance: Option<InstanceId>, property: PresentationProperty) -> (Self, ReplyReceiver<()>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::SetPresentationProperty { id, instance, property, reply }, receiver)
    }

    /// Creates a [`ControlCommand::SetPresentationPropertyLabel`]
    /// command and the receiving half of its reply channel.
    pub fn set_presentation_property_label<L: Into<Label>>(label: L, property: PresentationProperty) -> (Self, ReplyReceiver<Vec<ProcessId>>) {
        Self::set_presentation_property_label_at(label, None, property)
    }

    /// Creates a [`ControlCommand::SetPresentationPropertyLabel`]
    /// command addressed at a named instance (`None` = canonical
    /// contract surface) of every labelled process and the receiving
    /// half of its reply channel.
    pub fn set_presentation_property_label_at<L: Into<Label>>(
        label: L,
        instance: Option<InstanceId>,
        property: PresentationProperty,
    ) -> (Self, ReplyReceiver<Vec<ProcessId>>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (
            Self::SetPresentationPropertyLabel {
                label: label.into(),
                instance,
                property,
                reply,
            },
            receiver,
        )
    }

    /// Creates a [`ControlCommand::ApplyRotationReport`] command - the
    /// child's `PropertiesChanged` ingest carries no reply channel;
    /// `instance` selects the named-instance mirror (`None` =
    /// canonical).
    pub fn apply_rotation_report(id: ProcessId, instance: Option<InstanceId>, property: RotationProperty) -> Self {
        Self::ApplyRotationReport { id, instance, property }
    }

    /// Creates a [`ControlCommand::ApplyStyleReport`] command.
    pub fn apply_style_report(id: ProcessId, instance: Option<InstanceId>, property: StyleProperty) -> Self {
        Self::ApplyStyleReport { id, instance, property }
    }

    /// Creates a [`ControlCommand::ApplySurfaceReport`] command.
    pub fn apply_surface_report(id: ProcessId, instance: Option<InstanceId>, property: SurfaceProperty) -> Self {
        Self::ApplySurfaceReport { id, instance, property }
    }

    /// Creates a [`ControlCommand::ApplyPresentationReport`] command.
    pub fn apply_presentation_report(id: ProcessId, instance: Option<InstanceId>, property: PresentationProperty) -> Self {
        Self::ApplyPresentationReport { id, instance, property }
    }

    /// Creates a [`ControlCommand::AdoptExternal`] command and the
    /// receiving half of its reply channel.
    pub fn adopt_external(pid: u32, bus_name: impl Into<BusName>) -> (Self, ReplyReceiver<(ProcessId, bool)>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (
            Self::AdoptExternal {
                pid,
                bus_name: bus_name.into(),
                reply,
            },
            receiver,
        )
    }

    /// Creates a [`ControlCommand::DropExternal`] command - the bus
    /// release notice carries no reply channel.
    pub fn drop_external(bus_name: impl Into<BusName>) -> Self {
        Self::DropExternal { bus_name: bus_name.into() }
    }

    /// Creates a [`ControlCommand::SaveContractProfile`] command and
    /// the receiving half of its reply channel.
    pub fn save_contract_profile(id: ProcessId, name: ProfileName) -> (Self, ReplyReceiver<()>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::SaveContractProfile { id, name, reply }, receiver)
    }

    /// Creates a [`ControlCommand::ApplyContractProfile`] command and
    /// the receiving half of its reply channel.
    pub fn apply_contract_profile<L: Into<Label>>(label: L, name: ProfileName) -> (Self, ReplyReceiver<Vec<ProcessId>>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (
            Self::ApplyContractProfile {
                label: label.into(),
                name,
                reply,
            },
            receiver,
        )
    }

    /// Creates a [`ControlCommand::DeleteContractProfile`] command and
    /// the receiving half of its reply channel.
    pub fn delete_contract_profile(application: ApplicationKey, name: ProfileName) -> (Self, ReplyReceiver<bool>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::DeleteContractProfile { application, name, reply }, receiver)
    }

    /// Creates a [`ControlCommand::ListContractProfiles`] command and
    /// the receiving half of its reply channel.
    pub fn list_contract_profiles(application: ApplicationKey) -> (Self, ReplyReceiver<Vec<ContractProfile>>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::ListContractProfiles { application, reply }, receiver)
    }

    /// Creates a [`ControlCommand::GetContractProfile`] command and the
    /// receiving half of its reply channel.
    pub fn get_contract_profile(application: ApplicationKey, name: ProfileName) -> (Self, ReplyReceiver<Option<ContractProfile>>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::GetContractProfile { application, name, reply }, receiver)
    }
}
