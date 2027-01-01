//! `ContractProfile` - a named snapshot of one application's four
//! writable `io.smearor.*` config sections.

use super::ApplicationKey;
use super::ContractProperty;
use super::InvalidProfileKeyError;
use super::ProfileName;
use super::ProfileVersion;
use crate::ProcessConfig;
use crate::ProcessInfo;
use serde::Deserialize;
use serde::Serialize;
use smearor_presentation_model::PresentationConfig;
use smearor_presentation_model::PresentationProperty;
use smearor_rotation_model::RotationConfig;
use smearor_rotation_model::RotationProperty;
use smearor_theme_model::StyleConfig;
use smearor_theme_model::StyleProperty;
use smearor_translucency_model::SurfaceConfig;
use smearor_translucency_model::SurfaceProperty;

/// A named contract-state snapshot for one application: only the four
/// writable `*Config` sections - report mirrors (`*Report`) are runtime
/// state and never persisted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[must_use]
pub struct ContractProfile {
    /// File schema version; [`ProfileVersion::V1`] for this layout.
    pub version: ProfileVersion,
    /// The application this profile belongs to - the managed app's
    /// [`crate::Label`] string.
    pub application: ApplicationKey,
    /// The profile's name within the application.
    pub name: ProfileName,
    /// `io.smearor.Rotation1` snapshot - `None` when the app had no
    /// rotation section at capture time.
    #[serde(default)]
    pub rotation: Option<RotationConfig>,
    /// `io.smearor.Surface1` snapshot.
    #[serde(default)]
    pub surface: Option<SurfaceConfig>,
    /// `io.smearor.Style1` snapshot.
    #[serde(default)]
    pub style: Option<StyleConfig>,
    /// `io.smearor.Presentation1` snapshot.
    #[serde(default)]
    pub presentation: Option<PresentationConfig>,
}

impl ContractProfile {
    /// Snapshots the four desired `*Config` sections of `info` under
    /// `name`. The captured state is the already live-mirrored
    /// [`ProcessConfig`] - no separate read path is needed. The
    /// process's label becomes the [`ApplicationKey`]; labels that are
    /// not filename-safe are rejected.
    pub fn capture(info: &ProcessInfo, name: ProfileName) -> Result<Self, InvalidProfileKeyError> {
        Ok(Self {
            version: ProfileVersion::current(),
            application: ApplicationKey::new(info.label.as_str())?,
            name,
            rotation: info.config.rotation.clone(),
            surface: info.config.surface.clone(),
            style: info.config.style.clone(),
            presentation: info.config.presentation.clone(),
        })
    }

