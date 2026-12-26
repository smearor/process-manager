//! `contract_state` - live contract values read back from managed
//! children.
//!
//! The desired-state in [`ProcessInfo::config`] only carries what the
//! spawn args and later `Set*` calls recorded - a process started
//! without contract configuration shows `null` there although its
//! `io.smearor.*` interfaces serve real values. [`ContractStateSource`]
//! closes that gap: for every interface the [`ServiceMap`] discovered
//! on the child's bus name it calls `org.freedesktop.DBus.Properties`
//! `GetAll` and applies the typed properties onto the config via
//! `*Config::apply`, so GraphQL readers see the effective current
//! state.
//!
//! Publishing is best-effort through an `Arc<OnceLock>`: `serve` fills
//! it once the session connection exists; consumers (the GraphQL
//! resolvers) see `None` on bus-less hosts and serve desired-state
//! only.

use std::collections::BTreeMap;
use std::collections::HashMap;
use std::sync::Arc;

use process_manager_model::PresentationConfig;
use process_manager_model::ProcessInfo;
use process_manager_model::RotationConfig;
use process_manager_model::SmearorInterface;
use process_manager_model::StyleConfig;
use process_manager_model::SurfaceConfig;
use smearor_commons_geometry::Rotation;
use smearor_presentation_model::PresentationProperty;
use smearor_rotation_model::RotationProperty;
use smearor_theme_model::NamedColors;
use smearor_theme_model::StyleProperty;
use smearor_translucency_model::SurfaceProperty;
use tracing::debug;
use zbus::Connection;
use zbus::Dict;
use zbus::OwnedVariant;

use crate::discovery::ServiceMap;

/// Reads a managed child's live `io.smearor.*` contract properties
/// over the session-bus connection.
pub struct ContractStateSource {
    /// The session-bus connection `serve` already owns.
    connection: Connection,
    /// Which bus name/interfaces each managed process serves.
    services: ServiceMap,
}

impl ContractStateSource {
    /// Wraps the connection/discovery pair `serve` built.
    pub fn new(connection: Connection, services: ServiceMap) -> Self {
        Self { connection, services }
    }

    /// Merges the child's live contract values into `info.config`
    /// (live wins over recorded desired state). Does nothing when the
    /// process serves no contracts; a failing `GetAll` skips just that
    /// interface - the rest still applies.
    pub async fn apply_live(&self, info: &mut ProcessInfo) {
        let Some(child) = self.services.get(info.id) else { return };
        // The engine snapshot keeps `capabilities` at spawn-time empty;
        // overlay the discovery result here so GraphQL matches the
        // D-Bus ListProcesses overlay.
        info.capabilities = child.interfaces.clone();
        for &interface in &child.interfaces {
            match self.get_all(child.bus_name.as_str(), interface).await {
                Ok(properties) => apply_properties(info, interface, &properties),
                Err(error) => debug!("GetAll on {}.{} failed ({}): keeping desired state", child.bus_name, interface.dbus_name(), error),
            }
        }
    }

    /// `org.freedesktop.DBus.Properties.GetAll` on one contract
    /// interface - the `a{sv}` payload the child currently serves.
    async fn get_all(&self, bus_name: &str, interface: SmearorInterface) -> zbus::Result<HashMap<String, OwnedVariant>> {
        let reply = self
            .connection
            .call_method(
                Some(bus_name),
                interface.object_path(),
                Some("org.freedesktop.DBus.Properties"),
                "GetAll",
                &interface.dbus_name(),
            )
            .await?;
        reply.body().deserialize()
    }
}

/// Applies a `GetAll` payload to the matching `info.config` section -
/// unknown property names and undecodable values are ignored.
fn apply_properties(info: &mut ProcessInfo, interface: SmearorInterface, properties: &HashMap<String, OwnedVariant>) {
    let config = Arc::make_mut(&mut info.config);
    match interface {
        SmearorInterface::Rotation => {
            let section = config.rotation.get_or_insert_with(RotationConfig::default);
            for (name, value) in properties {
                if let Some(property) = rotation_property(name, value) {
                    section.apply(property);
                }
            }
            // `info.rotation` is the live-angle field the snapshot
            // tracks separately from `config` - the `Rotation`
            // property is the child's current angle.
            if let Some(degrees) = section.rotation.map(|rotation| rotation.degrees()) {
                info.rotation = Some(Rotation::from_degrees(degrees));
            }
        }
        SmearorInterface::Style => {
            let section = config.style.get_or_insert_with(StyleConfig::default);
            for (name, value) in properties {
                if let Some(property) = style_property(name, value) {
                    section.apply(property);
                }
            }
        }
        SmearorInterface::Surface => {
            let section = config.surface.get_or_insert_with(SurfaceConfig::default);
            for (name, value) in properties {
                if let Some(property) = surface_property(name, value) {
                    section.apply(property);
                }
            }
        }
        SmearorInterface::Presentation => {
            let section = config.presentation.get_or_insert_with(PresentationConfig::default);
            for (name, value) in properties {
                if let Some(property) = presentation_property(name, value) {
                    section.apply(property);
                }
            }
        }
    }
}

