//! The `rotation` subcommand tree, mirroring the
//! `io.smearor.Rotation1` contract surface - one args type per file.

mod animation_kind_args;
mod animation_overshoot_args;
mod animation_zoom_args;
mod bool_args;
mod command;
mod fill_strategy_args;
mod rotation_args;
mod rotation_value_args;
mod speed_args;

pub use animation_kind_args::AnimationKindArgs;
pub use animation_overshoot_args::AnimationOvershootArgs;
pub use animation_zoom_args::AnimationZoomArgs;
pub use bool_args::BoolArgs;
pub use command::RotationCommand;
pub use fill_strategy_args::FillStrategyArgs;
pub use rotation_args::RotationArgs;
pub use rotation_value_args::RotationValueArgs;
pub use speed_args::SpeedArgs;