    /// Expands every set `*Config` field into its `*Property` value -
    /// the entry ticket for the `set_*_property` apply funnel. Empty
    /// sections contribute nothing.
    pub fn properties(&self) -> Vec<ContractProperty> {
        let mut properties = Vec::new();
        if let Some(rotation) = &self.rotation {
            if let Some(value) = rotation.rotation {
                properties.push(ContractProperty::Rotation(RotationProperty::Rotation(value.degrees())));
            }
            if let Some(value) = rotation.fill {
                properties.push(ContractProperty::Rotation(RotationProperty::Fill(value)));
            }
            if let Some(value) = rotation.fill_strategy {
                properties.push(ContractProperty::Rotation(RotationProperty::FillStrategy(value)));
            }
            if let Some(value) = rotation.natural_child_size {
                properties.push(ContractProperty::Rotation(RotationProperty::NaturalChildSize(value)));
            }
            if let Some(value) = rotation.measure_rotated_bounds {
                properties.push(ContractProperty::Rotation(RotationProperty::MeasureRotatedBounds(value)));
            }
            if let Some(value) = rotation.gesture_rotation {
                properties.push(ContractProperty::Rotation(RotationProperty::GestureRotation(value)));
            }
            if let Some(value) = rotation.animations {
                properties.push(ContractProperty::Rotation(RotationProperty::Animations(value)));
            }
            if let Some(value) = rotation.animation_speed_ms {
                properties.push(ContractProperty::Rotation(RotationProperty::AnimationSpeedMs(value)));
            }
            if let Some(value) = rotation.animation_overshoot {
                properties.push(ContractProperty::Rotation(RotationProperty::AnimationOvershoot(value)));
            }
            if let Some(value) = rotation.animation_zoom {
                properties.push(ContractProperty::Rotation(RotationProperty::AnimationZoom(value)));
            }
            if let Some(value) = rotation.animation_kind {
                properties.push(ContractProperty::Rotation(RotationProperty::AnimationKind(value)));
            }
            if let Some(value) = rotation.input_region {
                properties.push(ContractProperty::Rotation(RotationProperty::InputRegion(value)));
            }
        }
        if let Some(surface) = &self.surface {
            if let Some(value) = surface.background_opacity {
                properties.push(ContractProperty::Surface(SurfaceProperty::BackgroundOpacity(value)));
            }
            if let Some(value) = surface.background_color {
                properties.push(ContractProperty::Surface(SurfaceProperty::BackgroundColor(Some(value))));
            }
            if let Some(value) = surface.click_through {
                properties.push(ContractProperty::Surface(SurfaceProperty::ClickThrough(value)));
            }
            if let Some(value) = surface.child_background_opacity {
                properties.push(ContractProperty::Surface(SurfaceProperty::ChildBackgroundOpacity(value)));
            }
            if let Some(value) = surface.child_background_color {
                properties.push(ContractProperty::Surface(SurfaceProperty::ChildBackgroundColor(Some(value))));
            }
            if let Some(value) = surface.animations {
                properties.push(ContractProperty::Surface(SurfaceProperty::Animations(value)));
            }
            if let Some(value) = surface.animation_speed_ms {
                properties.push(ContractProperty::Surface(SurfaceProperty::AnimationSpeedMs(value)));
            }
            if let Some(value) = surface.animation_easing {
                properties.push(ContractProperty::Surface(SurfaceProperty::AnimationEasing(value)));
            }
            if let Some(value) = surface.hidden {
                properties.push(ContractProperty::Surface(SurfaceProperty::Hidden(value)));
            }
        }
        if let Some(style) = &self.style {
            if let Some(value) = style.color_scheme {
                properties.push(ContractProperty::Style(StyleProperty::ColorScheme(value)));
            }
            if let Some(value) = &style.theme_name {
                properties.push(ContractProperty::Style(StyleProperty::ThemeName(value.clone())));
            }
            if let Some(value) = &style.named_colors {
                properties.push(ContractProperty::Style(StyleProperty::NamedColors(value.clone())));
            }
            if let Some(value) = &style.stylesheet {
                properties.push(ContractProperty::Style(StyleProperty::Stylesheet(value.clone())));
            }
            if let Some(value) = style.style_mode {
                properties.push(ContractProperty::Style(StyleProperty::StyleMode(value)));
            }
        }
        if let Some(presentation) = &self.presentation {
            if let Some(value) = presentation.mode {
                properties.push(ContractProperty::Presentation(PresentationProperty::Mode(value)));
            }
            if let Some(value) = presentation.layer {
                properties.push(ContractProperty::Presentation(PresentationProperty::Layer(value)));
            }
            if let Some(value) = presentation.exclusive_zone {
                properties.push(ContractProperty::Presentation(PresentationProperty::ExclusiveZone(value)));
            }
            if let Some(value) = &presentation.anchors {
                properties.push(ContractProperty::Presentation(PresentationProperty::Anchors(value.clone())));
            }
            if let Some(value) = &presentation.margins {
                properties.push(ContractProperty::Presentation(PresentationProperty::Margins(value.clone())));
            }
            if let Some(value) = presentation.keyboard_interactivity {
                properties.push(ContractProperty::Presentation(PresentationProperty::KeyboardInteractivity(value)));
            }
            if let Some(value) = presentation.on_all_workspaces {
                properties.push(ContractProperty::Presentation(PresentationProperty::OnAllWorkspaces(value)));
            }
        }
        properties
    }

