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

use process_manager_model::ContractInstance;
use process_manager_model::InstanceId;
use process_manager_model::ProcessInfo;
use process_manager_model::SmearorInterface;
use smearor_commons_geometry::Rotation;
use smearor_presentation_model::PresentationConfig;
use smearor_presentation_model::PresentationProperty;
use smearor_presentation_model::PresentationReport;
use smearor_rotation_model::RotationConfig;
use smearor_rotation_model::RotationProperty;
use smearor_rotation_model::RotationReport;
use smearor_theme_model::StyleConfig;
use smearor_theme_model::StyleProperty;
use smearor_theme_model::StyleReport;
use smearor_translucency_model::SurfaceConfig;
use smearor_translucency_model::SurfaceProperty;
use smearor_translucency_model::SurfaceReport;
use tracing::debug;
use zbus::Connection;
use zbus::OwnedVariant;

use crate::discovery::ServiceMap;
use crate::properties::decode_variant;
use crate::service::InstanceRegistry;

/// Reads a managed child's live `io.smearor.*` contract properties
/// over the session-bus connection.
pub struct ContractStateSource {
    /// The session-bus connection `serve` already owns.
    connection: Connection,
    /// Which bus name/interfaces each managed process serves.
    services: ServiceMap,
    /// Serves the contract sub-interfaces under
    /// `<OBJECT_PATH>/<segment>` for every instance a `GetAll` finds.
    registry: InstanceRegistry,
}

impl ContractStateSource {
    /// Wraps the connection/discovery/registry trio `serve` built.
    pub fn new(connection: Connection, services: ServiceMap, registry: InstanceRegistry) -> Self {
        Self {
            connection,
            services,
            registry,
        }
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
        // canonical contract group; each named instance collects its
        // own interfaces in the same pass.
        info.capabilities = child
            .endpoints
            .iter()
            .filter(|endpoint| endpoint.instance.is_none())
            .map(|endpoint| endpoint.interface)
            .collect();
        for endpoint in &child.endpoints {
            if let Some(segment) = &endpoint.instance {
                let capabilities = &mut ContractInstance::lookup_or_insert(&mut info.instances, segment).capabilities;
                if !capabilities.contains(&endpoint.interface) {
                    capabilities.push(endpoint.interface);
                }
                self.registry.ensure(segment).await;
            }
            match self.get_all(child.bus_name.as_str(), &endpoint.path(), endpoint.interface).await {
                Ok(properties) => match &endpoint.instance {
                    None => apply_properties(info, endpoint.interface, &properties),
                    Some(segment) => apply_instance_properties(info, segment, endpoint.interface, &properties),
                },
                Err(error) => debug!(
                    "GetAll on {}.{} ({}) failed ({}): keeping desired state",
                    child.bus_name,
                    endpoint.interface.dbus_name(),
                    endpoint.path(),
                    error
                ),
            }
        }
    }

    /// `org.freedesktop.DBus.Properties.GetAll` on one contract
    /// interface at `path` - the `a{sv}` payload the child currently
    /// serves (canonical base path or `/io/smearor/<Contract>/<segment>`).
    async fn get_all(&self, bus_name: &str, path: &str, interface: SmearorInterface) -> zbus::Result<HashMap<String, OwnedVariant>> {
        let reply = self
            .connection
            .call_method(Some(bus_name), path, Some("org.freedesktop.DBus.Properties"), "GetAll", &interface.dbus_name())
            .await?;
        reply.body().deserialize()
    }
}

/// Applies a `GetAll` payload to the canonical slots -
/// `info.config.*` sections, the flat `*_report` mirrors and
/// `info.rotation`. Unknown property names and undecodable values
/// are ignored.
fn apply_properties(info: &mut ProcessInfo, interface: SmearorInterface, properties: &HashMap<String, OwnedVariant>) {
    let config = Arc::make_mut(&mut info.config);
    match interface {
        SmearorInterface::Rotation => apply_rotation_properties(&mut config.rotation, &mut info.rotation_report, &mut info.rotation, properties),
        SmearorInterface::Style => apply_style_properties(&mut config.style, &mut info.style_report, properties),
        SmearorInterface::Surface => apply_surface_properties(&mut config.surface, &mut info.surface_report, properties),
        SmearorInterface::Presentation => apply_presentation_properties(&mut config.presentation, &mut info.presentation_report, properties),
    }
}

/// Applies a `GetAll` payload to instance `segment`'s slots -
/// `config.instances[segment].*` for writable properties,
/// `info.instances[segment].*_report` for read-only ones, its
/// `rotation` for the live-angle mirror. An unknown segment grows
/// both entries observation-driven (the bus is authoritative).
fn apply_instance_properties(info: &mut ProcessInfo, segment: &InstanceId, interface: SmearorInterface, properties: &HashMap<String, OwnedVariant>) {
    let live = ContractInstance::lookup_or_insert(&mut info.instances, segment);
    let desired = Arc::make_mut(&mut info.config).instance_or_insert(segment);
    match interface {
        SmearorInterface::Rotation => apply_rotation_properties(&mut desired.rotation, &mut live.rotation_report, &mut live.rotation, properties),
        SmearorInterface::Style => apply_style_properties(&mut desired.style, &mut live.style_report, properties),
        SmearorInterface::Surface => apply_surface_properties(&mut desired.surface, &mut live.surface_report, properties),
        SmearorInterface::Presentation => apply_presentation_properties(&mut desired.presentation, &mut live.presentation_report, properties),
    }
}

