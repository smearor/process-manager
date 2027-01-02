//! `UiCommand` - actions sent from the GTK thread to the client
//! runtime thread.

use process_manager_client::presentation_model::PresentationProperty;
use process_manager_client::rotation_model::RotationProperty;
use process_manager_client::theme_model::StyleProperty;
use process_manager_client::translucency_model::SurfaceProperty;
use process_manager_model::InstanceId;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::ProfileName;
use process_manager_model::Signal;
use process_manager_model::StartProcessArgs;
use smearor_commons_color::Alpha;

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
    /// `io.smearor.Rotation1` setter on one endpoint - `None` targets
    /// the process's canonical interface, `Some` a named instance.
    SetRotation(ProcessId, Option<InstanceId>, RotationProperty),
    /// `io.smearor.Style1` setter on one endpoint.
    SetStyle(ProcessId, Option<InstanceId>, StyleProperty),
    /// `io.smearor.Surface1` single-property setter on one endpoint.
    SetSurface(ProcessId, Option<InstanceId>, SurfaceProperty),
    /// `io.smearor.Surface1` `SetBackground` pair (color + opacity).
    SetSurfaceBackground {
        /// The target process.
        id: ProcessId,
        /// The instance endpoint - `None` for canonical.
        instance: Option<InstanceId>,
        /// The `BackgroundColor` value.
        color: String,
        /// The `BackgroundOpacity` value.
        opacity: Alpha,
    },
    /// `io.smearor.Surface1` `SetChildBackground` pair (color + opacity).
    SetSurfaceChildBackground {
        /// The target process.
        id: ProcessId,
        /// The instance endpoint - `None` for canonical.
        instance: Option<InstanceId>,
        /// The `ChildBackgroundColor` value.
        color: String,
        /// The `ChildBackgroundOpacity` value.
        opacity: Alpha,
    },
    /// `io.smearor.Presentation1` single-property setter on one endpoint.
    SetPresentation(ProcessId, Option<InstanceId>, PresentationProperty),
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
