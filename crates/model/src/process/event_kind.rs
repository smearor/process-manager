use serde::Deserialize;
use serde::Serialize;

/// The kind of a [`crate::process::DomainEvent`].
///
/// Unit enum mirroring the `DomainEvent` variants - lets interface
/// consumers filter the broadcast stream by event kind without matching
/// on the payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
pub enum EventKind {
    /// A process was spawned.
    Spawned,
    /// A process reached the `Running` state.
    Running,
    /// A process exited cleanly.
    Stopped,
    /// A process exited with a non-zero exit code or by signal.
    Crashed,
    /// A process was restarted.
    Restarted,
    /// A process reached the terminal `Failed` state.
    Failed,
    /// A signal was delivered to a process.
    SignalSent,
    /// A process's view rotation changed via `SetRotation`.
    RotationChanged,
    /// An `io.smearor.Style1` property changed via a `Set*`/`ReportStyle`
    /// command.
    StyleChanged,
    /// An `io.smearor.Surface1` property changed via a `Set*`/
    /// `ReportSurface` command.
    SurfaceChanged,
    /// An `io.smearor.Presentation1` property changed via a `Set*`/
    /// `ReportPresentation` command.
    PresentationChanged,
    /// A health check reported a process as failed.
    HealthCheckFailed,
    /// A periodic `/proc` utilization sample for a process - emitted
    /// on the runtime's metrics interval, not on a state transition.
    Metrics,
    /// Synthetic kind emitted by interfaces when the broadcast stream
    /// lagged - never produced by the engine itself.
    Lagged,
}
