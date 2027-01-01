//! Arguments for the `io.smearor.Style1` tools - one args type per
//! contract method.

mod report_style_args;
mod set_color_scheme_args;
mod set_named_colors_args;
mod set_style_mode_args;
mod set_stylesheet_args;
mod set_theme_name_args;

pub use report_style_args::ReportStyleArgs;
pub use set_color_scheme_args::SetColorSchemeArgs;
pub use set_named_colors_args::SetNamedColorsArgs;
pub use set_style_mode_args::SetStyleModeArgs;
pub use set_stylesheet_args::SetStylesheetArgs;
pub use set_theme_name_args::SetThemeNameArgs;
