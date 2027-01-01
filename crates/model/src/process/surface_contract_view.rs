//! `SurfaceContractView` - the nested GraphQL view of the
//! `io.smearor.Surface1` contract set (desired `SurfaceConfig`
//! fields + live `SurfaceReport` mirrors).
//!
//! Field logic stays in [`ContractFields`] - the resolvers here are
//! schema plumbing only (unprefixed property names; the nesting
//! under `contracts.surface` already scopes them).

use crate::process::contract_fields::ContractFields;
use smearor_commons_geometry::Rectangle;
use smearor_translucency_model::AnimationEasing;

/// The nested view of the `Surface1` contract set - exposed as
/// `contracts.surface` on `Process` and `ContractInstanceView`.
/// Only the `Surface1` slots of `fields` are populated.
pub struct SurfaceContractView<'a> {
    /// The field slice - `Surface1` slots populated, the rest `None`.
    pub fields: ContractFields<'a>,
}

#[async_graphql::Object]
impl SurfaceContractView<'_> {
    /// `BackgroundOpacity` (Surface1) - opacity of the surface backdrop.
    async fn background_opacity(&self) -> Option<f64> {
        self.fields.background_opacity()
    }

    /// `BackgroundColor` (Surface1) - CSS color of the surface backdrop.
    async fn background_color(&self) -> Option<String> {
        self.fields.background_color()
    }

    /// `ClickThrough` (Surface1) - pass input through the surface.
    async fn click_through(&self) -> Option<bool> {
        self.fields.click_through()
    }

    /// `ChildBackgroundOpacity` (Surface1) - opacity of the child backdrop.
    async fn child_background_opacity(&self) -> Option<f64> {
        self.fields.child_background_opacity()
    }

    /// `ChildBackgroundColor` (Surface1) - CSS color of the child backdrop.
    async fn child_background_color(&self) -> Option<String> {
        self.fields.child_background_color()
    }

    /// `Animations` (Surface1) - animate opacity transitions.
    async fn animations(&self) -> Option<bool> {
        self.fields.surface_animations()
    }

    /// `AnimationSpeedMs` (Surface1) - transition duration in milliseconds.
    async fn animation_speed_ms(&self) -> Option<u64> {
        self.fields.surface_animation_speed_ms()
    }

    /// `AnimationEasing` (Surface1) - the transition timing curve.
    async fn animation_easing(&self) -> Option<AnimationEasing> {
        self.fields.surface_animation_easing()
    }

    /// `ClickThroughRegion` (Surface1, read) - the surface-coordinate
    /// rectangles still taking input while `ClickThrough` is on, as
    /// last reported by the child.
    async fn click_through_region(&self) -> Option<Vec<Rectangle<i32>>> {
        self.fields.surface_click_through_region()
    }

    /// `SupportedProperties` (Surface1) - the contract properties the
    /// child's surface backend declares; `None` while unreported.
    async fn supported_properties(&self) -> Option<Vec<String>> {
        self.fields.surface_supported_properties()
    }
}
