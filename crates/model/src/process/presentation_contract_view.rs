//! `PresentationContractView` - the nested GraphQL view of the
//! `io.smearor.Presentation1` contract set (desired
//! `PresentationConfig` fields + live `PresentationReport` mirrors).
//!
//! Field logic stays in [`ContractFields`] - the resolvers here are
//! schema plumbing only (unprefixed property names; the nesting
//! under `contracts.presentation` already scopes them).

use crate::process::contract_fields::ContractFields;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::KeyboardInteractivity;
use smearor_commons_layer::Margins;
use smearor_commons_layer::SmearorLayer;

/// The nested view of the `Presentation1` contract set - exposed as
/// `contracts.presentation` on `Process` and `ContractInstanceView`.
/// Only the `Presentation1` slots of `fields` are populated.
pub struct PresentationContractView<'a> {
    /// The field slice - `Presentation1` slots populated, the rest
    /// `None`.
    pub fields: ContractFields<'a>,
}

#[async_graphql::Object]
impl PresentationContractView<'_> {
    /// `Mode` (Presentation1) - the desired surface mode.
    async fn mode(&self) -> Option<DisplayMode> {
        self.fields.presentation_mode()
    }

    /// `Layer` (Presentation1) - the desired layer-shell level.
    async fn layer(&self) -> Option<SmearorLayer> {
        self.fields.presentation_layer()
    }

    /// `ExclusiveZone` (Presentation1) - pixels reserved along the
    /// surface edges; `-2` asks for the automatic zone.
    async fn exclusive_zone(&self) -> Option<i32> {
        self.fields.presentation_exclusive_zone()
    }

    /// `IsLayer` (Presentation1) - the live surface is a layer surface.
    async fn is_layer(&self) -> Option<bool> {
        self.fields.presentation_is_layer()
    }

    /// `Namespace` (Presentation1) - the layer-shell namespace.
    async fn namespace(&self) -> Option<String> {
        self.fields.presentation_namespace()
    }

    /// `Anchors` (Presentation1) - the edges the desired layer surface
    /// docks to, as the contract's wire names.
    async fn anchors(&self) -> Option<Vec<String>> {
        self.fields.presentation_anchors()
    }

    /// `Margins` (Presentation1) - the desired per-edge pixel offsets,
    /// as the contract's `a{si}` map.
    async fn margins(&self) -> Option<async_graphql::Json<Margins>> {
        self.fields.presentation_margins()
    }

    /// `KeyboardInteractivity` (Presentation1) - the desired
    /// layer-shell keyboard mode.
    async fn keyboard_interactivity(&self) -> Option<KeyboardInteractivity> {
        self.fields.presentation_keyboard_interactivity()
    }

    /// `OnAllWorkspaces` (Presentation1) - the desired all-workspaces
    /// pick (inherent on layer surfaces; no toplevel apply path yet).
    async fn on_all_workspaces(&self) -> Option<bool> {
        self.fields.presentation_on_all_workspaces()
    }

    /// `SupportedProperties` (Presentation1) - the contract properties
    /// the child's presentation backend declares; `None` while
    /// unreported.
    async fn supported_properties(&self) -> Option<Vec<String>> {
        self.fields.presentation_supported_properties()
    }

    /// `SupportedModes` (Presentation1) - the `Mode` values the
    /// child's backend accepts; `None` while unreported.
    async fn supported_modes(&self) -> Option<Vec<DisplayMode>> {
        self.fields.presentation_supported_modes()
    }

    /// `SupportedLayers` (Presentation1) - the `Layer` values the
    /// child's backend accepts; `None` while unreported.
    async fn supported_layers(&self) -> Option<Vec<SmearorLayer>> {
        self.fields.presentation_supported_layers()
    }
}
