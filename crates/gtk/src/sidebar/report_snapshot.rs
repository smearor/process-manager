//! `ReportSnapshot` - the `ProcessInfo` slice a
//! `ReportRotationBackend` serves between populate passes.

use smearor_commons_geometry::RotationRad;
use smearor_rotation_model::AllowedRotations;
use smearor_rotation_model::RotationMode;

/// The latest `ProcessInfo` slice the backend's getters serve.
#[derive(Debug)]
pub(crate) struct ReportSnapshot {
    /// `Rotation` - `ProcessInfo.rotation`, config fallback.
    pub(crate) rotation: RotationRad,
    /// `RotationMode` - defaults to `free` until reported.
    pub(crate) rotation_mode: RotationMode,
    /// `AllowedRotations` - the `steps` vocabulary.
    pub(crate) allowed_rotations: AllowedRotations,
    /// `PreferredRotations` - the `free` mode's soft snap targets.
    pub(crate) preferred_rotations: AllowedRotations,
}

impl Default for ReportSnapshot {
    fn default() -> Self {
        Self {
            rotation: RotationRad::new(0.0),
            rotation_mode: RotationMode::default(),
            allowed_rotations: AllowedRotations::default(),
            preferred_rotations: AllowedRotations::default(),
        }
    }
}
