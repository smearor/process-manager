//! The shared `id`-or-`label` selectors - positional (`SelectorArgs`)
//! for read commands, flags (`SelectorFlags`) for contract setters.

mod instance_flag;
mod selector_args;
mod selector_flags;

pub use instance_flag::InstanceFlag;
pub use selector_args::SelectorArgs;
pub use selector_flags::SelectorFlags;

use process_manager_client::ProcessSelector;
use process_manager_client::model::Label;

/// Shared `id`-or-`label` mapping for both selector shapes.
fn selector(id: Option<u64>, label: Option<&str>) -> Option<ProcessSelector> {
    id.map(|id| ProcessSelector::id(id.into()))
        .or_else(|| label.map(|label| ProcessSelector::label(&Label::new(label))))
}
