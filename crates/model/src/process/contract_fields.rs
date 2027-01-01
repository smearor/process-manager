//! `ContractFields` - the borrowed per-contract field slices shared
//! by the `Process` and `ContractInstanceView` `contracts` resolvers.
//!
//! One field-slice type per contract (`RotationFields`,
//! `SurfaceFields`, `StyleFields`, `PresentationFields`) - the
//! methods on those slices are the single implementation of every
//! field resolution; `ProcessInfo` and `ContractInstanceView` build
//! the same container over their own desired/live slots, and the
//! `*ContractView` GraphQL types delegate. Field logic lives in the
//! slices, never in resolvers - what differs between Process and
//! instance is only which slots are populated.

use crate::process::contracts_view::ContractsView;
use crate::process::presentation_fields::PresentationFields;
use crate::process::rotation_fields::RotationFields;
use crate::process::style_fields::StyleFields;
use crate::process::surface_fields::SurfaceFields;

/// The borrowed view of all four contract sets - one desired/live
/// slot pair per contract. `ProcessInfo` builds it over the
/// canonical fields, `ContractInstanceView` over its joined
/// `InstanceConfig`/`ContractInstance` pair.
#[derive(Debug, Clone, Copy, Default)]
pub struct ContractFields<'a> {
    /// The `Rotation1` desired/live slot pair.
    pub rotation: RotationFields<'a>,
    /// The `Style1` desired/live slot pair.
    pub style: StyleFields<'a>,
    /// The `Surface1` desired/live slot pair.
    pub surface: SurfaceFields<'a>,
    /// The `Presentation1` desired/live slot pair.
    pub presentation: PresentationFields<'a>,
}

impl<'a> ContractFields<'a> {
    /// The nested view over all four contract sets - exposed as
    /// `contracts` on `Process` and `ContractInstanceView`.
    pub fn contracts(&self) -> ContractsView<'a> {
        ContractsView { fields: *self }
    }
}
