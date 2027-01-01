//! `ContractsView` - the nested view over all four contract sets,
//! exposed as `contracts` on `Process` and `ContractInstanceView`.
//!
//! The same shape in both places is the point: clients traverse
//! `process.contracts.surface { ... }` and
//! `instance.contracts.surface { ... }` identically.

use crate::process::contract_fields::ContractFields;
use crate::process::presentation_contract_view::PresentationContractView;
use crate::process::rotation_contract_view::RotationContractView;
use crate::process::style_contract_view::StyleContractView;
use crate::process::surface_contract_view::SurfaceContractView;

/// The nested view over the four `io.smearor.*` contract sets - each
/// field hands out the per-contract slice from the shared
/// [`ContractFields`] container.
pub struct ContractsView<'a> {
    /// The field slices all four sub-views draw from.
    pub fields: ContractFields<'a>,
}

#[async_graphql::Object]
impl ContractsView<'_> {
    /// The `Rotation1` contract set (desired config + live report).
    async fn rotation(&self) -> RotationContractView<'_> {
        RotationContractView { fields: self.fields.rotation }
    }

    /// The `Surface1` contract set (desired config + live report).
    async fn surface(&self) -> SurfaceContractView<'_> {
        SurfaceContractView { fields: self.fields.surface }
    }

    /// The `Style1` contract set (desired config + live report).
    async fn style(&self) -> StyleContractView<'_> {
        StyleContractView { fields: self.fields.style }
    }

    /// The `Presentation1` contract set (desired config + live report).
    async fn presentation(&self) -> PresentationContractView<'_> {
        PresentationContractView {
            fields: self.fields.presentation,
        }
    }
}
