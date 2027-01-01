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

use std::collections::HashMap;
use std::sync::Arc;

use process_manager_model::ProcessInfo;
use process_manager_model::SmearorInterface;
use smearor_commons_geometry::Rotation;
use smearor_presentation_model::PresentationConfig;
use smearor_presentation_model::PresentationProperty;
use smearor_rotation_model::RotationConfig;
use smearor_rotation_model::RotationProperty;
use smearor_theme_model::StyleConfig;
use smearor_theme_model::StyleProperty;
use smearor_translucency_model::SurfaceConfig;
use smearor_translucency_model::SurfaceProperty;
use tracing::debug;
use zbus::Connection;
use zbus::OwnedVariant;

use crate::discovery::ServiceMap;
use crate::properties::decode_variant;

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
        // D-Bus ListProcesses overlay. Canonical endpoints only - a
        // process serving exclusively named instances owns no
        // canonical contract group.
        for endpoint in &child.endpoints {
            // Instance endpoints get their `GetAll` in P3e.
            if endpoint.instance.is_some() {
                continue;
            }
            info.capabilities.push(endpoint.interface);
            match self.get_all(child.bus_name.as_str(), endpoint.interface).await {
                Ok(properties) => apply_properties(info, endpoint.interface, &properties),
                Err(error) => {
                    debug!("GetAll on {}.{} failed ({}): keeping desired state", child.bus_name, endpoint.interface.dbus_name(), error)
                }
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
                if let Some(property) = decode_variant::<RotationProperty>(name, value) {
                    // Writable properties are desired state and merge
                    // into `config.rotation`; the read-only
                    // `SupportedProperties` mirror lives on
                    // `info.rotation_report`.
                    if property.is_writable() {
                        section.apply(property);
                    } else {
                        info.rotation_report.apply(property);
                    }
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
            for (name, value) in properties {
                if let Some(property) = decode_variant::<StyleProperty>(name, value) {
                    // Writable properties are desired state and merge
                    // into `config.style`; the read-only
                    // `KnownColorNames` mirror lives on
                    // `info.style_report`.
                    if property.is_writable() {
                        config.style.get_or_insert_with(StyleConfig::default).apply(property);
                    } else {
                        info.style_report.apply(property);
                    }
                }
            }
        }
        SmearorInterface::Surface => {
            for (name, value) in properties {
                if let Some(property) = decode_variant::<SurfaceProperty>(name, value) {
                    // Writable properties are desired state and merge
                    // into `config.surface`; the read-only
                    // `ClickThroughRegion` mirror lives on
                    // `info.surface_report`.
                    if property.is_writable() {
                        config.surface.get_or_insert_with(SurfaceConfig::default).apply(property);
                    } else {
                        info.surface_report.apply(property);
                    }
                }
            }
        }
        SmearorInterface::Presentation => {
            for (name, value) in properties {
                if let Some(property) = decode_variant::<PresentationProperty>(name, value) {
                    // Writable properties are desired state and merge
                    // into `config.presentation`; the read-only
                    // `IsLayer`/`Namespace` mirror lives on
                    // `info.presentation_report`.
                    if property.is_writable() {
                        config.presentation.get_or_insert_with(PresentationConfig::default).apply(property);
                    } else {
                        info.presentation_report.apply(property);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use process_manager_model::Label;
    use process_manager_model::ProcessConfig;
    use process_manager_model::ProcessId;
    use process_manager_model::ProcessState;
    use process_manager_model::SpawnSequence;
    use smearor_commons_timing::Milliseconds;
    use smearor_presentation_model::PresentationReport;
    use smearor_rotation_model::FillStrategy;
    use smearor_rotation_model::RotationReport;
    use smearor_theme_model::StyleReport;
    use smearor_translucency_model::AnimationEasing;
    use smearor_translucency_model::SurfaceReport;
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
        let rects = owned(vec![(3_i32, -7_i32, 40_i32, 12_i32)]);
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
            assert!(decode_variant::<RotationProperty>(name, value).is_some(), "rotation: {name}");
        }
        assert!(decode_variant::<RotationProperty>("Bogus", &flag).is_none());

        for (name, value) in [
            ("BackgroundColor", &color),
            ("BackgroundOpacity", &float),
            ("ChildBackgroundColor", &color),
            ("ChildBackgroundOpacity", &float),
            ("ClickThrough", &flag),
            ("Animations", &flag),
            ("AnimationSpeedMs", &millis),
            ("AnimationEasing", &easing),
            ("ClickThroughRegion", &rects),
        ] {
            assert!(decode_variant::<SurfaceProperty>(name, value).is_some(), "surface: {name}");
        }
        assert!(decode_variant::<SurfaceProperty>("Bogus", &flag).is_none());

        let mode = owned("layer");
        let level = owned("top");
        for (name, value) in [
            ("Mode", &mode),
            ("Layer", &level),
            ("ExclusiveZone", &owned(24_i32)),
            ("IsLayer", &flag),
            ("Namespace", &scheme),
        ] {
            assert!(decode_variant::<PresentationProperty>(name, value).is_some(), "presentation: {name}");
        }
        assert!(decode_variant::<PresentationProperty>("Bogus", &flag).is_none());

        for (name, value) in [("ColorScheme", &scheme), ("ThemeName", &scheme)] {
            assert!(decode_variant::<StyleProperty>(name, value).is_some(), "style: {name}");
        }
        assert!(decode_variant::<StyleProperty>("Bogus", &flag).is_none());
    }

    /// Decoded values land on the property variants the config's
    /// `apply` expects (kebab enum names, degrees as `f64`).
    #[test]
    fn decoders_produce_typed_variants() {
        let easing = decode_variant::<SurfaceProperty>("AnimationEasing", &owned("ease-out")).unwrap();
        assert_eq!(easing, SurfaceProperty::AnimationEasing(AnimationEasing::EaseOut));

        let strategy = decode_variant::<RotationProperty>("FillStrategy", &owned("clamp")).unwrap();
        assert_eq!(strategy, RotationProperty::FillStrategy(FillStrategy::Clamp));

        let rotation = decode_variant::<RotationProperty>("Rotation", &owned(90.0)).unwrap();
        assert_eq!(rotation, RotationProperty::Rotation(90.0));

        let speed = decode_variant::<RotationProperty>("AnimationSpeedMs", &owned(800_u64)).unwrap();
        assert_eq!(speed, RotationProperty::AnimationSpeedMs(Milliseconds::new(800)));

        // Type mismatches decode as `None`, not panics.
        assert!(decode_variant::<RotationProperty>("Fill", &owned("true")).is_none());
        assert!(decode_variant::<RotationProperty>("Fill", &owned(1.0)).is_none());
    }

    /// A `GetAll` `a{sv}` payload merges writable properties into
    /// `config.*` and read-only reports into `info.*_report` - the
    /// `SupportedProperties` mirror lands on the report, not the
    /// desired state.
    #[test]
    fn get_all_reports_merge_into_reports_not_desired() {
        let mut info = ProcessInfo {
            id: ProcessId::new(7),
            pid: 42,
            program_name: "app".to_string(),
            label: Label::new("test"),
            terminate_on_exit: false,
            config: Arc::new(ProcessConfig::builder().command("app").build()),
            rotation: None,
            state: ProcessState::Running,
            spawn_sequence: SpawnSequence::new(0),
            spawned_at: None,
            restart_count: 0,
            capabilities: Vec::new(),
            rotation_report: RotationReport::default(),
            presentation_report: PresentationReport::default(),
            style_report: StyleReport::default(),
            surface_report: SurfaceReport::default(),
            external: false,
            bus_name: None,
            instances: Vec::new(),
        };

        let properties = HashMap::from([
            ("BackgroundColor".to_string(), owned("#102030")),
            ("ClickThroughRegion".to_string(), owned(vec![(1_i32, 2_i32, 3_i32, 4_i32)])),
            ("SupportedProperties".to_string(), owned(vec!["ClickThrough".to_string(), "ClickThroughRegion".to_string()])),
        ]);
        apply_properties(&mut info, SmearorInterface::Surface, &properties);

        // The writable property is desired state.
        assert!(info.config.surface.as_ref().is_some_and(|section| section.background_color.is_some()));
        // The reports mirror read-only state - they stay out of `config`.
        assert_eq!(info.surface_report.supported_properties, ["ClickThrough", "ClickThroughRegion"]);
        assert!(info.surface_report.click_through_region.is_some());
        assert!(info.config.surface.as_ref().is_some_and(|section| section.click_through.is_none()));
    }
}
