//! `StyleCommand` - the `style` subcommand dispatch.

use clap::Subcommand;

use crate::args::report::ReportArgs;
use crate::args::style::ColorSchemeArgs;
use crate::args::style::NamedColorsArgs;
use crate::args::style::StyleModeArgs;
use crate::args::style::StylesheetArgs;
use crate::args::style::ThemeNameArgs;

/// Style1 setters plus the `report` batch path.
#[derive(Debug, Subcommand)]
pub enum StyleCommand {
    /// Set the requested color scheme.
    SetColorScheme(ColorSchemeArgs),
    /// Set the requested `gtk-theme-name`.
    SetThemeName(ThemeNameArgs),
    /// Set `name -> CSS color` overrides (`NAME=COLOR` pairs).
    SetNamedColors(NamedColorsArgs),
    /// Set the inline CSS of the child's dedicated stylesheet provider.
    SetStylesheet(StylesheetArgs),
    /// Set the declared rollout participation.
    SetStyleMode(StyleModeArgs),
    /// Report actual Style1 state (desired-state batch, no live apply).
    Report(ReportArgs),
}
