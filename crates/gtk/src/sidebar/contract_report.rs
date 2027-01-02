//! `ContractReport` - which report a row's `SupportedProperties`
//! visibility gate reads from.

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
