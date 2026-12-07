//! `UiCommand` - actions sent from the GTK thread to the client
//! runtime thread.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::Signal;
use process_manager_model::StartProcessArgs;

/// An action the client runtime should perform.
#[derive(Debug)]
pub enum UiCommand {
    /// Re-fetch the process snapshot.
    Refresh,
    /// Spawn a process (`startProcess`).
    Start { label: Label, input: StartProcessArgs },
    /// Stop the process (`stopProcess`).
    Stop(ProcessId),
    /// Restart the process (`restartProcess`).
    Restart(ProcessId),
    /// Deliver a signal (`sendSignal`).
    SendSignal(ProcessId, Signal),
}
