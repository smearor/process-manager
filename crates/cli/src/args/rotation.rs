//! `RotationArgs` - the `rotation` subcommand tree, mirroring the
//! `io.smearor.Rotation1` contract surface.

use clap::Subcommand;

use crate::args::SelectorFlags;
use crate::args::report::ReportArgs;
use crate::parse;
use process_manager_client::rotation_model::AnimationKind;
use process_manager_client::rotation_model::FillStrategy;

/// `rotation <subcommand>` - `io.smearor.Rotation1` contract calls.
#[derive(Debug, clap::Args)]
pub struct RotationArgs {
    /// The contract operation.
    #[command(subcommand)]
    pub command: RotationCommand,
}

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
    SetAnimationOvershoot(FactorArgs),
    /// Zoom-out scale during animated rotations.
    SetAnimationZoom(FactorArgs),
    /// Which transition animation runs (rotation|rotation-zoom).
    SetAnimationKind(AnimationKindArgs),
    /// Rotate the input region along with the view.
    SetInputRegion(BoolArgs),
    /// Report actual Rotation1 state (desired-state batch, no live apply).
    Report(ReportArgs),
}

/// `set-rotation <id|--label> <degrees>`.
#[derive(Debug, clap::Args)]
pub struct RotationValueArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// Orientation in degrees (snapped to the nearest 90° turn or a free angle).
    pub degrees: f64,
}

/// `<id|--label> <bool>` - shared by the boolean setters.
#[derive(Debug, clap::Args)]
pub struct BoolArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// true|false.
    #[arg(action = clap::ArgAction::Set, value_parser = clap::builder::BoolishValueParser::new())]
    pub enabled: bool,
}

/// `set-fill-strategy <id|--label> <strategy>`.
#[derive(Debug, clap::Args)]
pub struct FillStrategyArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// fit|cover|clamp.
    #[arg(value_parser = parse::fill_strategy)]
    pub strategy: FillStrategy,
}

/// `set-animation-speed-ms <id|--label> <ms>`.
#[derive(Debug, clap::Args)]
pub struct SpeedArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// Duration in milliseconds.
    pub ms: i32,
}

/// `<id|--label> <factor>` - shared by the float setters.
#[derive(Debug, clap::Args)]
pub struct FactorArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// The factor value.
    pub factor: f64,
}

/// `set-animation-kind <id|--label> <kind>`.
#[derive(Debug, clap::Args)]
pub struct AnimationKindArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// rotation|rotation-zoom.
    #[arg(value_parser = parse::animation_kind)]
    pub kind: AnimationKind,
}
