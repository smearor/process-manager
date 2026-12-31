//! `SurfaceArgs` - the `surface` subcommand tree, mirroring the
//! `io.smearor.Surface1` contract surface.

use clap::Subcommand;

use crate::args::SelectorFlags;
use crate::args::report::ReportArgs;
use crate::args::rotation::BoolArgs;
use crate::args::rotation::SpeedArgs;
use crate::parse;
use process_manager_client::translucency_model::AnimationEasing;

/// `surface <subcommand>` - `io.smearor.Surface1` contract calls.
#[derive(Debug, clap::Args)]
pub struct SurfaceArgs {
    /// The contract operation.
    #[command(subcommand)]
    pub command: SurfaceCommand,
}

/// Surface1 setters plus the `report` batch path.
#[derive(Debug, Subcommand)]
pub enum SurfaceCommand {
    /// Set the surface backdrop (color + opacity).
    SetBackground(BackgroundArgs),
    /// Set the child backdrop (color + opacity).
    SetChildBackground(BackgroundArgs),
    /// Pass pointer events through the surface.
    SetClickThrough(BoolArgs),
    /// Unmap the surface while the process keeps running.
    SetHidden(BoolArgs),
    /// Animate surface transitions.
    SetAnimations(BoolArgs),
    /// Surface transition duration in milliseconds.
    SetAnimationSpeedMs(SpeedArgs),
    /// Surface transition timing curve.
    SetAnimationEasing(AnimationEasingArgs),
    /// Report actual Surface1 state (desired-state batch, no live apply).
    Report(ReportArgs),
}

/// `set-background <id|--label> <color> <opacity>`.
#[derive(Debug, clap::Args)]
pub struct BackgroundArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// CSS color (`#rrggbb`, `rgb(...)`, ...).
    pub color: String,
    /// Opacity `0.0..=1.0`.
    pub opacity: f64,
}

/// `set-animation-easing <id|--label> <easing>`.
#[derive(Debug, clap::Args)]
pub struct AnimationEasingArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// linear|ease-in|ease-out|ease-in-out.
    #[arg(value_parser = parse::animation_easing)]
    pub easing: AnimationEasing,
}
