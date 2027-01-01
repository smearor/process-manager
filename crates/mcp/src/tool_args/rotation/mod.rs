//! Arguments for the `io.smearor.Rotation1` tools - one args type per
//! contract method. Setter tools take the `id`/`label` selector
//! (exactly one must be set); `report_rotation` is id-scoped like the
//! contract.

mod report_rotation_args;
mod set_animation_kind_args;
mod set_animation_overshoot_args;
mod set_animation_speed_ms_args;
mod set_animation_zoom_args;
mod set_animations_args;
mod set_fill_args;
mod set_fill_strategy_args;
mod set_gesture_rotation_args;
mod set_input_region_args;
mod set_measure_rotated_bounds_args;
mod set_natural_child_size_args;
mod set_rotation_args;

pub use report_rotation_args::ReportRotationArgs;
pub use set_animation_kind_args::SetAnimationKindArgs;
pub use set_animation_overshoot_args::SetAnimationOvershootArgs;
pub use set_animation_speed_ms_args::SetAnimationSpeedMsArgs;
pub use set_animation_zoom_args::SetAnimationZoomArgs;
pub use set_animations_args::SetAnimationsArgs;
pub use set_fill_args::SetFillArgs;
pub use set_fill_strategy_args::SetFillStrategyArgs;
pub use set_gesture_rotation_args::SetGestureRotationArgs;
pub use set_input_region_args::SetInputRegionArgs;
pub use set_measure_rotated_bounds_args::SetMeasureRotatedBoundsArgs;
pub use set_natural_child_size_args::SetNaturalChildSizeArgs;
pub use set_rotation_args::SetRotationArgs;
