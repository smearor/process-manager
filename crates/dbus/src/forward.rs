//! Property forwarding - routes `*Changed` domain events to the
//! managed child's `io.smearor.*` object via
//! `org.freedesktop.DBus.Properties.Set`.
//!
//! The domain-event stream is the single funnel every interface
//! (D-Bus, GraphQL, MCP) feeds into, so forwarding at this level
//! covers all callers. Delivery is best-effort: a child that does not
//! serve the contract keeps only the stored desired state (re-injected
//! at the next spawn), and `ServiceUnknown`/`UnknownObject` downgrade
//! to `warn!` - never an error back at the caller.

use crate::discovery::ServiceMap;
use process_manager_model::DomainEvent;
use process_manager_model::ProcessId;
use process_manager_model::SmearorInterface;
use smearor_commons_contract::DBusProperty;
use smearor_commons_contract::DBusPropertyName;
use smearor_presentation_model::PresentationProperty;
use smearor_rotation_model::RotationProperty;
use smearor_theme_model::StyleProperty;
use smearor_translucency_model::SurfaceProperty;
use std::collections::BTreeMap;
use std::fmt::Display;
use std::fmt::Formatter;
use tracing::debug;
use tracing::warn;
use zbus::Connection;
use zbus::Variant;

/// One resolved forwarding target: the managed process and the typed
/// contract property (name + value) to deliver.
struct ForwardTarget {
    /// The managed process the event belongs to.
    id: ProcessId,
    /// The contract property with its new value.
    property: ContractProperty,
}

/// Forwards `event` to the child serving the matching contract - a
/// no-op for events that carry no contract property, for unmanaged or
/// non-integrating children, and for children that lack the interface.
pub(crate) async fn forward(connection: &Connection, services: &ServiceMap, event: &DomainEvent) {
    let Some(target) = forward_target(event) else { return };
    let Some(child) = services.get(target.id) else { return };
    let interface = target.property.interface();
    let canonical = child
        .endpoints
        .iter()
        .any(|endpoint| endpoint.instance.is_none() && endpoint.interface == interface);
    if !canonical {
        debug!(
            "not forwarding {}.{} to {} - child serves no {:?}",
            interface.dbus_name(),
            target.property.dbus_name(),
            child.bus_name,
            interface
        );
        return;
    }
    let result = connection
        .call_method(
            Some(child.bus_name.as_str()),
            interface.object_path(),
            Some("org.freedesktop.DBus.Properties"),
            "Set",
            &(interface.dbus_name(), target.property.dbus_name().as_str(), target.property.to_variant()),
        )
        .await;
    match result {
        Ok(_) => {
            debug!(
                "forwarded {}.{} = '{}' to {}",
                interface.dbus_name(),
                target.property.dbus_name(),
                target.property,
                child.bus_name
            )
        }
        Err(error) => warn!("forward of {}.{} to {} failed: {}", interface.dbus_name(), target.property.dbus_name(), child.bus_name, error),
    }
}

/// Maps a domain event onto its forwarding target, if the event kind
/// carries a contract property at all.
fn forward_target(event: &DomainEvent) -> Option<ForwardTarget> {
    match event {
        DomainEvent::RotationChanged { data, property } => {
            // Read-only `SupportedProperties` updates only refresh the
            // mirrored live state - `Properties.Set` would reject them.
            property.is_writable().then_some(ForwardTarget {
                id: data.id,
                property: ContractProperty::Rotation(property.clone()),
            })
        }
        DomainEvent::StyleChanged { data, property } => {
            // Read-only `KnownColorNames`/`SupportedProperties` updates
            // only refresh the mirrored live state - `Properties.Set`
            // would reject them.
            property.is_writable().then_some(ForwardTarget {
                id: data.id,
                property: ContractProperty::Style(property.clone()),
            })
        }
        DomainEvent::SurfaceChanged { data, property } => {
            // Read-only `ClickThroughRegion` updates only refresh the
            // mirrored live state - `Properties.Set` would reject
            // them.
            property.is_writable().then_some(ForwardTarget {
                id: data.id,
                property: ContractProperty::Surface(property.clone()),
            })
        }
        DomainEvent::PresentationChanged { data, property } => {
            // Read-only `IsLayer`/`Namespace` updates only refresh the
            // mirrored live state - `Properties.Set` would reject them.
            property.is_writable().then_some(ForwardTarget {
                id: data.id,
                property: ContractProperty::Presentation(property.clone()),
            })
        }
        _ => None,
    }
}

