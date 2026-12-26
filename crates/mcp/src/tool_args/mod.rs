//! `schemars`-driven tool argument types - the MCP input schemas derive
//! from these.

mod label_args;
mod presentation_args;
mod process_id_args;
mod rotation_args;
mod send_signal_args;
mod start_application_args;
mod start_process_args;
mod style_args;
mod surface_args;

pub use label_args::LabelArgs;
pub use presentation_args::ReportPresentationArgs;
pub use presentation_args::SetExclusiveZoneArgs;
pub use presentation_args::SetLayerArgs;
pub use presentation_args::SetModeArgs;
pub use process_id_args::ProcessIdArgs;
pub use rotation_args::ReportRotationArgs;
pub use rotation_args::SetAnimationKindArgs;
pub use rotation_args::SetAnimationOvershootArgs;
pub use rotation_args::SetAnimationSpeedMsArgs;
pub use rotation_args::SetAnimationZoomArgs;
pub use rotation_args::SetAnimationsArgs;
pub use rotation_args::SetFillArgs;
pub use rotation_args::SetFillStrategyArgs;
pub use rotation_args::SetGestureRotationArgs;
pub use rotation_args::SetInputRegionArgs;
pub use rotation_args::SetMeasureRotatedBoundsArgs;
pub use rotation_args::SetNaturalChildSizeArgs;
pub use rotation_args::SetRotationArgs;
pub use send_signal_args::SendSignalArgs;
pub use start_application_args::StartApplicationToolArgs;
pub use start_process_args::StartToolArgs;
pub use style_args::ReportStyleArgs;
pub use style_args::SetColorSchemeArgs;
pub use style_args::SetNamedColorsArgs;
pub use style_args::SetThemeNameArgs;
pub use surface_args::ReportSurfaceArgs;
pub use surface_args::SetBackgroundArgs;
pub use surface_args::SetChildBackgroundArgs;
pub use surface_args::SetClickThroughArgs;
pub use surface_args::SetSurfaceAnimationEasingArgs;
pub use surface_args::SetSurfaceAnimationSpeedMsArgs;
pub use surface_args::SetSurfaceAnimationsArgs;
