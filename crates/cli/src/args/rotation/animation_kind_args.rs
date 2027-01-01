//! `AnimationKindArgs` - `set-animation-kind` arguments.

use crate::args::SelectorFlags;
use crate::parse;
use process_manager_client::rotation_model::AnimationKind;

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
