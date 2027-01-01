//! `RotationFields` - the borrowed desired/live slot pair for
//! `io.smearor.Rotation1`.
//!
//! The single implementation of every `Rotation1` field resolution;
//! `RotationContractView` delegates to these methods.

use smearor_rotation_model::AnimationKind;
use smearor_rotation_model::FillStrategy;
use smearor_rotation_model::RotationConfig;
use smearor_rotation_model::RotationMode;
use smearor_rotation_model::RotationReport;

/// Desired `RotationConfig` slot paired with the live
/// `RotationReport` mirror.
#[derive(Debug, Clone, Copy, Default)]
pub struct RotationFields<'a> {
    /// Desired `Rotation1` config slot.
    pub desired: Option<&'a RotationConfig>,
    /// Live `Rotation1` report mirror.
    pub report: Option<&'a RotationReport>,
}

impl RotationFields<'_> {
    /// `Fill` (Rotation1) - grow the child to fill the rotated allocation.
    pub fn fill(&self) -> Option<bool> {
        self.desired?.fill
    }

    /// `FillStrategy` (Rotation1) - how the child scales into the allocation.
    pub fn fill_strategy(&self) -> Option<FillStrategy> {
        self.desired?.fill_strategy
    }

    /// `NaturalChildSize` (Rotation1) - measure the child at its natural size.
    pub fn natural_child_size(&self) -> Option<bool> {
        self.desired?.natural_child_size
    }

    /// `MeasureRotatedBounds` (Rotation1) - report rotated bounds to the layout.
    pub fn measure_rotated_bounds(&self) -> Option<bool> {
        self.desired?.measure_rotated_bounds
    }

    /// `GestureRotation` (Rotation1) - touch rotation gestures enabled.
    pub fn gesture_rotation(&self) -> Option<bool> {
        self.desired?.gesture_rotation
    }

    /// `Animations` (Rotation1) - animate rotation transitions.
    pub fn animations(&self) -> Option<bool> {
        self.desired?.animations
    }

    /// `AnimationSpeedMs` (Rotation1) - transition duration in milliseconds.
    pub fn animation_speed_ms(&self) -> Option<u64> {
        self.desired?.animation_speed_ms.map(|ms| ms.as_u64())
    }

    /// `AnimationOvershoot` (Rotation1) - overshoot factor of the rotation spring.
    pub fn animation_overshoot(&self) -> Option<f64> {
        self.desired?.animation_overshoot.map(|factor| factor.as_f64())
    }

    /// `AnimationZoom` (Rotation1) - zoom-out scale during animated rotations.
    pub fn animation_zoom(&self) -> Option<f64> {
        self.desired?.animation_zoom.map(|factor| factor.as_f64())
    }

    /// `AnimationKind` (Rotation1) - which transition animation runs.
    pub fn animation_kind(&self) -> Option<AnimationKind> {
        self.desired?.animation_kind
    }

    /// `InputRegion` (Rotation1) - rotate the input region along with the view.
    pub fn input_region(&self) -> Option<bool> {
        self.desired?.input_region
    }

    /// `SupportedProperties` (Rotation1) - the contract properties the
    /// child's rotation backend declares; `None` while unreported.
    pub fn supported_properties(&self) -> Option<Vec<String>> {
        let names = &self.report?.supported_properties;
        (!names.is_empty()).then(|| names.clone())
    }

    /// `RotationMode` (Rotation1) - the rotation vocabulary the child's
    /// backend honors (`none`/`steps`/`free`); `None` while unreported.
    pub fn rotation_mode(&self) -> Option<RotationMode> {
        self.report?.rotation_mode
    }

    /// `AllowedRotations` (Rotation1) - the positions a `steps`-mode
    /// backend honors, in degrees; `None` while unreported.
    pub fn allowed_rotations(&self) -> Option<Vec<f64>> {
        let angles = &self.report?.allowed_rotations;
        (!angles.as_slice().is_empty()).then(|| angles.to_degrees_vec())
    }

    /// `PreferredRotations` (Rotation1) - the soft snap targets a
    /// `free`-mode backend suggests, in degrees; `None` while unreported.
    pub fn preferred_rotations(&self) -> Option<Vec<f64>> {
        let angles = &self.report?.preferred_rotations;
        (!angles.as_slice().is_empty()).then(|| angles.to_degrees_vec())
    }
}
