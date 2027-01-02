//! `ContractSlots` - the borrowed desired-state and report slots a
//! tracked process exposes to contract writes. `Process` and
//! `ExternalProcess` produce it via their `slots()` accessor so the
//! `set_*_property`/`set_*_property_label` paths address both through
//! one shape instead of duplicating the managed/external branches.

use process_manager_model::ContractInstance;
use process_manager_model::Label;
use process_manager_model::ProcessConfig;
use smearor_presentation_model::PresentationReport;
use smearor_rotation_model::RotationReport;
use smearor_theme_model::StyleReport;
use smearor_translucency_model::SurfaceReport;
use std::sync::Arc;

/// The contract-write view into a tracked process - holds mutable
/// borrows of the desired-state config, the named-instance mirrors
/// and the four canonical report mirrors.
pub(crate) struct ContractSlots<'a> {
    /// The process's label - `*_property_label` writes match on it.
    pub(crate) label: &'a Label,

    /// The desired-state config - `Arc`-swapped on writable property
    /// merges (`config.instances[i]` grows on optimistic writes).
    pub(crate) config: &'a mut Arc<ProcessConfig>,

    /// The named-instance report mirrors - grown observation- or
    /// write-driven.
    pub(crate) instances: &'a mut Vec<ContractInstance>,

    /// The canonical `Rotation1` report mirror.
    pub(crate) rotation_report: &'a mut RotationReport,

    /// The canonical `Style1` report mirror.
    pub(crate) style_report: &'a mut StyleReport,

    /// The canonical `Surface1` report mirror.
    pub(crate) surface_report: &'a mut SurfaceReport,

    /// The canonical `Presentation1` report mirror.
    pub(crate) presentation_report: &'a mut PresentationReport,
}

/// Implements the `slots()` accessor producing [`ContractSlots`] on a
/// process type - `Process` and `ExternalProcess` carry identically
/// named fields, so the borrow bundle is written once here.
macro_rules! impl_contract_slots {
    ($ty:ty) => {
        impl $ty {
            /// The contract-write view - borrows the desired config,
            /// the instance mirrors and the four canonical report
            /// slots so `set_*_property` paths share one shape across
            /// managed processes and externals.
            pub(crate) fn slots(&mut self) -> $crate::process::ContractSlots<'_> {
                $crate::process::ContractSlots {
                    label: &self.label,
                    config: &mut self.config,
                    instances: &mut self.instances,
                    rotation_report: &mut self.rotation_report,
                    style_report: &mut self.style_report,
                    surface_report: &mut self.surface_report,
                    presentation_report: &mut self.presentation_report,
                }
            }
        }
    };
}

pub(crate) use impl_contract_slots;
