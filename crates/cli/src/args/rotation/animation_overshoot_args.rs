//! `AnimationOvershootArgs` - `set-animation-overshoot` arguments.

use crate::args::InstanceFlag;
use crate::args::SelectorFlags;
use smearor_commons_geometry::Factor;
use std::str::FromStr;

/// `set-animation-overshoot <id|--label> <factor>`.
#[derive(Debug, clap::Args)]
pub struct AnimationOvershootArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// The contract instance to update (absent = canonical surface).
    #[command(flatten)]
    pub instance: InstanceFlag,
    /// `AnimationOvershoot` - overshoot factor of the rotation spring.
    #[arg(value_parser = Factor::from_str)]
    pub overshoot: Factor,
}
