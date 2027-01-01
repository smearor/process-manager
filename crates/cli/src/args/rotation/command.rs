//! `RotationCommand` - the `rotation` subcommand dispatch.

use clap::Subcommand;

use crate::args::report::ReportArgs;
use crate::args::rotation::AnimationKindArgs;
use crate::args::rotation::AnimationOvershootArgs;
use crate::args::rotation::AnimationZoomArgs;
use crate::args::rotation::BoolArgs;
use crate::args::rotation::FillStrategyArgs;
use crate::args::rotation::RotationValueArgs;
use crate::args::rotation::SpeedArgs;

/// Rotation1 setters plus the `report` batch path.
#[derive(Debug, Subcommand)]
pub enum RotationCommand {
    /// Set the view orientation (degrees; snaps to 90° steps).
    SetRotation(RotationValueArgs),
    /// Grow the child to fill the rotated allocation.
    SetFill(BoolArgs),
    /// How the child scales into the allocation (fit|cover|clamp).
    SetFillStrategy(FillStrategyArgs),
    /// Measure the child at its natural size.
    SetNaturalChildSize(BoolArgs),
    /// Report rotated bounds to the layout.
    SetMeasureRotatedBounds(BoolArgs),
    /// Enable touch rotation gestures.
    SetGestureRotation(BoolArgs),
    /// Animate rotation transitions.
    SetAnimations(BoolArgs),
    /// Transition duration in milliseconds.
    SetAnimationSpeedMs(SpeedArgs),
    /// Overshoot factor of the rotation spring.
    SetAnimationOvershoot(AnimationOvershootArgs),
    /// Zoom-out scale during animated rotations.
    SetAnimationZoom(AnimationZoomArgs),
    /// Which transition animation runs (rotation|rotation-zoom).
    SetAnimationKind(AnimationKindArgs),
    /// Rotate the input region along with the view.
    SetInputRegion(BoolArgs),
    /// Report actual Rotation1 state (desired-state batch, no live apply).
    Report(ReportArgs),
}
