use async_graphql::InputObject;
use smearor_translucency_model::AnimationEasing;
use smearor_translucency_model::SurfaceProperty;

/// The `io.smearor.Surface1` properties a process reports as its
/// actual state - the GraphQL spelling of the contract's `a{sv}`
/// property map (`ReportSurface` on D-Bus).
#[derive(InputObject)]
pub struct SurfaceReportInput {
    /// `BackgroundOpacity` - opacity of the surface backdrop.
    pub background_opacity: Option<f64>,
    /// `BackgroundColor` - CSS color of the surface backdrop.
    pub background_color: Option<String>,
    /// `ClickThrough` - pass input through the surface.
    pub click_through: Option<bool>,
    /// `ChildBackgroundOpacity` - opacity of the child backdrop.
    pub child_background_opacity: Option<f64>,
    /// `ChildBackgroundColor` - CSS color of the child backdrop.
    pub child_background_color: Option<String>,
    /// `Animations` - animate opacity transitions.
    pub animations: Option<bool>,
    /// `AnimationSpeedMs` - transition duration in milliseconds.
    pub animation_speed_ms: Option<u64>,
    /// `AnimationEasing` - the transition timing curve.
    pub animation_easing: Option<AnimationEasing>,
}

impl SurfaceReportInput {
    /// The reported properties in contract order.
    pub fn into_properties(self) -> Vec<SurfaceProperty> {
        let mut properties = Vec::new();
        if let Some(opacity) = self.background_opacity {
            properties.push(SurfaceProperty::BackgroundOpacity(opacity));
        }
        if let Some(color) = self.background_color {
            properties.push(SurfaceProperty::BackgroundColor(color));
        }
        if let Some(enabled) = self.click_through {
            properties.push(SurfaceProperty::ClickThrough(enabled));
        }
        if let Some(opacity) = self.child_background_opacity {
            properties.push(SurfaceProperty::ChildBackgroundOpacity(opacity));
        }
        if let Some(color) = self.child_background_color {
            properties.push(SurfaceProperty::ChildBackgroundColor(color));
        }
        if let Some(enabled) = self.animations {
            properties.push(SurfaceProperty::Animations(enabled));
        }
        if let Some(speed_ms) = self.animation_speed_ms {
            properties.push(SurfaceProperty::AnimationSpeedMs(speed_ms));
        }
        if let Some(easing) = self.animation_easing {
            properties.push(SurfaceProperty::AnimationEasing(easing));
        }
        properties
    }
}
