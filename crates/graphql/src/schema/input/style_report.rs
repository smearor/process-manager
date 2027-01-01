use async_graphql::InputObject;
use async_graphql::Json;
use smearor_theme_model::ColorScheme;
use smearor_theme_model::KnownColorNames;
use smearor_theme_model::NamedColors;
use smearor_theme_model::StyleMode;
use smearor_theme_model::StyleProperty;
use smearor_theme_model::Stylesheet;
use smearor_theme_model::SupportedProperties;
use smearor_theme_model::ThemeName;

/// The `io.smearor.Style1` properties a process reports as its actual
/// state - the GraphQL spelling of the contract's `a{sv}` property map
/// (`ReportStyle` on D-Bus).
#[derive(InputObject)]
pub struct StyleReportInput {
    /// `ColorScheme` - the color scheme in use.
    pub color_scheme: Option<ColorScheme>,
    /// `ThemeName` - the `gtk-theme-name` in use.
    pub theme_name: Option<ThemeName>,
    /// `NamedColors` - `name -> CSS color` overrides in use.
    pub named_colors: Option<Json<NamedColors>>,
    /// `Stylesheet` - the pushed inline CSS in use.
    pub stylesheet: Option<Stylesheet>,
    /// `StyleMode` - the declared rollout participation in use.
    pub style_mode: Option<StyleMode>,
    /// `KnownColorNames` - the named-color slots the backend honors
    /// (read-only).
    pub known_color_names: Option<Json<KnownColorNames>>,
    /// `SupportedProperties` - the contract properties the backend
    /// declares (read-only).
    pub supported_properties: Option<Vec<String>>,
}

impl StyleReportInput {
    /// The reported properties in contract order.
    pub fn into_properties(self) -> Vec<StyleProperty> {
        let mut properties = Vec::new();
        if let Some(scheme) = self.color_scheme {
            properties.push(StyleProperty::ColorScheme(scheme));
        }
        if let Some(name) = self.theme_name {
            properties.push(StyleProperty::ThemeName(name));
        }
        if let Some(Json(colors)) = self.named_colors {
            properties.push(StyleProperty::NamedColors(colors));
        }
        if let Some(css) = self.stylesheet {
            properties.push(StyleProperty::Stylesheet(css));
        }
        if let Some(mode) = self.style_mode {
            properties.push(StyleProperty::StyleMode(mode));
        }
        if let Some(Json(names)) = self.known_color_names {
            properties.push(StyleProperty::KnownColorNames(names));
        }
        if let Some(names) = self.supported_properties {
            properties.push(StyleProperty::SupportedProperties(SupportedProperties::from(names)));
        }
        properties
    }
}
