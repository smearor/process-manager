//! `BackgroundArgs` - `set-background`/`set-child-background` arguments.

use crate::args::InstanceFlag;
use crate::args::SelectorFlags;
use crate::parse;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use std::str::FromStr;

/// `set-background <id|--label> <color> <opacity>`.
#[derive(Debug, clap::Args)]
pub struct BackgroundArgs {
    /// The process to update.
    #[command(flatten)]
    pub selector: SelectorFlags,
    /// The contract instance to update (absent = canonical surface).
    #[command(flatten)]
    pub instance: InstanceFlag,
    /// CSS color (`#rrggbb`, `rgb(...)`, ...).
    #[arg(value_parser = Color::<f64>::from_str)]
    pub color: Color<f64>,
    /// Opacity `0.0..=1.0` (clamped).
    #[arg(value_parser = parse::alpha)]
    pub opacity: Alpha,
}
