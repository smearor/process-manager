use crate::process::EventKind;
use crate::process::ExitCode;
use crate::process::ExitSignal;
use crate::process::InstanceId;
use crate::process::ProcessEventData;
use crate::process::ProcessExitEvent;
use crate::process::ProcessMetrics;
use crate::process::ProcessState;
use serde::Deserialize;
use serde::Serialize;
use smearor_presentation_model::PresentationProperty;
use smearor_rotation_model::RotationProperty;
use smearor_theme_model::StyleProperty;
use smearor_translucency_model::SurfaceProperty;
use std::os::unix::process::ExitStatusExt;

/// Lifecycle event published on the runtime's broadcast channel.
///
/// The variant identifies the transition; every variant carries a
/// [`ProcessEventData`] payload describing the affected process.
/// Interfaces subscribe to the whole stream and filter by
/// [`DomainEvent::kind`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[must_use]
pub enum DomainEvent {
    /// A process was spawned (appears in the snapshot for the first time).
    Spawned(ProcessEventData),

    /// A process reached the `Running` state - after spawn or restart.
    Running(ProcessEventData),

    /// A process exited cleanly (exit code `0`, no restart).
    Stopped(ProcessEventData),

    /// A process exited with a non-zero exit code or was killed by a signal.
    Crashed(ProcessEventData),

    /// A process entered `Restarting` - scheduled for automatic restart
    /// by the restart policy. A manual `Restart` command removes the old
    /// `ProcessId` and spawns a new one, which surfaces as
    /// `Stopped`/`Crashed` + `Spawned` instead.
    Restarted(ProcessEventData),

    /// A process reached the terminal `Failed` state.
    Failed(ProcessEventData),

    /// A signal was delivered to a process via a `SendSignal` command.
    SignalSent(ProcessEventData),

    /// One `io.smearor.Rotation1` property of a process changed via a
    /// `SetRotation`/`ReportRotation` command - `property` is the typed
    /// contract property including its new value (usually
    /// [`RotationProperty::Rotation`]); `data` carries the process
    /// context. Live attribute: the daemon forwards it to the running
    /// child and re-injects it as the matching `IO_SMEAROR_ROTATION_*`
    /// env on the next spawn.
    RotationChanged {
        /// The process context.
        data: ProcessEventData,
        /// The named instance the change applies to - `None` addresses
        /// the canonical contract surface.
        #[serde(default)]
        instance: Option<InstanceId>,
        /// The changed `io.smearor.Rotation1` property with its new value.
        property: RotationProperty,
    },

    /// One `io.smearor.Style1` property of a process changed via a
    /// `Set*`/`ReportStyle` command - `property` is the typed contract
    /// property including its new value; `data` carries the process
    /// context. Live attribute like [`Self::RotationChanged`]: the
    /// daemon forwards it to the running child and re-injects it as
    /// the matching `IO_SMEAROR_STYLE_*` env on the next spawn.
    StyleChanged {
        /// The process context.
        data: ProcessEventData,
        /// The named instance the change applies to - `None` addresses
        /// the canonical contract surface.
        #[serde(default)]
        instance: Option<InstanceId>,
        /// The changed `io.smearor.Style1` property with its new value.
        property: StyleProperty,
    },

    /// One `io.smearor.Surface1` property of a process changed via a
    /// `Set*`/`ReportSurface` command - same shape and semantics as
    /// [`Self::StyleChanged`], re-injected as the matching
    /// `IO_SMEAROR_SURFACE_*` env on the next spawn.
    SurfaceChanged {
        /// The process context.
        data: ProcessEventData,
        /// The named instance the change applies to - `None` addresses
        /// the canonical contract surface.
        #[serde(default)]
        instance: Option<InstanceId>,
        /// The changed `io.smearor.Surface1` property with its new value.
        property: SurfaceProperty,
    },

