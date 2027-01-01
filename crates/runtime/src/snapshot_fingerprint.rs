//! `SnapshotFingerprint` - the per-process value diffed between two
//! published snapshots to decide whether the process table changed.

use process_manager_model::ContractInstance;
use process_manager_model::ProcessConfig;
use process_manager_model::ProcessInfo;
use process_manager_model::ProcessState;
use smearor_commons_geometry::Rotation;
use smearor_presentation_model::PresentationReport;
use smearor_rotation_model::RotationReport;
use smearor_theme_model::StyleReport;
use smearor_translucency_model::SurfaceReport;
use std::sync::Arc;

/// The fields of a [`ProcessInfo`] the runtime watches for changes.
///
/// Compared per `ProcessId` between snapshot polls: a differing
/// fingerprint republishes the snapshot, `state` additionally drives
/// transition-event derivation. `rotation` and `config` participate so
/// `SetRotation` and the `io.smearor.*` property merges refresh
/// `ListProcesses` consumers even though they produce no lifecycle
/// transition.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SnapshotFingerprint {
    /// The process's lifecycle state.
    pub state: ProcessState,
    /// The tracked OS pid - a respawn under an unchanged state and
    /// config still republishes: the bus-side discovery resolves
    /// name owners by pid, so the snapshot must carry the new one.
    pub pid: u32,
    /// The process's current view orientation.
    pub rotation: Option<Rotation>,
    /// The desired configuration - value-compared so `Set*`/`Report*`
    /// merges republish the snapshot.
    pub config: Arc<ProcessConfig>,

    /// The mirrored `Rotation1` live report (`SupportedProperties`) -
    /// value-compared like `presentation_report`.
    pub rotation_report: RotationReport,

    /// The mirrored `Presentation1` live report - value-compared so
    /// `ReportPresentation`/`PropertiesChanged` republish the snapshot.
    pub presentation_report: PresentationReport,

    /// The mirrored `Style1` live report (`KnownColorNames`) -
    /// value-compared like `presentation_report`.
    pub style_report: StyleReport,

    /// The mirrored `Surface1` live report (`ClickThroughRegion`) -
    /// value-compared like `presentation_report`.
    pub surface_report: SurfaceReport,

    /// The named-instance live contract state - value-compared so
    /// instance reports/rotations republish the snapshot instead of
    /// being swallowed as a no-op.
    pub instances: Vec<ContractInstance>,
}

impl From<&ProcessInfo> for SnapshotFingerprint {
    fn from(info: &ProcessInfo) -> Self {
        Self {
            state: info.state,
            pid: info.pid,
            rotation: info.rotation,
            config: info.config.clone(),
            rotation_report: info.rotation_report.clone(),
            presentation_report: info.presentation_report.clone(),
            style_report: info.style_report.clone(),
            surface_report: info.surface_report.clone(),
            instances: info.instances.clone(),
        }
    }
}
