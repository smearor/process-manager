//! `RotationContractWire` - decode target for `contracts.rotation`
//! (the `Rotation1` live report).

use serde::Deserialize;
use smearor_rotation_model::RotationMode;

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
