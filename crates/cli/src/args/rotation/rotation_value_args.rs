//! `RotationValueArgs` - `set-rotation` arguments.

use crate::args::InstanceFlag;
use crate::args::SelectorFlags;
use crate::parse;
use smearor_commons_geometry::Rotation;

/// `set-rotation <id|--label> <degrees>`.
#[derive(Debug, clap::Args)]
pub struct RotationValueArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// The contract instance to update (absent = canonical surface).
    #[command(flatten)]
    pub instance: InstanceFlag,
    /// Orientation in degrees (snapped to the nearest 90° turn or a free angle).
    #[arg(value_parser = parse::rotation)]
    pub rotation: Rotation,
}
