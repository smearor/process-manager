//! `StyleFields` - the borrowed desired/live slot pair for
//! `io.smearor.Style1`.
//!
//! The single implementation of every `Style1` field resolution;
//! `StyleContractView` delegates to these methods.

use smearor_theme_model::ColorScheme;
use smearor_theme_model::NamedColors;
use smearor_theme_model::StyleConfig;
use smearor_theme_model::StyleReport;
use smearor_theme_model::ThemeName;

/// Desired `StyleConfig` slot paired with the live `StyleReport`
/// mirror.
#[derive(Debug, Clone, Copy, Default)]
pub struct StyleFields<'a> {
    /// Desired `Style1` config slot.
    pub desired: Option<&'a StyleConfig>,
    /// Live `Style1` report mirror.
    pub report: Option<&'a StyleReport>,
}

impl StyleFields<'_> {
    /// `ColorScheme` (Style1) - the requested color scheme.
    pub fn color_scheme(&self) -> Option<ColorScheme> {
        self.desired?.color_scheme
    }

    /// `ThemeName` (Style1) - the requested `gtk-theme-name`.
    pub fn theme_name(&self) -> Option<ThemeName> {
        self.desired?.theme_name.clone()
    }

    /// `NamedColors` (Style1) - `name -> CSS color` overrides.
    pub fn named_colors(&self) -> Option<async_graphql::Json<NamedColors>> {
        self.desired?.named_colors.clone().map(async_graphql::Json)
    }

    /// `KnownColorNames` (Style1) - the named-color slots the child
    /// declares; `None` while no vocabulary was reported.
    pub fn known_color_names(&self) -> Option<Vec<String>> {
        let names = &self.report?.known_color_names;
        (!names.is_empty()).then(|| names.iter().map(|name| name.as_str().to_string()).collect())
    }

    /// `SupportedProperties` (Style1) - the contract properties the
    /// child's style backend declares; `None` while unreported.
    pub fn supported_properties(&self) -> Option<Vec<String>> {
        let names = &self.report?.supported_properties;
        (!names.is_empty()).then(|| names.clone())
    }
}