/// Decodes one `io.smearor.Presentation1` property (`s`/`i`/`b`).
pub(crate) fn presentation_property(name: &str, value: &OwnedVariant) -> Option<PresentationProperty> {
    Some(match name {
        "Mode" => PresentationProperty::Mode(text(value)?.parse().ok()?),
        "Layer" => PresentationProperty::Layer(text(value)?.parse().ok()?),
        "ExclusiveZone" => PresentationProperty::ExclusiveZone(zone(value)?),
        "IsLayer" => PresentationProperty::IsLayer(flag(value)?),
        "Namespace" => PresentationProperty::Namespace(text(value)?),
        _ => return None,
    })
}

/// An `i` variant (`i32` exclusive zone).
fn zone(value: &OwnedVariant) -> Option<i32> {
    value.downcast_ref::<i32>().ok()
}

/// Decodes one `io.smearor.Rotation1` property (`b`/`d`/`t`/`s`).
pub(crate) fn rotation_property(name: &str, value: &OwnedVariant) -> Option<RotationProperty> {
    Some(match name {
        "Rotation" => RotationProperty::Rotation(float(value)?),
        "Fill" => RotationProperty::Fill(flag(value)?),
        "FillStrategy" => RotationProperty::FillStrategy(text(value)?.parse().ok()?),
        "NaturalChildSize" => RotationProperty::NaturalChildSize(flag(value)?),
        "MeasureRotatedBounds" => RotationProperty::MeasureRotatedBounds(flag(value)?),
        "GestureRotation" => RotationProperty::GestureRotation(flag(value)?),
        "Animations" => RotationProperty::Animations(flag(value)?),
        "AnimationSpeedMs" => RotationProperty::AnimationSpeedMs(millis(value)?),
        "AnimationOvershoot" => RotationProperty::AnimationOvershoot(float(value)?),
        "AnimationZoom" => RotationProperty::AnimationZoom(float(value)?),
        "AnimationKind" => RotationProperty::AnimationKind(text(value)?.parse().ok()?),
        "InputRegion" => RotationProperty::InputRegion(flag(value)?),
        _ => return None,
    })
}

/// Decodes one `io.smearor.Style1` property (`s`/`a{ss}`).
pub(crate) fn style_property(name: &str, value: &OwnedVariant) -> Option<StyleProperty> {
    Some(match name {
        "ColorScheme" => StyleProperty::ColorScheme(text(value)?.parse().ok()?),
        "ThemeName" => StyleProperty::ThemeName(text(value)?),
        "NamedColors" => StyleProperty::NamedColors(NamedColors::from(named_colors(value)?)),
        _ => return None,
    })
}

/// Decodes one `io.smearor.Surface1` property (`b`/`d`/`t`/`s`).
pub(crate) fn surface_property(name: &str, value: &OwnedVariant) -> Option<SurfaceProperty> {
    Some(match name {
        "BackgroundColor" => SurfaceProperty::BackgroundColor(text(value)?),
        "BackgroundOpacity" => SurfaceProperty::BackgroundOpacity(float(value)?),
        "ChildBackgroundColor" => SurfaceProperty::ChildBackgroundColor(text(value)?),
        "ChildBackgroundOpacity" => SurfaceProperty::ChildBackgroundOpacity(float(value)?),
        "ClickThrough" => SurfaceProperty::ClickThrough(flag(value)?),
        "Animations" => SurfaceProperty::Animations(flag(value)?),
        "AnimationSpeedMs" => SurfaceProperty::AnimationSpeedMs(millis(value)?),
        "AnimationEasing" => SurfaceProperty::AnimationEasing(text(value)?.parse().ok()?),
        _ => return None,
    })
}

/// A `b` variant.
fn flag(value: &OwnedVariant) -> Option<bool> {
    value.downcast_ref::<bool>().ok()
}

