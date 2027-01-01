//! The `style` subcommand tree, mirroring the `io.smearor.Style1`
//! contract surface - one args type per file.

mod color_scheme_args;
mod command;
mod named_colors_args;
mod style_args;
mod style_mode_args;
mod stylesheet_args;
mod theme_name_args;

pub use color_scheme_args::ColorSchemeArgs;
pub use command::StyleCommand;
pub use named_colors_args::NamedColorsArgs;
pub use style_args::StyleArgs;
pub use style_mode_args::StyleModeArgs;
pub use stylesheet_args::StylesheetArgs;
pub use theme_name_args::ThemeNameArgs;