    /// One `io.smearor.Presentation1` property of a process changed via a
    /// `Set*`/`ReportPresentation` command - same shape and semantics as
    /// [`Self::SurfaceChanged`]; writable properties are re-injected as
    /// the matching `IO_SMEAROR_PRESENTATION_*` env on the next spawn,
    /// while read-only `IsLayer`/`Namespace` updates only refresh the
    /// mirrored live state.
    PresentationChanged {
        /// The process context.
        data: ProcessEventData,
        /// The named instance the change applies to - `None` addresses
        /// the canonical contract surface.
        #[serde(default)]
        instance: Option<InstanceId>,
        /// The changed `io.smearor.Presentation1` property with its new value.
        property: PresentationProperty,
    },

    /// A health check reported a running process as failed.
    ///
    /// Reserved for the health check feature - not emitted yet.
    HealthCheckFailed(ProcessEventData),

    /// A periodic `/proc` utilization sample - emitted on the
    /// runtime's metrics interval for every tracked process, so the
    /// CPU window spans the previous emission. Unlike the lifecycle
    /// variants it carries no state transition; volatile by design and
    /// never part of the snapshot fingerprint.
    Metrics {
        /// The process context.
        data: ProcessEventData,
        /// The latest utilization sample.
        metrics: ProcessMetrics,
    },
}

impl DomainEvent {
    /// The [`EventKind`] of this event.
    pub fn kind(&self) -> EventKind {
        match self {
            Self::Spawned(_) => EventKind::Spawned,
            Self::Running(_) => EventKind::Running,
            Self::Stopped(_) => EventKind::Stopped,
            Self::Crashed(_) => EventKind::Crashed,
            Self::Restarted(_) => EventKind::Restarted,
            Self::Failed(_) => EventKind::Failed,
            Self::SignalSent(_) => EventKind::SignalSent,
            Self::RotationChanged { .. } => EventKind::RotationChanged,
            Self::StyleChanged { .. } => EventKind::StyleChanged,
            Self::SurfaceChanged { .. } => EventKind::SurfaceChanged,
            Self::PresentationChanged { .. } => EventKind::PresentationChanged,
            Self::HealthCheckFailed(_) => EventKind::HealthCheckFailed,
            Self::Metrics { .. } => EventKind::Metrics,
        }
    }

    /// The process context carried by this event.
    pub fn data(&self) -> &ProcessEventData {
        match self {
            Self::Spawned(data)
            | Self::Running(data)
            | Self::Stopped(data)
            | Self::Crashed(data)
            | Self::Restarted(data)
            | Self::Failed(data)
            | Self::SignalSent(data)
            | Self::RotationChanged { data, .. }
            | Self::StyleChanged { data, .. }
            | Self::SurfaceChanged { data, .. }
            | Self::PresentationChanged { data, .. }
            | Self::HealthCheckFailed(data)
            | Self::Metrics { data, .. } => data,
        }
    }
}

impl From<&ProcessExitEvent> for DomainEvent {
    /// Translates a reaper [`ProcessExitEvent`] into the matching
    /// terminal domain event.
    ///
    /// `Stopped` maps to [`DomainEvent::Stopped`], `Failed` to
    /// [`DomainEvent::Failed`]; every other terminal state is reported as
    /// [`DomainEvent::Crashed`] since a process that exited did not stop
    /// cleanly unless the engine says so.
    fn from(event: &ProcessExitEvent) -> Self {
        let data = ProcessEventData {
            id: event.id,
            pid: event.pid,
            label: event.label.clone(),
            program_name: event.program_name.clone(),
            state: event.state,
            exit_code: event.exit_status.and_then(|status| status.code()).map(ExitCode::new),
            exit_signal: event.exit_status.and_then(|status| status.signal()).map(ExitSignal::new),
            signal: None,
        };
        match event.state {
            ProcessState::Stopped => Self::Stopped(data),
            ProcessState::Failed => Self::Failed(data),
            _ => Self::Crashed(data),
        }
    }
}