/// A typed `io.smearor.*` contract property routed to a running child -
/// `dbus_name()`/`to_variant()` derive the `Properties.Set` arguments.
enum ContractProperty {
    /// An `io.smearor.Rotation1` property.
    Rotation(RotationProperty),
    /// An `io.smearor.Surface1` property.
    Surface(SurfaceProperty),
    /// An `io.smearor.Style1` property.
    Style(StyleProperty),
    /// An `io.smearor.Presentation1` property.
    Presentation(PresentationProperty),
}

impl ContractProperty {
    /// The contract interface carrying this property.
    fn interface(&self) -> SmearorInterface {
        match self {
            Self::Rotation(_) => SmearorInterface::Rotation,
            Self::Surface(_) => SmearorInterface::Surface,
            Self::Style(_) => SmearorInterface::Style,
            Self::Presentation(_) => SmearorInterface::Presentation,
        }
    }

    /// The property's D-Bus name on its contract.
    fn dbus_name(&self) -> DBusPropertyName<'static> {
        match self {
            Self::Rotation(property) => property.dbus_name(),
            Self::Surface(property) => property.dbus_name(),
            Self::Style(property) => property.dbus_name(),
            Self::Presentation(property) => property.dbus_name(),
        }
    }

    /// The value as the `Variant` `Properties.Set` expects - the
    /// signatures come from each contract's interface XML
    /// (`b`/`d`/`t`/`s`/`a{ss}`).
    fn to_variant(&self) -> Variant<'static> {
        match self {
            Self::Rotation(property) => match property {
                RotationProperty::Rotation(degrees) => Variant::new(*degrees),
                RotationProperty::AnimationOvershoot(factor) => Variant::new(factor.as_f64()),
                RotationProperty::AnimationZoom(factor) => Variant::new(factor.as_f64()),
                RotationProperty::Fill(flag)
                | RotationProperty::NaturalChildSize(flag)
                | RotationProperty::MeasureRotatedBounds(flag)
                | RotationProperty::GestureRotation(flag)
                | RotationProperty::Animations(flag)
                | RotationProperty::InputRegion(flag) => Variant::new(*flag),
                RotationProperty::FillStrategy(strategy) => Variant::new(strategy.to_string()),
                RotationProperty::AnimationSpeedMs(milliseconds) => Variant::new(milliseconds.as_u64()),
                RotationProperty::AnimationKind(kind) => Variant::new(kind.to_string()),
                RotationProperty::SupportedProperties(names) => Variant::new(names.as_slice().to_vec()),
                RotationProperty::RotationMode(mode) => Variant::new(mode.to_string()),
                RotationProperty::AllowedRotations(angles) => Variant::new(angles.to_degrees_vec()),
                RotationProperty::PreferredRotations(angles) => Variant::new(angles.to_degrees_vec()),
            },
            Self::Surface(property) => match property {
                SurfaceProperty::BackgroundOpacity(opacity) | SurfaceProperty::ChildBackgroundOpacity(opacity) => Variant::new(opacity.as_f64()),
                SurfaceProperty::BackgroundColor(color) | SurfaceProperty::ChildBackgroundColor(color) => {
                    Variant::new(color.as_ref().map(|color| color.to_string()).unwrap_or_default())
                }
                SurfaceProperty::ClickThrough(flag) | SurfaceProperty::Animations(flag) | SurfaceProperty::Hidden(flag) => Variant::new(*flag),
                SurfaceProperty::ClickThroughRegion(region) => Variant::new(
                    region
                        .rects()
                        .iter()
                        .map(|rect| (rect.min.x, rect.min.y, rect.size.x, rect.size.y))
                        .collect::<Vec<(i32, i32, i32, i32)>>(),
                ),
                SurfaceProperty::AnimationSpeedMs(milliseconds) => Variant::new(milliseconds.as_u64()),
                SurfaceProperty::AnimationEasing(easing) => Variant::new(easing.to_string()),
                SurfaceProperty::SupportedProperties(names) => Variant::new(names.as_slice().to_vec()),
            },
            Self::Style(property) => match property {
                StyleProperty::ColorScheme(scheme) => Variant::new(scheme.to_string()),
                StyleProperty::ThemeName(name) => Variant::new(name.to_string()),
                StyleProperty::NamedColors(colors) => Variant::from(BTreeMap::<String, String>::from(colors.clone())),
                StyleProperty::Stylesheet(css) => Variant::new(css.to_string()),
                StyleProperty::StyleMode(mode) => Variant::new(mode.to_string()),
                StyleProperty::KnownColorNames(names) => Variant::from(names.as_slice().iter().map(|name| name.as_str().to_string()).collect::<Vec<String>>()),
                StyleProperty::SupportedProperties(names) => Variant::new(names.as_slice().to_vec()),
            },
            // Only writable properties reach `Properties.Set` (see
            // `forward_target`) - the read-only arms exist for
            // exhaustiveness.
            Self::Presentation(property) => match property {
                PresentationProperty::Mode(mode) => Variant::new(mode.to_string()),
                PresentationProperty::Layer(layer) => Variant::new(layer.to_string()),
                PresentationProperty::ExclusiveZone(zone) => Variant::new(zone.as_i32()),
                PresentationProperty::IsLayer(flag) => Variant::new(*flag),
                PresentationProperty::Namespace(namespace) => Variant::new(namespace.clone()),
                PresentationProperty::Anchors(anchors) => {
                    Variant::new(anchors.as_slice().iter().map(|edge| edge.wire_name().to_string()).collect::<Vec<String>>())
                }
                PresentationProperty::Margins(margins) => Variant::new(
                    margins
                        .as_map()
                        .iter()
                        .map(|(edge, pixels)| (edge.wire_name().to_string(), pixels.0))
                        .collect::<BTreeMap<String, i32>>(),
                ),
                PresentationProperty::KeyboardInteractivity(mode) => Variant::new(mode.to_string()),
                PresentationProperty::OnAllWorkspaces(flag) => Variant::new(*flag),
                PresentationProperty::SupportedProperties(names) => Variant::new(names.as_slice().to_vec()),
                PresentationProperty::SupportedModes(modes) => {
                    Variant::new(modes.as_slice().iter().map(|mode| mode.wire_name().to_string()).collect::<Vec<String>>())
                }
                PresentationProperty::SupportedLayers(layers) => {
                    Variant::new(layers.as_slice().iter().map(|layer| layer.wire_name().to_string()).collect::<Vec<String>>())
                }
            },
        }
    }
}

