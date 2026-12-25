use serde::Deserialize;
use serde::Serialize;
use smearor_translucency_model::AnimationEasing;
use smearor_translucency_model::SurfaceProperty;
use smearor_translucency_model::env;

/// Spawn-time surface styling injected through `IO_SMEAROR_SURFACE_*`
/// environment variables - the desired-state seed for the
/// `io.smearor.Surface1` contract (smearor-translucency).
///
/// Every field is optional: `None` leaves the variable absent, so the
/// child keeps its own default or whatever it resolved otherwise.
/// The daemon is the source of truth: values stored in
/// [`ProcessConfig::surface`](crate::ProcessConfig) are re-injected on
/// every restart, and runtime `Set*` calls carry into the next
/// incarnation.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
#[must_use]
pub struct SurfaceConfig {
    /// `BackgroundOpacity` - `0.0` fully transparent to `1.0` opaque.
    pub background_opacity: Option<f64>,

    /// `BackgroundColor` - CSS color string (`"#202020"`, `"rgba(32,32,32,0.8)"`).
    pub background_color: Option<String>,

    /// `ClickThrough` - input events pass through to windows below.
    pub click_through: Option<bool>,

    /// `ChildBackgroundOpacity` - opacity of embedded child surfaces.
    pub child_background_opacity: Option<f64>,

    /// `ChildBackgroundColor` - background color of embedded child surfaces.
    pub child_background_color: Option<String>,

    /// `Animations` - enable property-change animations.
    pub animations: Option<bool>,

    /// `AnimationSpeedMs` - animation duration in milliseconds.
    pub animation_speed_ms: Option<u64>,

    /// `AnimationEasing` - easing curve for property animations.
    pub animation_easing: Option<AnimationEasing>,
}

impl SurfaceConfig {
    /// The `(env name, value)` pairs to inject at spawn - in
    /// `io.smearor.Surface1` property order, so the animatable
    /// properties precede `Animations` like the child's
    /// `EnvironmentOverrides` expects.
    pub fn env_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        if let Some(opacity) = self.background_opacity {
            pairs.push((env::IO_SMEAROR_SURFACE_BACKGROUND_OPACITY, opacity.to_string()));
        }
        if let Some(color) = &self.background_color {
            pairs.push((env::IO_SMEAROR_SURFACE_BACKGROUND_COLOR, color.clone()));
        }
        if let Some(click_through) = self.click_through {
            pairs.push((env::IO_SMEAROR_SURFACE_CLICK_THROUGH, click_through.to_string()));
        }
        if let Some(opacity) = self.child_background_opacity {
            pairs.push((env::IO_SMEAROR_SURFACE_CHILD_BACKGROUND_OPACITY, opacity.to_string()));
        }
        if let Some(color) = &self.child_background_color {
            pairs.push((env::IO_SMEAROR_SURFACE_CHILD_BACKGROUND_COLOR, color.clone()));
        }
        if let Some(animations) = self.animations {
            pairs.push((env::IO_SMEAROR_SURFACE_ANIMATIONS, animations.to_string()));
        }
        if let Some(speed) = self.animation_speed_ms {
            pairs.push((env::IO_SMEAROR_SURFACE_ANIMATION_SPEED_MS, speed.to_string()));
        }
        if let Some(easing) = self.animation_easing {
            pairs.push((env::IO_SMEAROR_SURFACE_ANIMATION_EASING, easing.to_string()));
        }
        pairs
    }

    /// Applies one `io.smearor.Surface1` property to the desired state -
    /// the typed inverse of [`Self::env_pairs`].
    pub fn apply(&mut self, property: SurfaceProperty) {
        match property {
            SurfaceProperty::BackgroundOpacity(opacity) => self.background_opacity = Some(opacity),
            SurfaceProperty::BackgroundColor(color) => self.background_color = Some(color),
            SurfaceProperty::ClickThrough(click_through) => self.click_through = Some(click_through),
            SurfaceProperty::ChildBackgroundOpacity(opacity) => self.child_background_opacity = Some(opacity),
            SurfaceProperty::ChildBackgroundColor(color) => self.child_background_color = Some(color),
            SurfaceProperty::Animations(animations) => self.animations = Some(animations),
            SurfaceProperty::AnimationSpeedMs(speed) => self.animation_speed_ms = Some(speed),
            SurfaceProperty::AnimationEasing(easing) => self.animation_easing = Some(easing),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_env_pairs_empty() {
        assert!(SurfaceConfig::default().env_pairs().is_empty());
    }

    #[test]
    fn test_env_pairs_full() {
        let config = SurfaceConfig {
            background_opacity: Some(0.75),
            background_color: Some("#202020".to_string()),
            click_through: Some(true),
            child_background_opacity: Some(0.5),
            child_background_color: Some("rgba(0,0,0,0.4)".to_string()),
            animations: Some(false),
            animation_speed_ms: Some(300),
            animation_easing: Some(AnimationEasing::EaseOutCubic),
        };
        assert_eq!(
            config.env_pairs(),
            vec![
                ("IO_SMEAROR_SURFACE_BACKGROUND_OPACITY", "0.75".to_string()),
                ("IO_SMEAROR_SURFACE_BACKGROUND_COLOR", "#202020".to_string()),
                ("IO_SMEAROR_SURFACE_CLICK_THROUGH", "true".to_string()),
                ("IO_SMEAROR_SURFACE_CHILD_BACKGROUND_OPACITY", "0.5".to_string()),
                ("IO_SMEAROR_SURFACE_CHILD_BACKGROUND_COLOR", "rgba(0,0,0,0.4)".to_string()),
                ("IO_SMEAROR_SURFACE_ANIMATIONS", "false".to_string()),
                ("IO_SMEAROR_SURFACE_ANIMATION_SPEED_MS", "300".to_string()),
                ("IO_SMEAROR_SURFACE_ANIMATION_EASING", "ease-out-cubic".to_string()),
            ]
        );
    }

    #[test]
    fn test_env_pairs_partial() {
        let config = SurfaceConfig {
            click_through: Some(false),
            ..SurfaceConfig::default()
        };
        assert_eq!(config.env_pairs(), vec![("IO_SMEAROR_SURFACE_CLICK_THROUGH", "false".to_string())]);
    }

    /// `apply` round-trips with the contract's wire codec: properties
    /// parsed via `SurfaceProperty::from_wire` land in the matching
    /// config fields.
    #[test]
    fn test_apply() {
        let mut config = SurfaceConfig::default();
        config.apply(SurfaceProperty::from_wire("BackgroundOpacity", "0.8").expect("parses"));
        assert_eq!(config.background_opacity, Some(0.8));
        config.apply(SurfaceProperty::ClickThrough(true));
        assert_eq!(config.click_through, Some(true));
        config.apply(SurfaceProperty::AnimationEasing(AnimationEasing::EaseOutSine));
        assert_eq!(config.animation_easing, Some(AnimationEasing::EaseOutSine));
        config.apply(SurfaceProperty::AnimationSpeedMs(150));
        assert_eq!(config.animation_speed_ms, Some(150));
    }

    #[test]
    fn test_serde_field_names() {
        let config: SurfaceConfig = serde_json::from_str(r#"{"backgroundOpacity":0.5,"clickThrough":true}"#).unwrap_or_default();
        assert_eq!(config.background_opacity, Some(0.5));
        assert_eq!(config.click_through, Some(true));
    }
}
