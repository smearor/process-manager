//! Borrowed contract-field slice shared by the flat `Process`
//! resolvers and the per-instance `ContractInstanceView` resolvers.
//!
//! Every method reads exactly the slots it needs from the slice -
//! a desired `Option<&*Config>` or a live `&*Report` - so both
//! object types build the same view over their own fields and call
//! the same inherent methods; what differs is only schema plumbing
//! (field name + source slot), never semantics.

use crate::process::contracts_view::ContractsView;
use smearor_commons_geometry::Rectangle;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::KeyboardInteractivity;
use smearor_commons_layer::Margins;
use smearor_commons_layer::SmearorLayer;
use smearor_presentation_model::PresentationConfig;
use smearor_presentation_model::PresentationReport;
use smearor_rotation_model::AnimationKind;
use smearor_rotation_model::FillStrategy;
use smearor_rotation_model::RotationConfig;
use smearor_rotation_model::RotationMode;
use smearor_rotation_model::RotationReport;
use smearor_theme_model::ColorScheme;
use smearor_theme_model::NamedColors;
use smearor_theme_model::StyleConfig;
use smearor_theme_model::StyleReport;
use smearor_theme_model::ThemeName;
use smearor_translucency_model::AnimationEasing;
use smearor_translucency_model::SurfaceConfig;
use smearor_translucency_model::SurfaceReport;

/// A borrowed view of one contract set: the four desired `*Config`
/// slots paired with their live `*Report` mirrors. `ProcessInfo`
/// builds it over the canonical fields, `ContractInstanceView` over
/// its joined `InstanceConfig`/`ContractInstance` pair - the
/// methods below are the single implementation both resolver sets
/// call.
#[derive(Debug, Clone, Copy, Default)]
pub struct ContractFields<'a> {
    /// Desired `Rotation1` config slot.
    pub rotation: Option<&'a RotationConfig>,
    /// Live `Rotation1` report mirror.
    pub rotation_report: Option<&'a RotationReport>,
    /// Desired `Style1` config slot.
    pub style: Option<&'a StyleConfig>,
    /// Live `Style1` report mirror.
    pub style_report: Option<&'a StyleReport>,
    /// Desired `Surface1` config slot.
    pub surface: Option<&'a SurfaceConfig>,
    /// Live `Surface1` report mirror.
    pub surface_report: Option<&'a SurfaceReport>,
    /// Desired `Presentation1` config slot.
    pub presentation: Option<&'a PresentationConfig>,
    /// Live `Presentation1` report mirror.
    pub presentation_report: Option<&'a PresentationReport>,
}

