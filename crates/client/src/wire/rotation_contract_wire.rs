//! `RotationContractWire` - decode target for `contracts.rotation`
//! (the `Rotation1` live report).

use serde::Deserialize;
use smearor_commons_geometry::RotationRad;
use smearor_rotation_model::RotationMode;
use smearor_rotation_model::RotationReport;

/// Decode target for `contracts.rotation`.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct RotationContractWire {
    /// `supportedProperties` (`null` while unreported).
    pub supported_properties: Option<Vec<String>>,
    /// `rotationMode` (`null` while unreported).
    pub rotation_mode: Option<RotationMode>,
    /// `allowedRotations` (`null` while unreported).
    pub allowed_rotations: Option<Vec<f64>>,
    /// `preferredRotations` (`null` while unreported).
    pub preferred_rotations: Option<Vec<f64>>,
}

impl From<RotationContractWire> for RotationReport {
    /// `null` getters decode to the report's empty defaults ("no
    /// report yet" stays invisible-free, matching the empty-list
    /// semantics).
    fn from(wire: RotationContractWire) -> Self {
        Self {
            supported_properties: wire.supported_properties.unwrap_or_default(),
            rotation_mode: wire.rotation_mode,
            allowed_rotations: wire
                .allowed_rotations
                .map(|degrees| degrees.into_iter().map(RotationRad::from_degrees).collect())
                .unwrap_or_default(),
            preferred_rotations: wire
                .preferred_rotations
                .map(|degrees| degrees.into_iter().map(RotationRad::from_degrees).collect())
                .unwrap_or_default(),
        }
    }
}
