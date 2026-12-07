use crate::config::Label;
use crate::process::ExitCode;
use crate::process::ExitSignal;
use crate::process::ProcessId;
use crate::process::ProcessInfo;
use crate::process::ProcessState;
use crate::signal::Signal;
use serde::Deserialize;
use serde::Serialize;

/// Process context carried by every [`crate::process::DomainEvent`].
///
/// A uniform payload for all event kinds; the fields specific to a
/// transition (`exit_code`, `exit_signal`, `signal`) are `None` when the
/// event does not produce them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::SimpleObject))]
#[must_use]
pub struct ProcessEventData {
    /// The ID of the process this event belongs to.
    pub id: ProcessId,

    /// The PID of the process (`0` if it never spawned).
    pub pid: u32,

    /// The label under which the process runs.
    pub label: Label,

    /// The program name of the process.
    pub program_name: String,

    /// The lifecycle state at the time of the event.
    pub state: ProcessState,

    /// The exit code for exit events (`Stopped`, `Crashed`), `None` otherwise.
    pub exit_code: Option<ExitCode>,

    /// The signal number that terminated the process for exit events,
    /// `None` otherwise.
    pub exit_signal: Option<ExitSignal>,

    /// The signal delivered by a `SendSignal` command (`SignalSent` events
    /// only), `None` otherwise.
    pub signal: Option<Signal>,
}

impl From<&ProcessInfo> for ProcessEventData {
    fn from(info: &ProcessInfo) -> Self {
        Self {
            id: info.id,
            pid: info.pid,
            label: info.label.clone(),
            program_name: info.program_name.clone(),
            state: info.state,
            exit_code: None,
            exit_signal: None,
            signal: None,
        }
    }
}

/// D-Bus signature of [`ProcessEventData`] - the struct fields in
/// declaration order; `Option` fields are arrays under the workspace's
/// `option-as-array` zbus feature.
#[cfg(feature = "zbus")]
impl zbus::Type for ProcessEventData {
    const SIGNATURE: &'static zbus::Signature = &zbus::signature!("(tusssaiaias)");
}
