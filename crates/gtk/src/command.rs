//! `UiCommand` - actions sent from the GTK thread to the client
//! runtime thread.

use process_manager_client::presentation_model::PresentationProperty;
use process_manager_client::rotation_model::RotationProperty;
use process_manager_client::theme_model::StyleProperty;
use process_manager_client::translucency_model::SurfaceProperty;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::ProfileName;
use process_manager_model::Signal;
use process_manager_model::StartProcessArgs;

/// An action the client runtime should perform.
#[derive(Debug)]
pub enum UiCommand {
    /// Re-fetch the process snapshot.
    Refresh,
    /// Spawn a process (`startProcess`); `Box` keeps the enum small.
    Start { label: Label, input: Box<StartProcessArgs> },
    /// Stop the process (`stopProcess`).
    Stop(ProcessId),
    /// Restart the process (`restartProcess`).
    Restart(ProcessId),
    /// Deliver a signal (`sendSignal`).
    SendSignal(ProcessId, Signal),
    /// Re-fetch one process for the contract sidebar (`process(id)`).
    FetchContract(ProcessId),
    /// `io.smearor.Rotation1` setter on one process.
    SetRotation(ProcessId, RotationProperty),
    /// `io.smearor.Style1` setter on one process.
    SetStyle(ProcessId, StyleProperty),
    /// `io.smearor.Surface1` single-property setter on one process.
    SetSurface(ProcessId, SurfaceProperty),
    /// `io.smearor.Surface1` `SetBackground` pair (color + opacity).
    SetSurfaceBackground { id: ProcessId, color: String, opacity: f64 },
    /// `io.smearor.Surface1` `SetChildBackground` pair (color + opacity).
    SetSurfaceChildBackground { id: ProcessId, color: String, opacity: f64 },
    /// `io.smearor.Presentation1` single-property setter on one process.
    SetPresentation(ProcessId, PresentationProperty),
    /// Re-fetch the contract profiles stored under the label
    /// (`contractProfiles` query).
    FetchProfiles(Label),
    /// Capture the process's desired contract state as a named
    /// profile (`saveContractProfile`).
    SaveContractProfile {
        /// The process whose contract state is captured.
        id: ProcessId,
        /// The profile's name.
        name: ProfileName,
    },
    /// Apply the profile `<label>/<name>` to every process under the
    /// label (`applyContractProfile`).
    ApplyContractProfile {
        /// The label selecting profile directory and targets.
        label: Label,
        /// The profile's name.
        name: ProfileName,
    },
    /// Delete the profile `<label>/<name>` (`deleteContractProfile`).
    DeleteContractProfile {
        /// The label doubling as the profile's application directory.
        label: Label,
        /// The profile's name.
        name: ProfileName,
    },
}
