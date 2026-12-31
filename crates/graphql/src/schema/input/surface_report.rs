use async_graphql::InputObject;
use smearor_commons_color::Alpha;
use smearor_commons_contract::DBusProperty;
use smearor_commons_timing::Milliseconds;
use smearor_translucency_model::AnimationEasing;
use smearor_translucency_model::SupportedProperties;
use smearor_translucency_model::SurfaceProperty;
use smearor_translucency_model::property;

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
    /// `Hidden` - the surface stays unmapped while the process runs.
    pub hidden: Option<bool>,
    /// `ClickThroughRegion` (read) - the surface-coordinate
    /// rectangles still taking input while `ClickThrough` is on, in
    /// the contract wire form `"x,y,w,h;x,y,w,h"`.
    pub click_through_region: Option<String>,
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
    /// `SupportedProperties` - the contract properties the backend
    /// declares (read-only).
    pub supported_properties: Option<Vec<String>>,
}

impl SurfaceReportInput {
    /// The reported properties in contract order.
    pub fn into_properties(self) -> Vec<SurfaceProperty> {
        let mut properties = Vec::new();
        if let Some(opacity) = self.background_opacity {
            properties.push(SurfaceProperty::BackgroundOpacity(Alpha::new(opacity)));
        }
        if let Some(color) = self.background_color
            && let Ok(property) = SurfaceProperty::from_wire(&property::BACKGROUND_COLOR, &color)
        {
            properties.push(property);
        }
        if let Some(enabled) = self.click_through {
            properties.push(SurfaceProperty::ClickThrough(enabled));
        }
        if let Some(hidden) = self.hidden {
            properties.push(SurfaceProperty::Hidden(hidden));
        }
        if let Some(region) = self.click_through_region
            && let Ok(property) = SurfaceProperty::from_wire(&property::CLICK_THROUGH_REGION, &region)
        {
            properties.push(property);
        }
        if let Some(opacity) = self.child_background_opacity {
            properties.push(SurfaceProperty::ChildBackgroundOpacity(Alpha::new(opacity)));
        }
        if let Some(color) = self.child_background_color
            && let Ok(property) = SurfaceProperty::from_wire(&property::CHILD_BACKGROUND_COLOR, &color)
        {
            properties.push(property);
        }
        if let Some(enabled) = self.animations {
            properties.push(SurfaceProperty::Animations(enabled));
        }
        if let Some(speed_ms) = self.animation_speed_ms {
            properties.push(SurfaceProperty::AnimationSpeedMs(Milliseconds::new(speed_ms)));
        }
        if let Some(easing) = self.animation_easing {
            properties.push(SurfaceProperty::AnimationEasing(easing));
        }
        if let Some(names) = self.supported_properties {
            properties.push(SurfaceProperty::SupportedProperties(SupportedProperties::from(names)));
        }
        properties
    }
}
