//! `SurfaceCommand` - the `surface` subcommand dispatch.

use clap::Subcommand;

use crate::args::report::ReportArgs;
use crate::args::rotation::BoolArgs;
use crate::args::rotation::SpeedArgs;
use crate::args::surface::AnimationEasingArgs;
use crate::args::surface::BackgroundArgs;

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
