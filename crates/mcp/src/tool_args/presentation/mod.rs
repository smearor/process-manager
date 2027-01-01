//! Arguments for the `io.smearor.Presentation1` tools - one args type per
//! contract method.

mod report_presentation_args;
mod set_anchors_args;
mod set_exclusive_zone_args;
mod set_keyboard_interactivity_args;
mod set_layer_args;
mod set_margins_args;
mod set_mode_args;
mod set_on_all_workspaces_args;

pub use report_presentation_args::ReportPresentationArgs;
pub use set_anchors_args::SetAnchorsArgs;
pub use set_exclusive_zone_args::SetExclusiveZoneArgs;
pub use set_keyboard_interactivity_args::SetKeyboardInteractivityArgs;
pub use set_layer_args::SetLayerArgs;
pub use set_margins_args::SetMarginsArgs;
pub use set_mode_args::SetModeArgs;
pub use set_on_all_workspaces_args::SetOnAllWorkspacesArgs;
