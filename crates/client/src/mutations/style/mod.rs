//! `io.smearor.Style1` setters - `process(id)`/`processes(label)`
//! mutations plus the `report_style` batch path.

mod report;

pub use report::StyleReportInput;

contract_setters! {
    /// `ColorScheme` - the requested color scheme.
    mod set_color_scheme {
        #[arguments(scheme: $scheme)]
        scheme: crate::contract_args::ColorSchemeArgument,
    }

    /// `ThemeName` - the requested `gtk-theme-name`.
    mod set_theme_name {
        #[arguments(name: $name)]
        name: String,
    }

    /// `NamedColors` - `name -> CSS color` overrides.
    mod set_named_colors {
        #[arguments(colors: $colors)]
        colors: crate::contract_args::NamedColorsArgument,
    }

    /// `Stylesheet` - inline CSS for the child's dedicated provider.
    mod set_stylesheet {
        #[arguments(css: $css)]
        css: String,
    }

    /// `StyleMode` - the declared rollout participation.
    mod set_style_mode {
        #[arguments(mode: $mode)]
        mode: crate::contract_args::StyleModeArgument,
    }
}
