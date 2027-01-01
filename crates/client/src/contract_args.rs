//! GraphQL argument bindings for the contract setters - thin
//! `serde(transparent)` newtypes around the sibling model types.
//!
//! The wrappers exist for two reasons: `cynic`'s coercion/`Variable`
//! impls can only live in this crate for local types (orphan rule),
//! and the schema enums are `SCREAMING_SNAKE_CASE` while the sibling
//! serde vocabulary is kebab-case - the `Serialize` impls below
//! translate the wire name.

use serde::Serializer;
use smearor_commons_geometry::Rotation;
use smearor_commons_layer::Anchors;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::KeyboardInteractivity;
use smearor_commons_layer::Margins;
use smearor_commons_layer::SmearorLayer;
use smearor_rotation_model::AnimationKind;
use smearor_rotation_model::FillStrategy;
use smearor_rotation_model::RotationMode;
use smearor_theme_model::ColorScheme;
use smearor_theme_model::KnownColorNames;
use smearor_theme_model::NamedColors;
use smearor_theme_model::StyleMode;
use smearor_translucency_model::AnimationEasing;

/// The GraphQL enum spelling of a serde-serialized model enum:
/// `force-dark`/`ease-in-out`/`rotation-zoom` become
/// `FORCE_DARK`/`EASE_IN_OUT`/`ROTATION_ZOOM`.
fn schema_enum_name<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
        .to_uppercase()
        .replace('-', "_")
}

/// Binds a local newtype to a schema enum marker - serde emits the
/// `SCREAMING_SNAKE` variant name.
macro_rules! contract_arg_enum {
    ($type:ident($inner:ty) => $marker:ident, $name:literal, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone)]
        pub struct $type(pub $inner);

        impl From<$inner> for $type {
            fn from(value: $inner) -> Self {
                Self(value)
            }
        }

        impl serde::Serialize for $type {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(&schema_enum_name(&self.0))
            }
        }

        impl<'de> serde::Deserialize<'de> for $type {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                // The schema's `SCREAMING_SNAKE` spelling maps back to
                // the model's kebab-case wire name.
                let name = String::deserialize(deserializer)?.to_lowercase().replace('_', "-");
                let inner = serde_json::from_value::<$inner>(serde_json::json!(name)).map_err(serde::de::Error::custom)?;
                Ok(Self(inner))
            }
        }

        impl cynic::Enum for $type {
            type SchemaType = process_manager_model::schema::$marker;
        }

        cynic::impl_coercions!($type, process_manager_model::schema::$marker);

        impl process_manager_model::schema::variable::Variable for $type {
            const TYPE: cynic::variables::VariableType = cynic::variables::VariableType::Named($name);
        }
    };
}

/// Binds a local newtype to a schema enum whose items keep the model's
/// lowercase wire spelling (`windowed`, `top`, ...) - the
/// `smearor-commons-layer` enums rename their GraphQL items to
/// `lowercase`, so serde passes the inner value through verbatim.
macro_rules! contract_arg_enum_lowercase {
    ($type:ident($inner:ty) => $marker:ident, $name:literal, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, serde::Serialize)]
        #[serde(transparent)]
        pub struct $type(pub $inner);

        impl From<$inner> for $type {
            fn from(value: $inner) -> Self {
                Self(value)
            }
        }

        impl<'de> serde::Deserialize<'de> for $type {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                Ok(Self(<$inner>::deserialize(deserializer)?))
            }
        }

        impl cynic::Enum for $type {
            type SchemaType = process_manager_model::schema::$marker;
        }

        cynic::impl_coercions!($type, process_manager_model::schema::$marker);

        impl process_manager_model::schema::variable::Variable for $type {
            const TYPE: cynic::variables::VariableType = cynic::variables::VariableType::Named($name);
        }
    };
}