/// A `d` variant.
fn float(value: &OwnedVariant) -> Option<f64> {
    value.downcast_ref::<f64>().ok()
}

/// A `t` variant (`u64` milliseconds).
fn millis(value: &OwnedVariant) -> Option<u64> {
    value.downcast_ref::<u64>().ok()
}

/// An `s` variant as owned text.
fn text(value: &OwnedVariant) -> Option<String> {
    value.downcast_ref::<&str>().ok().map(ToString::to_string)
}

/// An `a{ss}` variant - `NamedColors`' map shape.
fn named_colors(value: &OwnedVariant) -> Option<BTreeMap<String, String>> {
    let dict = value.downcast_ref::<&Dict>().ok()?;
    Some(dict.iter().map(|(name, color)| (name.to_string(), color.to_string())).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::Variant;

    /// Helper boxing a `Value` as the `OwnedVariant` `GetAll` yields.
    fn owned<T>(value: T) -> OwnedVariant
    where
        T: Into<Variant<'static>>,
    {
        value.into().try_into().expect("owned variant")
    }

    /// Typed decoders cover every contract property name.
    #[test]
    fn decoders_cover_the_contract_vocabulary() {
        let flag = owned(true);
        let float = owned(2.5);
        let millis = owned(800_u64);
        let strategy = owned("clamp");
        let kind = owned("rotation");
        let easing = owned("ease-out");
        let scheme = owned("force-dark");
        let color = owned("#ff0000");

        for (name, value) in [
            ("Rotation", &float),
            ("Fill", &flag),
            ("FillStrategy", &strategy),
            ("NaturalChildSize", &flag),
            ("MeasureRotatedBounds", &flag),
            ("GestureRotation", &flag),
            ("Animations", &flag),
            ("AnimationSpeedMs", &millis),
            ("AnimationOvershoot", &float),
            ("AnimationZoom", &float),
            ("AnimationKind", &kind),
            ("InputRegion", &flag),
        ] {
            assert!(rotation_property(name, value).is_some(), "rotation: {name}");
        }
        assert!(rotation_property("Bogus", &flag).is_none());

        for (name, value) in [
            ("BackgroundColor", &color),
            ("BackgroundOpacity", &float),
            ("ChildBackgroundColor", &color),
            ("ChildBackgroundOpacity", &float),
            ("ClickThrough", &flag),
            ("Animations", &flag),
            ("AnimationSpeedMs", &millis),
            ("AnimationEasing", &easing),
        ] {
            assert!(surface_property(name, value).is_some(), "surface: {name}");
        }
        assert!(surface_property("Bogus", &flag).is_none());

        let mode = owned("layer");
        let level = owned("top");
        for (name, value) in [
            ("Mode", &mode),
            ("Layer", &level),
            ("ExclusiveZone", &owned(24_i32)),
            ("IsLayer", &flag),
            ("Namespace", &scheme),
        ] {
            assert!(presentation_property(name, value).is_some(), "presentation: {name}");
        }
        assert!(presentation_property("Bogus", &flag).is_none());

        for (name, value) in [("ColorScheme", &scheme), ("ThemeName", &scheme)] {
            assert!(style_property(name, value).is_some(), "style: {name}");
        }
        assert!(style_property("Bogus", &flag).is_none());
    }

    /// Decoded values land on the property variants the config's
    /// `apply` expects (kebab enum names, degrees as `f64`).
    #[test]
    fn decoders_produce_typed_variants() {
        let easing = surface_property("AnimationEasing", &owned("ease-out")).unwrap();
        assert_eq!(easing, SurfaceProperty::AnimationEasing(smearor_translucency_model::AnimationEasing::EaseOut));

        let strategy = rotation_property("FillStrategy", &owned("clamp")).unwrap();
        assert_eq!(strategy, RotationProperty::FillStrategy(smearor_rotation_model::FillStrategy::Clamp));

        let rotation = rotation_property("Rotation", &owned(90.0)).unwrap();
        assert_eq!(rotation, RotationProperty::Rotation(90.0));

        let speed = rotation_property("AnimationSpeedMs", &owned(800_u64)).unwrap();
        assert_eq!(speed, RotationProperty::AnimationSpeedMs(800));

        // Type mismatches decode as `None`, not panics.
        assert!(rotation_property("Fill", &owned("true")).is_none());
        assert!(rotation_property("Fill", &owned(1.0)).is_none());
    }
}
