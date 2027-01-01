//! Arguments for the `io.smearor.Surface1` tools - one args type per
//! contract method.

mod report_surface_args;
mod set_background_args;
mod set_child_background_args;
mod set_click_through_args;
mod set_hidden_args;
mod set_surface_animation_easing_args;
mod set_surface_animation_speed_ms_args;
mod set_surface_animations_args;

pub use report_surface_args::ReportSurfaceArgs;
pub use set_background_args::SetBackgroundArgs;
pub use set_child_background_args::SetChildBackgroundArgs;
pub use set_click_through_args::SetClickThroughArgs;
pub use set_hidden_args::SetHiddenArgs;
pub use set_surface_animation_easing_args::SetSurfaceAnimationEasingArgs;
pub use set_surface_animation_speed_ms_args::SetSurfaceAnimationSpeedMsArgs;
pub use set_surface_animations_args::SetSurfaceAnimationsArgs;
