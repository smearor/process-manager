//! `AnimationEasingArgs` - `set-animation-easing` arguments.

use crate::args::InstanceFlag;
use crate::args::SelectorFlags;
use crate::parse;
use process_manager_client::translucency_model::AnimationEasing;

/// `set-animation-easing <id|--label> <easing>`.
#[derive(Debug, clap::Args)]
pub struct AnimationEasingArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// The contract instance to update (absent = canonical surface).
    #[command(flatten)]
    pub instance: InstanceFlag,
    /// linear|ease-in|ease-out|ease-in-out.
    #[arg(value_parser = parse::animation_easing)]
    pub easing: AnimationEasing,
}
