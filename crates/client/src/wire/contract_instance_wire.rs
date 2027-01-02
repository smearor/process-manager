//! `ContractInstanceWire` - decode target for one `instances` entry,
//! folded into [`ContractInstance`] by `From`.

use crate::wire::ContractsWire;
use process_manager_model::ContractInstance;
use process_manager_model::InstanceId;
use process_manager_model::SmearorInterface;
use serde::Deserialize;

/// Decode target for one `instances` entry - the live contract set
/// of a named instance. `id` decodes through `InstanceId`'s
/// `Deserialize`, which rejects invalid segments; the live `rotation`
/// mirror stays `None` like the canonical fold (desired state
/// arrives via `config.instances`).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ContractInstanceWire {
    /// `id` - the instance's D-Bus path segment.
    pub id: InstanceId,
    /// `capabilities` - the instance's own served interfaces.
    #[serde(default)]
    pub capabilities: Vec<SmearorInterface>,
    /// `contracts` - the nested contract views, folded into the
    /// `*_report` mirrors below.
    #[serde(default)]
    pub contracts: ContractsWire,
}

impl From<ContractInstanceWire> for ContractInstance {
    /// Folds the nested `contracts.*` report getters back into the
    /// report mirrors - the same fold `ProcessInfo` gets.
    fn from(wire: ContractInstanceWire) -> Self {
        Self {
            id: wire.id,
            capabilities: wire.capabilities,
            rotation: None,
            rotation_report: wire.contracts.rotation.into(),
            presentation_report: wire.contracts.presentation.into(),
            style_report: wire.contracts.style.into(),
            surface_report: wire.contracts.surface.into(),
        }
    }
}