/// Binds a local newtype to a schema scalar - serde passes the inner
/// shape through verbatim (`{"QuarterTurn": "Deg90"}`, `{"accent": "#…"}`).
macro_rules! contract_arg_scalar {
    ($type:ident($inner:ty) => $marker:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, serde::Serialize)]
        #[serde(transparent)]
        pub struct $type(pub $inner);

        impl From<$inner> for $type {
            fn from(value: $inner) -> Self {
                Self(value)
            }
        }

        cynic::impl_scalar!($type, $marker, process_manager_model::schema);
    };
}

contract_arg_scalar!(RotationArgument(Rotation) => Rotation, "`rotation` argument - the `Rotation` scalar (snapped or free angle).");
contract_arg_enum!(FillStrategyArgument(FillStrategy) => FillStrategy, "FillStrategy", "`strategy` argument - the `FillStrategy` enum.");
contract_arg_enum!(AnimationKindArgument(AnimationKind) => AnimationKind, "AnimationKind", "`kind` argument - the `AnimationKind` enum.");
contract_arg_enum!(AnimationEasingArgument(AnimationEasing) => AnimationEasing, "AnimationEasing", "`easing` argument - the `AnimationEasing` enum.");
contract_arg_enum!(ColorSchemeArgument(ColorScheme) => ColorScheme, "ColorScheme", "`scheme` argument - the `ColorScheme` enum.");
contract_arg_enum!(StyleModeArgument(StyleMode) => StyleMode, "StyleMode", "`mode` argument/`styleMode` field - the `StyleMode` enum.");
contract_arg_enum_lowercase!(DisplayModeArgument(DisplayMode) => DisplayMode, "DisplayMode", "`mode` argument - the `DisplayMode` enum.");
contract_arg_enum_lowercase!(SmearorLayerArgument(SmearorLayer) => SmearorLayer, "SmearorLayer", "`layer` argument - the `SmearorLayer` enum.");
contract_arg_scalar!(NamedColorsArgument(NamedColors) => JSON, "`colors` argument - the `NamedColors` map as `JSON`.");
contract_arg_scalar!(KnownColorNamesArgument(KnownColorNames) => JSON, "`names` argument - the `KnownColorNames` list as `JSON`.");
contract_arg_scalar!(AnchorsArgument(Anchors) => JSON, "`anchors` argument - the `Anchors` edge list as `JSON`.");
contract_arg_scalar!(MarginsArgument(Margins) => JSON, "`margins` argument - the `Margins` edge map as `JSON`.");
contract_arg_enum_lowercase!(KeyboardInteractivityArgument(KeyboardInteractivity) => KeyboardInteractivity, "KeyboardInteractivity", "`keyboardInteractivity` argument - the `KeyboardInteractivity` enum.");
contract_arg_enum_lowercase!(RotationModeArgument(RotationMode) => RotationMode, "RotationMode", "`rotationMode` argument/field - the `RotationMode` enum.");

#[cfg(test)]
mod tests {
    use super::ColorSchemeArgument;
    use super::DisplayModeArgument;
    use super::FillStrategyArgument;
    use smearor_commons_layer::DisplayMode;
    use smearor_rotation_model::FillStrategy;
    use smearor_theme_model::ColorScheme;

    /// The serde wire name must match the schema's enum spelling.
    #[test]
    fn enum_args_serialize_screaming() {
        let scheme = serde_json::to_value(ColorSchemeArgument(ColorScheme::ForceDark)).expect("serialize");
        assert_eq!(scheme, "FORCE_DARK");
        let strategy = serde_json::to_value(FillStrategyArgument(FillStrategy::Cover)).expect("serialize");
        assert_eq!(strategy, "COVER");
    }

    /// The commons-layer enums keep their lowercase wire spelling on
    /// the schema.
    #[test]
    fn enum_args_serialize_lowercase() {
        let mode = serde_json::to_value(DisplayModeArgument(DisplayMode::Fullscreen)).expect("serialize");
        assert_eq!(mode, "fullscreen");
    }
}
