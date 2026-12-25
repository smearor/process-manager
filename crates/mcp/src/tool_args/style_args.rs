//! Arguments for the `io.smearor.Style1` tools - one args type per
//! contract method.

use process_manager_model::Label;
use process_manager_model::ProcessId;
use schemars::JsonSchema;
use serde::Deserialize;
use smearor_theme_model::ColorScheme;
use smearor_theme_model::NamedColors;
use smearor_theme_model::StyleProperty;

/// Arguments for `set_color_scheme`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetColorSchemeArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `ColorScheme` - the requested color scheme (`"default"`,
    /// `"prefer-light"`, `"prefer-dark"`, `"force-light"`,
    /// `"force-dark"`).
    pub scheme: ColorScheme,
}

/// Arguments for `set_theme_name`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetThemeNameArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `ThemeName` - the requested `gtk-theme-name`.
    pub name: String,
}

/// Arguments for `set_named_colors`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetNamedColorsArgs {
    /// Identifier of the target process (mutually exclusive with `label`).
    pub id: Option<ProcessId>,
    /// Label whose processes are targeted (mutually exclusive with `id`).
    pub label: Option<Label>,
    /// `NamedColors` - `name -> CSS color` overrides, e.g.
    /// `{"accent": "#dc0073"}`.
    pub colors: NamedColors,
}

/// Arguments for `report_style`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReportStyleArgs {
    /// Identifier of the reporting process.
    pub id: ProcessId,
    /// The `io.smearor.Style1` properties the process reports as its
    /// actual state - e.g. `[{"themeName": "Adwaita-dark"}]`.
    pub properties: Vec<StyleProperty>,
}
