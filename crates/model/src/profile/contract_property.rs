//! `ContractProperty` - one writable `io.smearor.*` property value from
//! any of the four contract interfaces.
//!
//! [`ContractProfile::properties`](crate::profile::ContractProfile::properties)
//! expands a profile into this flat form; the runtime dispatches each
//! value onto the matching `set_*_property` path.

use smearor_presentation_model::PresentationProperty;
use smearor_rotation_model::RotationProperty;
use smearor_theme_model::StyleProperty;
use smearor_translucency_model::SurfaceProperty;

/// One writable contract property, tagged by interface - the flat
/// expansion of a [`crate::profile::ContractProfile`]'s sections.
#[derive(Debug, Clone, PartialEq)]
#[must_use]
pub enum ContractProperty {
    /// An `io.smearor.Rotation1` property.
    Rotation(RotationProperty),
    /// An `io.smearor.Surface1` property.
    Surface(SurfaceProperty),
    /// An `io.smearor.Style1` property.
    Style(StyleProperty),
    /// An `io.smearor.Presentation1` property.
    Presentation(PresentationProperty),
}
