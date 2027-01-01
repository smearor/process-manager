//! `SelectorFlags` - the `--id`/`--label` flag one-of selector for
//! contract setters.

use super::selector;
use process_manager_client::ProcessSelector;

/// Exactly-one-of selector for contract setters: `--id` or `--label`
/// flags. An optional positional `id` can't precede a setter's
/// required value positional (clap orders required positionals
/// first), so the setters use flags.
#[derive(Debug, clap::Args)]
#[group(required = true, multiple = false)]
pub struct SelectorFlags {
    /// The process id (or pass `--label` instead).
    #[arg(long)]
    pub id: Option<u64>,
    /// Select every process running under this label.
    #[arg(long)]
    pub label: Option<String>,
}

impl SelectorFlags {
    /// Maps the clap-guaranteed one-of onto the client selector.
    pub fn to_selector(&self) -> Option<ProcessSelector> {
        selector(self.id, self.label.as_deref())
    }
}
