//! `InstanceFlag` - the shared `--instance` flag of the contract
//! setters.

use process_manager_client::model::InstanceId;

/// The named contract instance a write targets - absent selects the
/// canonical contract surface.
#[derive(Debug, Clone, clap::Args)]
pub struct InstanceFlag {
    /// Address the named contract instance instead of the canonical
    /// surface (the D-Bus path segment, e.g. `north`).
    #[arg(long)]
    pub instance: Option<InstanceId>,
}

impl InstanceFlag {
    /// The selected instance selector - `None` addresses the
    /// canonical contract surface.
    pub fn instance(&self) -> Option<InstanceId> {
        self.instance.clone()
    }
}