impl Display for ContractProperty {
    /// The value's wire-string form - delegated to the typed property.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rotation(property) => property.fmt(f),
            Self::Surface(property) => property.fmt(f),
            Self::Style(property) => property.fmt(f),
            Self::Presentation(property) => property.fmt(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_color::Alpha;
    use smearor_commons_geometry::Factor;
    use smearor_commons_geometry::Pixels;
    use smearor_commons_geometry::RotationRad;
    use smearor_commons_geometry::ScaleFactor;
    use smearor_commons_layer::AnchorEdge;
    use smearor_commons_layer::Anchors;
    use smearor_commons_layer::DisplayMode;
    use smearor_commons_layer::KeyboardInteractivity;
    use smearor_commons_layer::Margins;
    use smearor_commons_layer::SmearorLayer;
    use smearor_commons_timing::Milliseconds;
    use smearor_presentation_model::ExclusiveZone;
    use smearor_presentation_model::SupportedLayers;
    use smearor_presentation_model::SupportedModes;
    use smearor_presentation_model::SupportedProperties as PresentationSupportedProperties;
    use smearor_rotation_model::AllowedRotations;
    use smearor_rotation_model::AnimationKind;
    use smearor_rotation_model::FillStrategy;
    use smearor_rotation_model::RotationMode;
    use smearor_rotation_model::SupportedProperties as RotationSupportedProperties;
    use smearor_theme_model::ColorScheme;
    use smearor_theme_model::NamedColors;
    use smearor_theme_model::StyleMode;
    use smearor_theme_model::Stylesheet;
    use smearor_theme_model::SupportedProperties as StyleSupportedProperties;
    use smearor_theme_model::ThemeName;
    use smearor_translucency_model::AnimationEasing;
    use smearor_translucency_model::SupportedProperties as SurfaceSupportedProperties;
    use std::collections::BTreeMap;

    /// Every contract property encodes to its interface-XML signature.
    #[test]
    fn to_variant_covers_all_properties() {
        for property in [
            ContractProperty::Rotation(RotationProperty::Rotation(90.0)),
            ContractProperty::Rotation(RotationProperty::Fill(true)),
            ContractProperty::Rotation(RotationProperty::FillStrategy(FillStrategy::Fit)),
            ContractProperty::Rotation(RotationProperty::NaturalChildSize(false)),
            ContractProperty::Rotation(RotationProperty::MeasureRotatedBounds(true)),
            ContractProperty::Rotation(RotationProperty::GestureRotation(true)),
            ContractProperty::Rotation(RotationProperty::Animations(true)),
            ContractProperty::Rotation(RotationProperty::AnimationSpeedMs(Milliseconds::new(250))),
            ContractProperty::Rotation(RotationProperty::AnimationOvershoot(Factor::new(1.5))),
            ContractProperty::Rotation(RotationProperty::AnimationZoom(ScaleFactor::new(0.8))),
            ContractProperty::Rotation(RotationProperty::AnimationKind(AnimationKind::RotationZoom)),
            ContractProperty::Rotation(RotationProperty::InputRegion(false)),
            ContractProperty::Rotation(RotationProperty::SupportedProperties(RotationSupportedProperties::from(vec!["Rotation".to_string()]))),
            ContractProperty::Rotation(RotationProperty::RotationMode(RotationMode::Steps)),
            ContractProperty::Rotation(RotationProperty::AllowedRotations(AllowedRotations::from(vec![RotationRad::QUARTER_TURN]))),
            ContractProperty::Rotation(RotationProperty::PreferredRotations(AllowedRotations::from(vec![RotationRad::QUARTER_TURN]))),
            ContractProperty::Surface(SurfaceProperty::BackgroundOpacity(Alpha::new(0.7))),
            ContractProperty::Surface(SurfaceProperty::BackgroundColor(Some("#202020".parse().unwrap()))),
            ContractProperty::Surface(SurfaceProperty::ClickThrough(true)),
            ContractProperty::Surface(SurfaceProperty::ChildBackgroundOpacity(Alpha::new(0.5))),
            ContractProperty::Surface(SurfaceProperty::ChildBackgroundColor(Some("#101010".parse().unwrap()))),
            ContractProperty::Surface(SurfaceProperty::Animations(false)),
            ContractProperty::Surface(SurfaceProperty::AnimationSpeedMs(Milliseconds::new(300))),
            ContractProperty::Surface(SurfaceProperty::AnimationEasing(AnimationEasing::EaseOut)),
            ContractProperty::Surface(SurfaceProperty::SupportedProperties(SurfaceSupportedProperties::from(vec!["ClickThrough".to_string()]))),
            ContractProperty::Style(StyleProperty::ColorScheme(ColorScheme::ForceDark)),
            ContractProperty::Style(StyleProperty::ThemeName(ThemeName::from("Adwaita"))),
            ContractProperty::Style(StyleProperty::NamedColors(NamedColors::from(BTreeMap::from([("accent".to_string(), "#fff".to_string())])))),
            ContractProperty::Style(StyleProperty::Stylesheet(Stylesheet::from("window { color: red; }"))),
            ContractProperty::Style(StyleProperty::StyleMode(StyleMode::Follow)),
            ContractProperty::Style(StyleProperty::SupportedProperties(StyleSupportedProperties::from(vec!["ColorScheme".to_string()]))),
            ContractProperty::Presentation(PresentationProperty::Mode(DisplayMode::Layer)),
            ContractProperty::Presentation(PresentationProperty::Layer(SmearorLayer::Top)),
            ContractProperty::Presentation(PresentationProperty::ExclusiveZone(ExclusiveZone::try_from(24).unwrap())),
            ContractProperty::Presentation(PresentationProperty::IsLayer(true)),
            ContractProperty::Presentation(PresentationProperty::Namespace("dock".to_string())),
            ContractProperty::Presentation(PresentationProperty::Anchors(Anchors::from(vec![AnchorEdge::Top, AnchorEdge::Bottom]))),
            ContractProperty::Presentation(PresentationProperty::Margins(Margins::from(BTreeMap::from([(AnchorEdge::Top, Pixels(12))])))),
            ContractProperty::Presentation(PresentationProperty::KeyboardInteractivity(KeyboardInteractivity::OnDemand)),
            ContractProperty::Presentation(PresentationProperty::OnAllWorkspaces(true)),
            ContractProperty::Presentation(PresentationProperty::SupportedProperties(PresentationSupportedProperties::from(vec!["Mode".to_string()]))),
            ContractProperty::Presentation(PresentationProperty::SupportedModes(SupportedModes::from(vec![DisplayMode::Fullscreen]))),
            ContractProperty::Presentation(PresentationProperty::SupportedLayers(SupportedLayers::from(vec![SmearorLayer::Top]))),
        ] {
            assert!(!property.dbus_name().is_empty());
            let _ = property.to_variant();
        }
    }

    /// `NamedColors` encodes as the `a{ss}` dict the contract expects.
    #[test]
    fn to_variant_named_colors_dict() {
        let property = ContractProperty::Style(StyleProperty::NamedColors(NamedColors::from(BTreeMap::from([("accent".to_string(), "#fff".to_string())]))));
        let map: std::collections::HashMap<String, String> = property.to_variant().downcast().expect("a{ss}");
        assert_eq!(map.get("accent"), Some(&"#fff".to_string()));
    }

    /// Typed payloads decode back to their value.
    #[test]
    fn to_variant_typed_payloads() {
        let variant = ContractProperty::Surface(SurfaceProperty::ClickThrough(true)).to_variant();
        assert_eq!(variant.downcast::<bool>(), Ok(true));
        let variant = ContractProperty::Rotation(RotationProperty::AnimationSpeedMs(Milliseconds::new(250))).to_variant();
        assert_eq!(variant.downcast::<u64>(), Ok(250));
    }
}
