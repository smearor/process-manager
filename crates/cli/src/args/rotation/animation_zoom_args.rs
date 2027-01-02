//! `AnimationZoomArgs` - `set-animation-zoom` arguments.

use crate::args::InstanceFlag;
use crate::args::SelectorFlags;
use smearor_commons_geometry::ScaleFactor;
use std::str::FromStr;

/// `set-animation-zoom <id|--label> <factor>`.
#[derive(Debug, clap::Args)]
pub struct AnimationZoomArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// The contract instance to update (absent = canonical surface).
    #[command(flatten)]
    pub instance: InstanceFlag,
    /// `AnimationZoom` - zoom-out scale during animated rotations.
    #[arg(value_parser = ScaleFactor::from_str)]
    pub zoom: ScaleFactor,
}
