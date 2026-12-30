use async_graphql::InputObject;
use smearor_commons_geometry::Factor;
use smearor_commons_geometry::Rotation;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_timing::Milliseconds;
use smearor_rotation_model::AnimationKind;
use smearor_rotation_model::FillStrategy;
use smearor_rotation_model::RotationMode;
use smearor_rotation_model::RotationProperty;
use smearor_rotation_model::SupportedProperties;

/// The `io.smearor.Rotation1` properties a process reports as its
/// actual state - the GraphQL spelling of the contract's `a{sv}`
/// property map (`ReportRotation` on D-Bus). Every set field merges
/// into the process's desired state and forwards to the running
/// child.
#[derive(InputObject)]
pub struct RotationReportInput {
    /// `Rotation` - the view orientation in degrees.
    pub rotation: Option<Rotation>,
    /// `Fill` - grow the child to fill the rotated allocation.
    pub fill: Option<bool>,
    /// `FillStrategy` - how the child scales into the allocation.
    pub fill_strategy: Option<FillStrategy>,
    /// `NaturalChildSize` - measure the child at its natural size.
    pub natural_child_size: Option<bool>,
    /// `MeasureRotatedBounds` - report rotated bounds to the layout.
    pub measure_rotated_bounds: Option<bool>,
    /// `GestureRotation` - touch rotation gestures enabled.
    pub gesture_rotation: Option<bool>,
    /// `Animations` - animate rotation transitions.
    pub animations: Option<bool>,
    /// `AnimationSpeedMs` - transition duration in milliseconds.
    pub animation_speed_ms: Option<u64>,
    /// `AnimationOvershoot` - overshoot factor of the rotation spring.
    pub animation_overshoot: Option<f64>,
    /// `AnimationZoom` - zoom-out scale during animated rotations.
    pub animation_zoom: Option<f64>,
    /// `AnimationKind` - which transition animation runs.
    pub animation_kind: Option<AnimationKind>,
    /// `InputRegion` - rotate the input region along with the view.
    pub input_region: Option<bool>,
    /// `SupportedProperties` - the contract properties the backend
    /// declares (read-only).
    pub supported_properties: Option<Vec<String>>,
    /// `RotationMode` - the rotation vocabulary the backend honors
    /// (read-only).
    pub rotation_mode: Option<RotationMode>,
    /// `AllowedRotations` - the positions a `steps`-mode backend
    /// honors, in degrees like `rotation` (read-only).
    pub allowed_rotations: Option<Vec<f64>>,
    /// `PreferredRotations` - the soft snap targets a `free`-mode
    /// backend suggests, in degrees like `rotation` (read-only).
    pub preferred_rotations: Option<Vec<f64>>,
}

impl RotationReportInput {
    /// The reported properties in contract order.
    pub fn into_properties(self) -> Vec<RotationProperty> {
        let mut properties = Vec::new();
        if let Some(rotation) = self.rotation {
            properties.push(RotationProperty::Rotation(rotation.degrees()));
        }
        if let Some(fill) = self.fill {
            properties.push(RotationProperty::Fill(fill));
        }
        if let Some(strategy) = self.fill_strategy {
            properties.push(RotationProperty::FillStrategy(strategy));
        }
        if let Some(enabled) = self.natural_child_size {
            properties.push(RotationProperty::NaturalChildSize(enabled));
        }
        if let Some(enabled) = self.measure_rotated_bounds {
            properties.push(RotationProperty::MeasureRotatedBounds(enabled));
        }
        if let Some(enabled) = self.gesture_rotation {
            properties.push(RotationProperty::GestureRotation(enabled));
        }
        if let Some(enabled) = self.animations {
            properties.push(RotationProperty::Animations(enabled));
        }
        if let Some(speed_ms) = self.animation_speed_ms {
            properties.push(RotationProperty::AnimationSpeedMs(Milliseconds::new(speed_ms)));
        }
        if let Some(overshoot) = self.animation_overshoot {
            properties.push(RotationProperty::AnimationOvershoot(Factor::new(overshoot)));
        }
        if let Some(zoom) = self.animation_zoom {
            properties.push(RotationProperty::AnimationZoom(ScaleFactor::new(zoom)));
        }
        if let Some(kind) = self.animation_kind {
            properties.push(RotationProperty::AnimationKind(kind));
        }
        if let Some(enabled) = self.input_region {
            properties.push(RotationProperty::InputRegion(enabled));
        }
        if let Some(names) = self.supported_properties {
            properties.push(RotationProperty::SupportedProperties(SupportedProperties::from(names)));
        }
        if let Some(mode) = self.rotation_mode {
            properties.push(RotationProperty::RotationMode(mode));
        }
        if let Some(degrees) = self.allowed_rotations {
            properties.push(RotationProperty::AllowedRotations(degrees.into_iter().map(RotationRad::from_degrees).collect()));
        }
        if let Some(degrees) = self.preferred_rotations {
            properties.push(RotationProperty::PreferredRotations(degrees.into_iter().map(RotationRad::from_degrees).collect()));
        }
        properties
    }
}
