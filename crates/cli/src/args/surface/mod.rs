//! The `surface` subcommand tree, mirroring the
//! `io.smearor.Surface1` contract surface - one args type per file.

mod animation_easing_args;
mod background_args;
mod command;
mod surface_args;

pub use animation_easing_args::AnimationEasingArgs;
pub use background_args::BackgroundArgs;
pub use command::SurfaceCommand;
pub use surface_args::SurfaceArgs;
