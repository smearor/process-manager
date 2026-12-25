//! `StyleArgs` - the `style` subcommand tree, mirroring the
//! `io.smearor.Style1` contract surface.

use clap::Subcommand;

use crate::args::SelectorFlags;
use crate::args::report::ReportArgs;
use crate::parse;
use process_manager_client::theme_model::ColorScheme;

/// `style <subcommand>` - `io.smearor.Style1` contract calls.
#[derive(Debug, clap::Args)]
pub struct StyleArgs {
    /// The contract operation.
    #[command(subcommand)]
    pub command: StyleCommand,
}

/// Style1 setters plus the `report` batch path.
#[derive(Debug, Subcommand)]
pub enum StyleCommand {
    /// Set the requested color scheme.
    SetColorScheme(ColorSchemeArgs),
    /// Set the requested `gtk-theme-name`.
    SetThemeName(ThemeNameArgs),
    /// Set `name -> CSS color` overrides (`NAME=COLOR` pairs).
    SetNamedColors(NamedColorsArgs),
    /// Report actual Style1 state (desired-state batch, no live apply).
    Report(ReportArgs),
}

/// `set-color-scheme <id|--label> <scheme>`.
#[derive(Debug, clap::Args)]
pub struct ColorSchemeArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// default|prefer-light|prefer-dark|force-light|force-dark.
    #[arg(value_parser = parse::color_scheme)]
    pub scheme: ColorScheme,
}

/// `set-theme-name <id|--label> <name>`.
#[derive(Debug, clap::Args)]
pub struct ThemeNameArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// The GTK theme name.
    pub name: String,
}

/// `set-named-colors <id|--label> <NAME=COLOR>...`.
#[derive(Debug, clap::Args)]
pub struct NamedColorsArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// `NAME=COLOR` pairs (e.g. `accent=#dc0073`).
    #[arg(required = true)]
    pub colors: Vec<String>,
}
