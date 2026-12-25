use serde::Deserialize;
use serde::Serialize;
use smearor_theme_model::ColorScheme;
use smearor_theme_model::NamedColors;
use smearor_theme_model::StyleProperty;
use smearor_theme_model::env;

/// Spawn-time theme styling injected through `IO_SMEAROR_STYLE_*`
/// environment variables - the desired-state seed for the
/// `io.smearor.Style1` contract (smearor-theme).
///
/// Every field is optional: `None` leaves the variable absent, so the
/// child keeps its own default or whatever it resolved otherwise.
/// The daemon is the source of truth: values stored in
/// [`ProcessConfig::style`](crate::ProcessConfig) are re-injected on
/// every restart, and runtime `Set*` calls carry into the next
/// incarnation.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
#[must_use]
pub struct StyleConfig {
    /// `ColorScheme` - the color scheme preference.
    pub color_scheme: Option<ColorScheme>,

    /// `ThemeName` - the GTK theme name (e.g. `"Adwaita"`).
    pub theme_name: Option<String>,

    /// `NamedColors` - name → CSS color overrides applied over the
    /// theme's palette. `Some` with an empty map injects an empty
    /// variable, which clears all named colors on the child.
    pub named_colors: Option<NamedColors>,
}

impl StyleConfig {
    /// The `(env name, value)` pairs to inject at spawn - in
    /// `io.smearor.Style1` property order. `named_colors` encodes
    /// through the shared [`NamedColors`] `Display` codec
    /// (`name=color;name2=color2`, no trailing separator).
    pub fn env_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        if let Some(scheme) = self.color_scheme {
            pairs.push((env::IO_SMEAROR_STYLE_COLOR_SCHEME, scheme.to_string()));
        }
        if let Some(name) = &self.theme_name {
            pairs.push((env::IO_SMEAROR_STYLE_THEME_NAME, name.clone()));
        }
        if let Some(colors) = &self.named_colors {
            pairs.push((env::IO_SMEAROR_STYLE_NAMED_COLORS, colors.to_string()));
        }
        pairs
    }

    /// Applies one `io.smearor.Style1` property to the desired state -
    /// the typed inverse of [`Self::env_pairs`].
    pub fn apply(&mut self, property: StyleProperty) {
        match property {
            StyleProperty::ColorScheme(scheme) => self.color_scheme = Some(scheme),
            StyleProperty::ThemeName(name) => self.theme_name = Some(name),
            StyleProperty::NamedColors(colors) => self.named_colors = Some(colors),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_env_pairs_empty() {
        assert!(StyleConfig::default().env_pairs().is_empty());
    }

    #[test]
    fn test_env_pairs_full() {
        let config = StyleConfig {
            color_scheme: Some(ColorScheme::ForceDark),
            theme_name: Some("Adwaita".to_string()),
            named_colors: Some(NamedColors::from_str("accent_color=#dc0073;window_bg_color=#202020").expect("valid named colors")),
        };
        assert_eq!(
            config.env_pairs(),
            vec![
                ("IO_SMEAROR_STYLE_COLOR_SCHEME", "force-dark".to_string()),
                ("IO_SMEAROR_STYLE_THEME_NAME", "Adwaita".to_string()),
                ("IO_SMEAROR_STYLE_NAMED_COLORS", "accent_color=#dc0073;window_bg_color=#202020".to_string()),
            ]
        );
    }

    #[test]
    fn test_env_pairs_named_colors_no_trailing_separator() {
        let config = StyleConfig {
            named_colors: Some(NamedColors::from_str("a=#fff").expect("valid named colors")),
            ..StyleConfig::default()
        };
        let pairs = config.env_pairs();
        assert_eq!(pairs, vec![("IO_SMEAROR_STYLE_NAMED_COLORS", "a=#fff".to_string())]);
    }

    #[test]
    fn test_env_pairs_empty_map_clears() {
        let config = StyleConfig {
            named_colors: Some(NamedColors::default()),
            ..StyleConfig::default()
        };
        assert_eq!(config.env_pairs(), vec![("IO_SMEAROR_STYLE_NAMED_COLORS", String::new())]);
    }

    #[test]
    fn test_apply() {
        let mut config = StyleConfig::default();
        config.apply(StyleProperty::ColorScheme(ColorScheme::PreferLight));
        assert_eq!(config.color_scheme, Some(ColorScheme::PreferLight));
        config.apply(StyleProperty::NamedColors(NamedColors::from_str("a=#fff;b=#000").expect("valid named colors")));
        assert_eq!(config.named_colors.as_ref().map(|colors| colors.as_map().len()), Some(2));
        config.apply(StyleProperty::ThemeName("Adwaita".to_string()));
        assert_eq!(config.theme_name.as_deref(), Some("Adwaita"));
    }

    /// `apply` round-trips with the contract's wire codec: a property
    /// parsed from `from_wire` lands in the matching config field.
    #[test]
    fn test_apply_from_wire() {
        let mut config = StyleConfig::default();
        let property = StyleProperty::from_wire("ColorScheme", "force-dark").expect("parses");
        config.apply(property);
        assert_eq!(config.env_pairs(), vec![("IO_SMEAROR_STYLE_COLOR_SCHEME", "force-dark".to_string())]);
    }

    #[test]
    fn test_serde_field_names() {
        let config: StyleConfig = serde_json::from_str(r##"{"colorScheme":"prefer-dark","namedColors":{"accent_color":"#fff"}}"##).unwrap_or_default();
        assert_eq!(config.color_scheme, Some(ColorScheme::PreferDark));
        assert_eq!(config.named_colors.map(|colors| colors.as_map().len()), Some(1));
    }
}