/// The `io.smearor.Rotation1` apply shared by the canonical slot
/// (`config.rotation`, `info.rotation_report`, `info.rotation`) and
/// an instance's slots - the decode/write-back rules exist once.
fn apply_rotation_properties(
    config_slot: &mut Option<RotationConfig>,
    report: &mut RotationReport,
    mirror: &mut Option<Rotation>,
    properties: &HashMap<String, OwnedVariant>,
) {
    let section = config_slot.get_or_insert_with(RotationConfig::default);
    for (name, value) in properties {
        if let Some(property) = decode_variant::<RotationProperty>(name, value) {
            // Writable properties are desired state and merge into
            // the config section; the read-only `SupportedProperties`
            // mirror lives on the report.
            if property.is_writable() {
                section.apply(property);
            } else {
                report.apply(property);
            }
        }
    }
    // The live-angle mirror tracks the child's current `Rotation`
    // separately from desired state.
    if let Some(degrees) = section.rotation.map(|rotation| rotation.degrees()) {
        *mirror = Some(Rotation::from_degrees(degrees));
    }
}

/// The `io.smearor.Style1` apply shared by the canonical and
/// instance slots.
fn apply_style_properties(config_slot: &mut Option<StyleConfig>, report: &mut StyleReport, properties: &HashMap<String, OwnedVariant>) {
    for (name, value) in properties {
        if let Some(property) = decode_variant::<StyleProperty>(name, value) {
            // Writable properties are desired state and merge into
            // the config section; the read-only `KnownColorNames`
            // mirror lives on the report.
            if property.is_writable() {
                config_slot.get_or_insert_with(StyleConfig::default).apply(property);
            } else {
                report.apply(property);
            }
        }
    }
}

/// The `io.smearor.Surface1` apply shared by the canonical and
/// instance slots.
fn apply_surface_properties(config_slot: &mut Option<SurfaceConfig>, report: &mut SurfaceReport, properties: &HashMap<String, OwnedVariant>) {
    for (name, value) in properties {
        if let Some(property) = decode_variant::<SurfaceProperty>(name, value) {
            // Writable properties are desired state and merge into
            // the config section; the read-only `ClickThroughRegion`
            // mirror lives on the report.
            if property.is_writable() {
                config_slot.get_or_insert_with(SurfaceConfig::default).apply(property);
            } else {
                report.apply(property);
            }
        }
    }
}

/// The `io.smearor.Presentation1` apply shared by the canonical and
/// instance slots.
fn apply_presentation_properties(config_slot: &mut Option<PresentationConfig>, report: &mut PresentationReport, properties: &HashMap<String, OwnedVariant>) {
    for (name, value) in properties {
        if let Some(property) = decode_variant::<PresentationProperty>(name, value) {
            // Writable properties are desired state and merge into
            // the config section; the read-only `IsLayer`/`Namespace`
            // mirror lives on the report.
            if property.is_writable() {
                config_slot.get_or_insert_with(PresentationConfig::default).apply(property);
            } else {
                report.apply(property);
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

    /// A bare `ProcessInfo` shell the apply tests write into.
    fn info(id: u64) -> ProcessInfo {
        ProcessInfo {
            id: ProcessId::new(id),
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
        }
    }

    /// A `GetAll` `a{sv}` payload merges writable properties into
    /// `config.*` and read-only reports into `info.*_report` - the
    /// `SupportedProperties` mirror lands on the report, not the
    /// desired state.
    #[test]
    fn get_all_reports_merge_into_reports_not_desired() {
        let mut info = info(7);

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

    /// Instance `GetAll` payloads target the instance's slots:
    /// writable properties land in `config.instances[i]`, read-only
    /// ones in `info.instances[i].*_report` - the canonical flat
    /// fields stay untouched.
    #[test]
    fn instance_get_all_targets_instance_slots_not_flat() {
        let mut info = info(7);
        let north = InstanceId::from_id("north").unwrap();

        let properties = HashMap::from([
            ("BackgroundColor".to_string(), owned("#102030")),
            ("ClickThroughRegion".to_string(), owned(vec![(1_i32, 2_i32, 3_i32, 4_i32)])),
        ]);
        apply_instance_properties(&mut info, &north, SmearorInterface::Surface, &properties);

        // Writable -> `config.instances[north].surface`.
        let desired = info.config.instance(&north).expect("instance desired state grows");
        assert!(desired.surface.as_ref().is_some_and(|section| section.background_color.is_some()));
        assert!(info.config.surface.is_none());

        // Read-only -> `info.instances[north].surface_report`.
        let live = info.instance(&north).expect("instance live state grows");
        assert!(live.surface_report.click_through_region.is_some());
        assert!(info.surface_report.click_through_region.is_none());
    }

    /// The rotation contract additionally mirrors the live angle
    /// onto `instance.rotation` - same slot role as `info.rotation`.
    #[test]
    fn instance_rotation_mirrors_the_live_angle() {
        let mut info = info(7);
        let east = InstanceId::from_id("east").unwrap();

        let properties = HashMap::from([("Rotation".to_string(), owned(90.0))]);
        apply_instance_properties(&mut info, &east, SmearorInterface::Rotation, &properties);

        let live = info.instance(&east).expect("instance live state grows");
        assert_eq!(live.rotation, Some(Rotation::from_degrees(90.0)));
        assert_eq!(info.rotation, None);
        assert!(
            info.config
                .instance(&east)
                .unwrap()
                .rotation
                .as_ref()
                .is_some_and(|section| section.rotation.is_some())
        );
        assert!(info.config.rotation.is_none());
    }
}
