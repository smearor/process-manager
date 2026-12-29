//! The `*Report::supported_properties` accessors - which report a
//! row's `SupportedProperties` visibility gate reads from.

use process_manager_model::ProcessInfo;

/// Which `*Report::supported_properties` a row's visibility gates on.
#[derive(Clone, Copy)]
pub(crate) enum ContractReport {
    /// `io.smearor.Rotation1` rows.
    Rotation,
    /// `io.smearor.Style1` rows.
    Style,
    /// `io.smearor.Surface1` rows.
    Surface,
    /// `io.smearor.Presentation1` rows.
    Presentation,
}

/// The report's `supported_properties` list for a contract group -
/// the D-Bus property names the backend declared.
pub(crate) fn supported_names(info: &ProcessInfo, report: ContractReport) -> &[String] {
    match report {
        ContractReport::Rotation => &info.rotation_report.supported_properties,
        ContractReport::Style => &info.style_report.supported_properties,
        ContractReport::Surface => &info.surface_report.supported_properties,
        ContractReport::Presentation => &info.presentation_report.supported_properties,
    }
}
