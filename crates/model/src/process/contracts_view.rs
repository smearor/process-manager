//! `ContractsView` - the nested view over all four contract sets,
//! exposed as `contracts` on `Process` and `ContractInstanceView`.
//!
//! The same shape in both places is the point: clients traverse
//! `process.contracts.surface { ... }` and
//! `instance.contracts.surface { ... }` identically; the flat
//! contract fields on `Process` remain as the legacy surface.

use crate::process::contract_fields::ContractFields;
use crate::process::presentation_contract_view::PresentationContractView;
use crate::process::rotation_contract_view::RotationContractView;
use crate::process::style_contract_view::StyleContractView;
use crate::process::surface_contract_view::SurfaceContractView;

/// The nested view over the four `io.smearor.*` contract sets - each
/// field hands out a per-contract view borrowing the same slice.
pub struct ContractsView<'a> {
    /// The field slice all four sub-views share.
    pub fields: ContractFields<'a>,
}

#[async_graphql::Object]
impl ContractsView<'_> {
    /// The `Rotation1` contract set (desired config + live report).
    async fn rotation(&self) -> RotationContractView<'_> {
        RotationContractView {
            fields: ContractFields {
                rotation: self.fields.rotation,
                rotation_report: self.fields.rotation_report,
                ..Default::default()
            },
        }
    }

    /// The `Surface1` contract set (desired config + live report).
    async fn surface(&self) -> SurfaceContractView<'_> {
        SurfaceContractView {
            fields: ContractFields {
                surface: self.fields.surface,
                surface_report: self.fields.surface_report,
                ..Default::default()
            },
        }
    }

    /// The `Style1` contract set (desired config + live report).
    async fn style(&self) -> StyleContractView<'_> {
        StyleContractView {
            fields: ContractFields {
                style: self.fields.style,
                style_report: self.fields.style_report,
                ..Default::default()
            },
        }
    }

    /// The `Presentation1` contract set (desired config + live report).
    async fn presentation(&self) -> PresentationContractView<'_> {
        PresentationContractView {
            fields: ContractFields {
                presentation: self.fields.presentation,
                presentation_report: self.fields.presentation_report,
                ..Default::default()
            },
        }
    }
}