    /// Merges the profile into `config` as a spawn-time seed: every
    /// `None` field of `config`'s `*Config` sections adopts the
    /// profile's value, every set field keeps its explicit value -
    /// priority **explicit config > profile > default**.
    pub fn merge_into(&self, config: &mut ProcessConfig) {
        fn fill<T: Clone>(target: &mut Option<T>, source: &Option<T>) {
            if target.is_none() {
                *target = source.clone();
            }
        }
        if let Some(rotation) = &self.rotation {
            let target = config.rotation.get_or_insert_with(RotationConfig::default);
            fill(&mut target.rotation, &rotation.rotation);
            fill(&mut target.fill, &rotation.fill);
            fill(&mut target.fill_strategy, &rotation.fill_strategy);
            fill(&mut target.natural_child_size, &rotation.natural_child_size);
            fill(&mut target.measure_rotated_bounds, &rotation.measure_rotated_bounds);
            fill(&mut target.gesture_rotation, &rotation.gesture_rotation);
            fill(&mut target.animations, &rotation.animations);
            fill(&mut target.animation_speed_ms, &rotation.animation_speed_ms);
            fill(&mut target.animation_overshoot, &rotation.animation_overshoot);
            fill(&mut target.animation_zoom, &rotation.animation_zoom);
            fill(&mut target.animation_kind, &rotation.animation_kind);
            fill(&mut target.input_region, &rotation.input_region);
        }
        if let Some(surface) = &self.surface {
            let target = config.surface.get_or_insert_with(SurfaceConfig::default);
            fill(&mut target.background_opacity, &surface.background_opacity);
            fill(&mut target.background_color, &surface.background_color);
            fill(&mut target.click_through, &surface.click_through);
            fill(&mut target.child_background_opacity, &surface.child_background_opacity);
            fill(&mut target.child_background_color, &surface.child_background_color);
            fill(&mut target.animations, &surface.animations);
            fill(&mut target.animation_speed_ms, &surface.animation_speed_ms);
            fill(&mut target.animation_easing, &surface.animation_easing);
            fill(&mut target.hidden, &surface.hidden);
        }
        if let Some(style) = &self.style {
            let target = config.style.get_or_insert_with(StyleConfig::default);
            fill(&mut target.color_scheme, &style.color_scheme);
            fill(&mut target.theme_name, &style.theme_name);
            fill(&mut target.named_colors, &style.named_colors);
            fill(&mut target.stylesheet, &style.stylesheet);
            fill(&mut target.style_mode, &style.style_mode);
        }
        if let Some(presentation) = &self.presentation {
            let target = config.presentation.get_or_insert_with(PresentationConfig::default);
            fill(&mut target.mode, &presentation.mode);
            fill(&mut target.layer, &presentation.layer);
            fill(&mut target.exclusive_zone, &presentation.exclusive_zone);
            fill(&mut target.anchors, &presentation.anchors);
            fill(&mut target.margins, &presentation.margins);
            fill(&mut target.keyboard_interactivity, &presentation.keyboard_interactivity);
            fill(&mut target.on_all_workspaces, &presentation.on_all_workspaces);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_geometry::Rotation;

    fn profile() -> ContractProfile {
        ContractProfile {
            version: ProfileVersion::V1,
            application: ApplicationKey::new("dock").unwrap(),
            name: ProfileName::new("tabletop").unwrap(),
            rotation: Some(RotationConfig {
                rotation: Some(Rotation::from_degrees(90.0)),
                fill: Some(true),
                ..Default::default()
            }),
            surface: Some(SurfaceConfig {
                click_through: Some(true),
                ..Default::default()
            }),
            style: None,
            presentation: None,
        }
    }

    #[test]
    fn properties_expands_set_fields_only() {
        let properties = profile().properties();
        assert_eq!(properties.len(), 3);
        assert!(properties.contains(&ContractProperty::Rotation(RotationProperty::Rotation(90.0))));
        assert!(properties.contains(&ContractProperty::Rotation(RotationProperty::Fill(true))));
        assert!(properties.contains(&ContractProperty::Surface(SurfaceProperty::ClickThrough(true))));
    }

    #[test]
    fn merge_fills_none_fields_and_keeps_explicit() {
        let profile = profile();
        let mut config = ProcessConfig::builder()
            .command("app".to_string())
            .rotation(Some(RotationConfig {
                rotation: Some(Rotation::from_degrees(180.0)),
                ..Default::default()
            }))
            .build();
        profile.merge_into(&mut config);
        let rotation = config.rotation.as_ref().unwrap();
        // Explicit field wins over the profile.
        assert_eq!(rotation.rotation, Some(Rotation::from_degrees(180.0)));
        // `None` fields adopt the profile values.
        assert_eq!(rotation.fill, Some(true));
        assert_eq!(config.surface.as_ref().unwrap().click_through, Some(true));
    }
}
