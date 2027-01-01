//! `StyleContractView` - the nested GraphQL view of the
//! `io.smearor.Style1` contract set (desired `StyleConfig` fields +
//! live `StyleReport` mirrors).
//!
//! Field logic stays in [`ContractFields`] - the resolvers here are
//! schema plumbing only (unprefixed property names; the nesting
//! under `contracts.style` already scopes them).

use crate::process::contract_fields::ContractFields;
use smearor_theme_model::ColorScheme;
use smearor_theme_model::NamedColors;
use smearor_theme_model::ThemeName;

/// The nested view of the `Style1` contract set - exposed as
/// `contracts.style` on `Process` and `ContractInstanceView`. Only
/// the `Style1` slots of `fields` are populated.
pub struct StyleContractView<'a> {
    /// The field slice - `Style1` slots populated, the rest `None`.
    pub fields: ContractFields<'a>,
}

#[async_graphql::Object]
impl StyleContractView<'_> {
    /// `ColorScheme` (Style1) - the requested color scheme.
    async fn color_scheme(&self) -> Option<ColorScheme> {
        self.fields.color_scheme()
    }

    /// `ThemeName` (Style1) - the requested `gtk-theme-name`.
    async fn theme_name(&self) -> Option<ThemeName> {
        self.fields.theme_name()
    }

    /// `NamedColors` (Style1) - `name -> CSS color` overrides.
    async fn named_colors(&self) -> Option<async_graphql::Json<NamedColors>> {
        self.fields.named_colors()
    }

    /// `KnownColorNames` (Style1) - the named-color slots the child
    /// declares; `None` while no vocabulary was reported.
    async fn known_color_names(&self) -> Option<Vec<String>> {
        self.fields.style_known_color_names()
    }

    /// `SupportedProperties` (Style1) - the contract properties the
    /// child's style backend declares; `None` while unreported.
    async fn supported_properties(&self) -> Option<Vec<String>> {
        self.fields.style_supported_properties()
    }
}