impl<'a> ContractFields<'a> {
    /// The nested view over all four contract sets - exposed as
    /// `contracts` on `Process` and `ContractInstanceView`.
    pub fn contracts(&self) -> ContractsView<'a> {
        ContractsView { fields: *self }
    }

    /// `Fill` (Rotation1) - grow the child to fill the rotated allocation.
    pub fn fill(&self) -> Option<bool> {
        self.rotation?.fill
    }

    /// `FillStrategy` (Rotation1) - how the child scales into the allocation.
    pub fn fill_strategy(&self) -> Option<FillStrategy> {
        self.rotation?.fill_strategy
    }

    /// `NaturalChildSize` (Rotation1) - measure the child at its natural size.
    pub fn natural_child_size(&self) -> Option<bool> {
        self.rotation?.natural_child_size
    }

    /// `MeasureRotatedBounds` (Rotation1) - report rotated bounds to the layout.
    pub fn measure_rotated_bounds(&self) -> Option<bool> {
        self.rotation?.measure_rotated_bounds
    }

    /// `GestureRotation` (Rotation1) - touch rotation gestures enabled.
    pub fn gesture_rotation(&self) -> Option<bool> {
        self.rotation?.gesture_rotation
    }

    /// `Animations` (Rotation1) - animate rotation transitions.
    pub fn animations(&self) -> Option<bool> {
        self.rotation?.animations
    }

    /// `AnimationSpeedMs` (Rotation1) - transition duration in milliseconds.
    pub fn animation_speed_ms(&self) -> Option<u64> {
        self.rotation?.animation_speed_ms.map(|ms| ms.as_u64())
    }

    /// `AnimationOvershoot` (Rotation1) - overshoot factor of the rotation spring.
    pub fn animation_overshoot(&self) -> Option<f64> {
        self.rotation?.animation_overshoot.map(|factor| factor.as_f64())
    }

    /// `AnimationZoom` (Rotation1) - zoom-out scale during animated rotations.
    pub fn animation_zoom(&self) -> Option<f64> {
        self.rotation?.animation_zoom.map(|factor| factor.as_f64())
    }

    /// `AnimationKind` (Rotation1) - which transition animation runs.
    pub fn animation_kind(&self) -> Option<AnimationKind> {
        self.rotation?.animation_kind
    }

    /// `InputRegion` (Rotation1) - rotate the input region along with the view.
    pub fn input_region(&self) -> Option<bool> {
        self.rotation?.input_region
    }

    /// `SupportedProperties` (Rotation1) - the contract properties the
    /// child's rotation backend declares; `None` while unreported.
    pub fn rotation_supported_properties(&self) -> Option<Vec<String>> {
        let names = &self.rotation_report?.supported_properties;
        (!names.is_empty()).then(|| names.clone())
    }

    /// `RotationMode` (Rotation1) - the rotation vocabulary the child's
    /// backend honors (`none`/`steps`/`free`); `None` while unreported.
    pub fn rotation_mode(&self) -> Option<RotationMode> {
        self.rotation_report?.rotation_mode
    }

    /// `AllowedRotations` (Rotation1) - the positions a `steps`-mode
    /// backend honors, in degrees; `None` while unreported.
    pub fn allowed_rotations(&self) -> Option<Vec<f64>> {
        let angles = &self.rotation_report?.allowed_rotations;
        (!angles.as_slice().is_empty()).then(|| angles.to_degrees_vec())
    }

    /// `PreferredRotations` (Rotation1) - the soft snap targets a
    /// `free`-mode backend suggests, in degrees; `None` while unreported.
    pub fn preferred_rotations(&self) -> Option<Vec<f64>> {
        let angles = &self.rotation_report?.preferred_rotations;
        (!angles.as_slice().is_empty()).then(|| angles.to_degrees_vec())
    }

    /// `ColorScheme` (Style1) - the requested color scheme.
    pub fn color_scheme(&self) -> Option<ColorScheme> {
        self.style?.color_scheme
    }

    /// `ThemeName` (Style1) - the requested `gtk-theme-name`.
    pub fn theme_name(&self) -> Option<ThemeName> {
        self.style?.theme_name.clone()
    }

    /// `NamedColors` (Style1) - `name -> CSS color` overrides.
    pub fn named_colors(&self) -> Option<async_graphql::Json<NamedColors>> {
        self.style?.named_colors.clone().map(async_graphql::Json)
    }

    /// `KnownColorNames` (Style1) - the named-color slots the child
    /// declares; `None` while no vocabulary was reported.
    pub fn style_known_color_names(&self) -> Option<Vec<String>> {
        let names = &self.style_report?.known_color_names;
        (!names.is_empty()).then(|| names.iter().map(|name| name.as_str().to_string()).collect())
    }

    /// `SupportedProperties` (Style1) - the contract properties the
    /// child's style backend declares; `None` while unreported.
    pub fn style_supported_properties(&self) -> Option<Vec<String>> {
        let names = &self.style_report?.supported_properties;
        (!names.is_empty()).then(|| names.clone())
    }

    /// `BackgroundOpacity` (Surface1) - opacity of the surface backdrop.
    pub fn background_opacity(&self) -> Option<f64> {
        self.surface?.background_opacity.map(|alpha| alpha.as_f64())
    }

    /// `BackgroundColor` (Surface1) - CSS color of the surface backdrop.
    pub fn background_color(&self) -> Option<String> {
        self.surface?.background_color.map(|color| color.to_string())
    }

    /// `ClickThrough` (Surface1) - pass input through the surface.
    pub fn click_through(&self) -> Option<bool> {
        self.surface?.click_through
    }

    /// `ChildBackgroundOpacity` (Surface1) - opacity of the child backdrop.
    pub fn child_background_opacity(&self) -> Option<f64> {
        self.surface?.child_background_opacity.map(|alpha| alpha.as_f64())
    }

    /// `ChildBackgroundColor` (Surface1) - CSS color of the child backdrop.
    pub fn child_background_color(&self) -> Option<String> {
        self.surface?.child_background_color.map(|color| color.to_string())
    }

    /// `Animations` (Surface1) - animate opacity transitions (prefixed
    /// to stay collision-free with Rotation1's `animations`).
    pub fn surface_animations(&self) -> Option<bool> {
        self.surface?.animations
    }

    /// `AnimationSpeedMs` (Surface1) - transition duration in
    /// milliseconds (prefixed like `surfaceAnimations`).
    pub fn surface_animation_speed_ms(&self) -> Option<u64> {
        self.surface?.animation_speed_ms.map(|ms| ms.as_u64())
    }

    /// `AnimationEasing` (Surface1) - the transition timing curve.
    pub fn surface_animation_easing(&self) -> Option<AnimationEasing> {
        self.surface?.animation_easing
    }

    /// `ClickThroughRegion` (Surface1, read) - the surface-coordinate
    /// rectangles still taking input while `ClickThrough` is on, as
    /// last reported by the child.
    pub fn surface_click_through_region(&self) -> Option<Vec<Rectangle<i32>>> {
        self.surface_report?.click_through_region.as_ref().map(|region| region.rects().to_vec())
    }

    /// `SupportedProperties` (Surface1) - the contract properties the
    /// child's surface backend declares; `None` while unreported.
    pub fn surface_supported_properties(&self) -> Option<Vec<String>> {
        let names = &self.surface_report?.supported_properties;
        (!names.is_empty()).then(|| names.clone())
    }

    /// `Mode` (Presentation1) - the desired surface mode (prefixed:
    /// `mode`/`layer` are too generic for the flat field set).
    pub fn presentation_mode(&self) -> Option<DisplayMode> {
        self.presentation?.mode
    }

    /// `Layer` (Presentation1) - the desired layer-shell level.
    pub fn presentation_layer(&self) -> Option<SmearorLayer> {
        self.presentation?.layer
    }

    /// `ExclusiveZone` (Presentation1) - pixels reserved along the
    /// surface edges; `-2` asks for the automatic zone.
    pub fn presentation_exclusive_zone(&self) -> Option<i32> {
        self.presentation?.exclusive_zone.map(|zone| zone.as_i32())
    }

    /// `IsLayer` (Presentation1) - the live surface is a layer surface.
    pub fn presentation_is_layer(&self) -> Option<bool> {
        self.presentation_report?.is_layer
    }

    /// `Namespace` (Presentation1) - the layer-shell namespace.
    pub fn presentation_namespace(&self) -> Option<String> {
        self.presentation_report?.namespace.clone()
    }

    /// `Anchors` (Presentation1) - the edges the desired layer surface
    /// docks to, as the contract's wire names.
    pub fn presentation_anchors(&self) -> Option<Vec<String>> {
        self.presentation?
            .anchors
            .as_ref()
            .map(|anchors| anchors.as_slice().iter().map(|edge| edge.wire_name().to_string()).collect())
    }

    /// `Margins` (Presentation1) - the desired per-edge pixel offsets,
    /// as the contract's `a{si}` map.
    pub fn presentation_margins(&self) -> Option<async_graphql::Json<Margins>> {
        self.presentation?.margins.clone().map(async_graphql::Json)
    }

    /// `KeyboardInteractivity` (Presentation1) - the desired
    /// layer-shell keyboard mode.
    pub fn presentation_keyboard_interactivity(&self) -> Option<KeyboardInteractivity> {
        self.presentation?.keyboard_interactivity
    }

    /// `OnAllWorkspaces` (Presentation1) - the desired all-workspaces
    /// pick (inherent on layer surfaces; no toplevel apply path yet).
    pub fn presentation_on_all_workspaces(&self) -> Option<bool> {
        self.presentation?.on_all_workspaces
    }

    /// `SupportedProperties` (Presentation1) - the contract properties
    /// the child's presentation backend declares; `None` while
    /// unreported.
    pub fn presentation_supported_properties(&self) -> Option<Vec<String>> {
        let names = &self.presentation_report?.supported_properties;
        (!names.is_empty()).then(|| names.clone())
    }

    /// `SupportedModes` (Presentation1) - the `Mode` values the
    /// child's backend accepts; `None` while unreported.
    pub fn presentation_supported_modes(&self) -> Option<Vec<DisplayMode>> {
        let modes = &self.presentation_report?.supported_modes;
        (!modes.is_empty()).then(|| modes.clone())
    }

    /// `SupportedLayers` (Presentation1) - the `Layer` values the
    /// child's backend accepts; `None` while unreported.
    pub fn presentation_supported_layers(&self) -> Option<Vec<SmearorLayer>> {
        let layers = &self.presentation_report?.supported_layers;
        (!layers.is_empty()).then(|| layers.clone())
    }
}
