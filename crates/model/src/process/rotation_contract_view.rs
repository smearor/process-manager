//! `RotationContractView` - the nested GraphQL view of the
//! `io.smearor.Rotation1` contract set (desired `RotationConfig`
//! fields + live `RotationReport` mirrors).
//!
//! Field logic stays in [`ContractFields`] - the resolvers here are
//! schema plumbing only (unprefixed property names; the nesting
//! under `contracts.rotation` already scopes them).

use crate::process::contract_fields::ContractFields;
use smearor_rotation_model::AnimationKind;
use smearor_rotation_model::FillStrategy;
use smearor_rotation_model::RotationMode;

/// The nested view of the `Rotation1` contract set - exposed as
/// `contracts.rotation` on `Process` and `ContractInstanceView`.
/// Only the `Rotation1` slots of `fields` are populated.
pub struct RotationContractView<'a> {
    /// The field slice - `Rotation1` slots populated, the rest
    /// `None`.
    pub fields: ContractFields<'a>,
}

#[async_graphql::Object]
impl RotationContractView<'_> {
    /// `Fill` (Rotation1) - grow the child to fill the rotated allocation.
    async fn fill(&self) -> Option<bool> {
        self.fields.fill()
    }

    /// `FillStrategy` (Rotation1) - how the child scales into the allocation.
    async fn fill_strategy(&self) -> Option<FillStrategy> {
        self.fields.fill_strategy()
    }

    /// `NaturalChildSize` (Rotation1) - measure the child at its natural size.
    async fn natural_child_size(&self) -> Option<bool> {
        self.fields.natural_child_size()
    }

    /// `MeasureRotatedBounds` (Rotation1) - report rotated bounds to the layout.
    async fn measure_rotated_bounds(&self) -> Option<bool> {
        self.fields.measure_rotated_bounds()
    }

    /// `GestureRotation` (Rotation1) - touch rotation gestures enabled.
    async fn gesture_rotation(&self) -> Option<bool> {
        self.fields.gesture_rotation()
    }

    /// `Animations` (Rotation1) - animate rotation transitions.
    async fn animations(&self) -> Option<bool> {
        self.fields.animations()
    }

    /// `AnimationSpeedMs` (Rotation1) - transition duration in milliseconds.
    async fn animation_speed_ms(&self) -> Option<u64> {
        self.fields.animation_speed_ms()
    }

    /// `AnimationOvershoot` (Rotation1) - overshoot factor of the rotation spring.
    async fn animation_overshoot(&self) -> Option<f64> {
        self.fields.animation_overshoot()
    }

    /// `AnimationZoom` (Rotation1) - zoom-out scale during animated rotations.
    async fn animation_zoom(&self) -> Option<f64> {
        self.fields.animation_zoom()
    }

    /// `AnimationKind` (Rotation1) - which transition animation runs.
    async fn animation_kind(&self) -> Option<AnimationKind> {
        self.fields.animation_kind()
    }

    /// `InputRegion` (Rotation1) - rotate the input region along with the view.
    async fn input_region(&self) -> Option<bool> {
        self.fields.input_region()
    }

    /// `SupportedProperties` (Rotation1) - the contract properties the
    /// child's rotation backend declares; `None` while unreported.
    async fn supported_properties(&self) -> Option<Vec<String>> {
        self.fields.rotation_supported_properties()
    }

    /// `RotationMode` (Rotation1) - the rotation vocabulary the child's
    /// backend honors (`none`/`steps`/`free`); `None` while unreported.
    async fn rotation_mode(&self) -> Option<RotationMode> {
        self.fields.rotation_mode()
    }

    /// `AllowedRotations` (Rotation1) - the positions a `steps`-mode
    /// backend honors, in degrees; `None` while unreported.
    async fn allowed_rotations(&self) -> Option<Vec<f64>> {
        self.fields.allowed_rotations()
    }

    /// `PreferredRotations` (Rotation1) - the soft snap targets a
    /// `free`-mode backend suggests, in degrees; `None` while unreported.
    async fn preferred_rotations(&self) -> Option<Vec<f64>> {
        self.fields.preferred_rotations()
    }
}
