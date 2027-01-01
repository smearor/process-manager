//! `SurfaceFields` - the borrowed desired/live slot pair for
//! `io.smearor.Surface1`.
//!
//! The single implementation of every `Surface1` field resolution;
//! `SurfaceContractView` delegates to these methods.

use smearor_commons_geometry::Rectangle;
use smearor_translucency_model::AnimationEasing;
use smearor_translucency_model::SurfaceConfig;
use smearor_translucency_model::SurfaceReport;

/// Desired `SurfaceConfig` slot paired with the live `SurfaceReport`
/// mirror.
#[derive(Debug, Clone, Copy, Default)]
pub struct SurfaceFields<'a> {
    /// Desired `Surface1` config slot.
    pub desired: Option<&'a SurfaceConfig>,
    /// Live `Surface1` report mirror.
    pub report: Option<&'a SurfaceReport>,
}

impl SurfaceFields<'_> {
    /// `BackgroundOpacity` (Surface1) - opacity of the surface backdrop.
    pub fn background_opacity(&self) -> Option<f64> {
        self.desired?.background_opacity.map(|alpha| alpha.as_f64())
    }

    /// `BackgroundColor` (Surface1) - CSS color of the surface backdrop.
    pub fn background_color(&self) -> Option<String> {
        self.desired?.background_color.map(|color| color.to_string())
    }

    /// `ClickThrough` (Surface1) - pass input through the surface.
    pub fn click_through(&self) -> Option<bool> {
        self.desired?.click_through
    }

    /// `ChildBackgroundOpacity` (Surface1) - opacity of the child backdrop.
    pub fn child_background_opacity(&self) -> Option<f64> {
        self.desired?.child_background_opacity.map(|alpha| alpha.as_f64())
    }

    /// `ChildBackgroundColor` (Surface1) - CSS color of the child backdrop.
    pub fn child_background_color(&self) -> Option<String> {
        self.desired?.child_background_color.map(|color| color.to_string())
    }

    /// `Animations` (Surface1) - animate opacity transitions.
    pub fn animations(&self) -> Option<bool> {
        self.desired?.animations
    }

    /// `AnimationSpeedMs` (Surface1) - transition duration in milliseconds.
    pub fn animation_speed_ms(&self) -> Option<u64> {
        self.desired?.animation_speed_ms.map(|ms| ms.as_u64())
    }

    /// `AnimationEasing` (Surface1) - the transition timing curve.
    pub fn animation_easing(&self) -> Option<AnimationEasing> {
        self.desired?.animation_easing
    }

    /// `ClickThroughRegion` (Surface1, read) - the surface-coordinate
    /// rectangles still taking input while `ClickThrough` is on, as
    /// last reported by the child.
    pub fn click_through_region(&self) -> Option<Vec<Rectangle<i32>>> {
        self.report?.click_through_region.as_ref().map(|region| region.rects().to_vec())
    }

    /// `SupportedProperties` (Surface1) - the contract properties the
    /// child's surface backend declares; `None` while unreported.
    pub fn supported_properties(&self) -> Option<Vec<String>> {
        let names = &self.report?.supported_properties;
        (!names.is_empty()).then(|| names.clone())
    }
}
