use crate::config::Label;
use crate::config::ProcessConfig;
use crate::process::BusName;
use crate::process::ContractInstance;
use crate::process::InstanceId;
use crate::process::ProcessId;
use crate::process::ProcessState;
use crate::process::SmearorInterface;
use crate::process::SpawnSequence;
use crate::process::SpawnedAt;
use serde::Deserialize;
use serde::Serialize;
#[cfg(feature = "async-graphql")]
use smearor_commons_geometry::Rectangle;
use smearor_commons_geometry::Rotation;
#[cfg(feature = "async-graphql")]
use smearor_commons_layer::DisplayMode;
#[cfg(feature = "async-graphql")]
use smearor_commons_layer::KeyboardInteractivity;
#[cfg(feature = "async-graphql")]
use smearor_commons_layer::Margins;
#[cfg(feature = "async-graphql")]
use smearor_commons_layer::SmearorLayer;
use smearor_presentation_model::PresentationReport;
#[cfg(feature = "async-graphql")]
use smearor_rotation_model::AnimationKind;
#[cfg(feature = "async-graphql")]
use smearor_rotation_model::FillStrategy;
#[cfg(feature = "async-graphql")]
use smearor_rotation_model::RotationMode;
use smearor_rotation_model::RotationReport;
#[cfg(feature = "async-graphql")]
use smearor_theme_model::ColorScheme;
#[cfg(feature = "async-graphql")]
use smearor_theme_model::NamedColors;
use smearor_theme_model::StyleReport;
#[cfg(feature = "async-graphql")]
use smearor_theme_model::ThemeName;
#[cfg(feature = "async-graphql")]
use smearor_translucency_model::AnimationEasing;
use smearor_translucency_model::SurfaceReport;
use std::sync::Arc;

/// A lightweight snapshot of a managed process.
///
/// Contains metadata only - no `Child` handle. Returned by inspection methods
/// like `get_by_label()`. Cannot be used for `is_running()`, `wait()`, or
/// signal operations; use `stop()` / `stop_label()` for process control.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::SimpleObject), graphql(complex, name = "Process"))]
#[must_use]
pub struct ProcessInfo {
    /// Unique identifier assigned by the `ProcessManager`.
    pub id: ProcessId,

    /// The PID of the child process.
    pub pid: u32,

    /// The program name (for error reporting).
    pub program_name: String,

    /// The label under which this process was started (for grouped operations).
    pub label: Label,

    /// Whether to terminate this process when the `ProcessManager` is dropped.
    pub terminate_on_exit: bool,

    /// The configuration this process was started with.
    #[cfg_attr(feature = "async-graphql", graphql(skip))]
    pub config: Arc<ProcessConfig>,

    /// The process's current view orientation - mirrors
    /// `config.rotation`, updated by `SetRotation`; `#[serde(default)]`
    /// keeps older daemons' responses decodable.
    #[serde(default)]
    pub rotation: Option<Rotation>,

    /// Live mirror of `io.smearor.Rotation1`'s read-only
    /// `SupportedProperties` - filled from `GetAll`,
    /// `PropertiesChanged` and `ReportRotation`; `#[serde(default)]`
    /// keeps older daemons' responses decodable.
    #[serde(default)]
    #[cfg_attr(feature = "async-graphql", graphql(skip))]
    pub rotation_report: RotationReport,

    /// Live mirror of `io.smearor.Presentation1`'s read-only properties
    /// (`IsLayer`/`Namespace`) - filled from `GetAll`,
    /// `PropertiesChanged` and `ReportPresentation`; `#[serde(default)]`
    /// keeps older daemons' responses decodable.
    #[serde(default)]
    #[cfg_attr(feature = "async-graphql", graphql(skip))]
    pub presentation_report: PresentationReport,

    /// Live mirror of `io.smearor.Style1`'s read-only
    /// `KnownColorNames` - filled from `GetAll`, `PropertiesChanged`
    /// and `ReportStyle`; `#[serde(default)]` keeps older daemons'
    /// responses decodable.
    #[serde(default)]
    #[cfg_attr(feature = "async-graphql", graphql(skip))]
    pub style_report: StyleReport,

    /// Live mirror of `io.smearor.Surface1`'s read-only
    /// `ClickThroughRegion` - filled from `GetAll`,
    /// `PropertiesChanged` and `ReportSurface`; `#[serde(default)]`
    /// keeps older daemons' responses decodable.
    #[serde(default)]
    #[cfg_attr(feature = "async-graphql", graphql(skip))]
    pub surface_report: SurfaceReport,

    /// The current lifecycle state of this process.
    ///
    /// This is a snapshot taken at the time of the `ProcessInfo` creation.
    /// It may be stale if the process has since changed state.
    pub state: ProcessState,

    /// The spawn sequence number of this process.
    ///
    /// Used by `RestForOne` strategy to determine start order.
    pub spawn_sequence: SpawnSequence,

    /// Wall-clock time the current incarnation was spawned (epoch
    /// milliseconds); refreshed on every restart. `None` while the
    /// process waits on dependencies - nothing has spawned yet.
    /// Clients derive uptime as `now - spawned_at`.
    pub spawned_at: Option<SpawnedAt>,

    /// Consecutive restarts performed for this process - `0` for
    /// processes without `restart_on_exit` and until the first crash.
    /// `default` keeps older daemons' responses (no `restartCount`)
    /// decodable.
    #[serde(default)]
    pub restart_count: u32,

    /// The `io.smearor.*` contracts the process currently serves on its
    /// own bus name - populated by the D-Bus discovery, empty for
    /// non-integrating processes and in snapshots taken below the
    /// interface layer (the engine builds `ProcessInfo` without bus
    /// knowledge). `default` keeps older daemons' responses decodable.
    #[serde(default)]
    pub capabilities: Vec<SmearorInterface>,

    /// `true` for a process adopted via D-Bus service discovery instead
    /// of spawned by the manager - its `config` is synthesized from
    /// `/proc/<pid>` (`cmdline`, `cwd`, `environ`), it cannot be
    /// (re)started and it leaves the list when its bus name is
    /// released. `default` keeps older daemons' responses decodable.
    #[serde(default)]
    pub external: bool,

    /// The well-known bus name the process was discovered under -
    /// `None` for managed processes.
    #[serde(default)]
    pub bus_name: Option<BusName>,

    /// Live contract state of the process's named instances -
    /// populated by the D-Bus discovery, holds named instances only
    /// (`id != None`); an empty vec is today's single-instance
    /// semantics where the flat fields above are the whole contract
    /// state. `default` keeps older daemons' responses decodable.
    #[serde(default)]
    #[cfg_attr(feature = "async-graphql", graphql(skip))]
    pub instances: Vec<ContractInstance>,
}

impl ProcessInfo {
    /// The live entry of instance `id`, when present.
    pub fn instance(&self, id: &InstanceId) -> Option<&ContractInstance> {
        self.instances.iter().find(|entry| &entry.id == id)
    }

    /// Mutable variant of [`Self::instance`].
    pub fn instance_mut(&mut self, id: &InstanceId) -> Option<&mut ContractInstance> {
        self.instances.iter_mut().find(|entry| &entry.id == id)
    }

    /// The mutable live entry of `id`, creating an empty one for
    /// unknown ids - report ingest on an unseen instance records the
    /// first observation rather than dropping it.
    pub fn instance_or_insert(&mut self, id: &InstanceId) -> &mut ContractInstance {
        let index = match self.instances.iter().position(|entry| &entry.id == id) {
            Some(index) => index,
            None => {
                self.instances.push(ContractInstance::new(id.clone()));
                self.instances.len() - 1
            }
        };
        &mut self.instances[index]
    }
}

/// `config` is skipped by the `SimpleObject` derive (`Arc` and the
/// `PathBuf`/`HashMap`-carrying `ProcessConfig` are not GraphQL types)
/// and served by this resolver as serialized JSON instead.
///
/// The remaining resolvers expose the desired state of the
/// `io.smearor.*` contracts as typed fields - `process(id) {
/// colorScheme }` style access. Rotation1/Surface1 share the property
/// names `Animations`/`AnimationSpeedMs`/`AnimationEasing`; the
/// Surface1 getters carry a `surface` prefix to keep the field set
/// collision-free.
#[cfg(feature = "async-graphql")]
#[async_graphql::ComplexObject]
impl ProcessInfo {
    /// The configuration the process was spawned with, as JSON.
    async fn config(&self) -> async_graphql::Json<ProcessConfig> {
        async_graphql::Json(self.config.as_ref().clone())
    }

    /// `Fill` (Rotation1) - grow the child to fill the rotated allocation.
    async fn fill(&self) -> Option<bool> {
        self.config.rotation.as_ref()?.fill
    }

    /// `FillStrategy` (Rotation1) - how the child scales into the allocation.
    async fn fill_strategy(&self) -> Option<FillStrategy> {
        self.config.rotation.as_ref()?.fill_strategy
    }

    /// `NaturalChildSize` (Rotation1) - measure the child at its natural size.
    async fn natural_child_size(&self) -> Option<bool> {
        self.config.rotation.as_ref()?.natural_child_size
    }

    /// `MeasureRotatedBounds` (Rotation1) - report rotated bounds to the layout.
    async fn measure_rotated_bounds(&self) -> Option<bool> {
        self.config.rotation.as_ref()?.measure_rotated_bounds
    }

    /// `GestureRotation` (Rotation1) - touch rotation gestures enabled.
    async fn gesture_rotation(&self) -> Option<bool> {
        self.config.rotation.as_ref()?.gesture_rotation
    }

    /// `Animations` (Rotation1) - animate rotation transitions.
    async fn animations(&self) -> Option<bool> {
        self.config.rotation.as_ref()?.animations
    }

    /// `AnimationSpeedMs` (Rotation1) - transition duration in milliseconds.
    async fn animation_speed_ms(&self) -> Option<u64> {
        self.config.rotation.as_ref()?.animation_speed_ms.map(|ms| ms.as_u64())
    }

    /// `AnimationOvershoot` (Rotation1) - overshoot factor of the rotation spring.
    async fn animation_overshoot(&self) -> Option<f64> {
        self.config.rotation.as_ref()?.animation_overshoot.map(|factor| factor.as_f64())
    }

    /// `AnimationZoom` (Rotation1) - zoom-out scale during animated rotations.
    async fn animation_zoom(&self) -> Option<f64> {
        self.config.rotation.as_ref()?.animation_zoom.map(|factor| factor.as_f64())
    }

    /// `AnimationKind` (Rotation1) - which transition animation runs.
    async fn animation_kind(&self) -> Option<AnimationKind> {
        self.config.rotation.as_ref()?.animation_kind
    }

    /// `InputRegion` (Rotation1) - rotate the input region along with the view.
    async fn input_region(&self) -> Option<bool> {
        self.config.rotation.as_ref()?.input_region
    }

    /// `SupportedProperties` (Rotation1) - the contract properties the
    /// child's rotation backend declares; `None` while unreported.
    async fn rotation_supported_properties(&self) -> Option<Vec<String>> {
        let names = &self.rotation_report.supported_properties;
        (!names.is_empty()).then(|| names.clone())
    }

    /// `RotationMode` (Rotation1) - the rotation vocabulary the
    /// child's backend honors (`none`/`steps`/`free`); `None` while
    /// unreported.
    async fn rotation_mode(&self) -> Option<RotationMode> {
        self.rotation_report.rotation_mode
    }

    /// `AllowedRotations` (Rotation1) - the positions a `steps`-mode
    /// backend honors, in degrees; `None` while unreported.
    async fn allowed_rotations(&self) -> Option<Vec<f64>> {
        let angles = &self.rotation_report.allowed_rotations;
        (!angles.as_slice().is_empty()).then(|| angles.to_degrees_vec())
    }

    /// `PreferredRotations` (Rotation1) - the soft snap targets a
    /// `free`-mode backend suggests, in degrees; `None` while
    /// unreported.
    async fn preferred_rotations(&self) -> Option<Vec<f64>> {
        let angles = &self.rotation_report.preferred_rotations;
        (!angles.as_slice().is_empty()).then(|| angles.to_degrees_vec())
    }

    /// `ColorScheme` (Style1) - the requested color scheme.
    async fn color_scheme(&self) -> Option<ColorScheme> {
        self.config.style.as_ref()?.color_scheme
    }

    /// `ThemeName` (Style1) - the requested `gtk-theme-name`.
    async fn theme_name(&self) -> Option<ThemeName> {
        self.config.style.as_ref()?.theme_name.clone()
    }

    /// `NamedColors` (Style1) - `name -> CSS color` overrides.
    async fn named_colors(&self) -> Option<async_graphql::Json<NamedColors>> {
        self.config.style.as_ref()?.named_colors.clone().map(async_graphql::Json)
    }

    /// `KnownColorNames` (Style1) - the named-color slots the child
    /// declares; `None` while no vocabulary was reported.
    async fn style_known_color_names(&self) -> Option<Vec<String>> {
        let names = &self.style_report.known_color_names;
        (!names.is_empty()).then(|| names.iter().map(|name| name.as_str().to_string()).collect())
    }

    /// `SupportedProperties` (Style1) - the contract properties the
    /// child's style backend declares; `None` while unreported.
    async fn style_supported_properties(&self) -> Option<Vec<String>> {
        let names = &self.style_report.supported_properties;
        (!names.is_empty()).then(|| names.clone())
    }

    /// `BackgroundOpacity` (Surface1) - opacity of the surface backdrop.
    async fn background_opacity(&self) -> Option<f64> {
        self.config.surface.as_ref()?.background_opacity.map(|alpha| alpha.as_f64())
    }

    /// `BackgroundColor` (Surface1) - CSS color of the surface backdrop.
    async fn background_color(&self) -> Option<String> {
        self.config.surface.as_ref()?.background_color.map(|color| color.to_string())
    }

    /// `ClickThrough` (Surface1) - pass input through the surface.
    async fn click_through(&self) -> Option<bool> {
        self.config.surface.as_ref()?.click_through
    }

    /// `ChildBackgroundOpacity` (Surface1) - opacity of the child backdrop.
    async fn child_background_opacity(&self) -> Option<f64> {
        self.config.surface.as_ref()?.child_background_opacity.map(|alpha| alpha.as_f64())
    }

    /// `ChildBackgroundColor` (Surface1) - CSS color of the child backdrop.
    async fn child_background_color(&self) -> Option<String> {
        self.config.surface.as_ref()?.child_background_color.map(|color| color.to_string())
    }

    /// `Animations` (Surface1) - animate opacity transitions (prefixed
    /// to stay collision-free with Rotation1's `animations`).
    async fn surface_animations(&self) -> Option<bool> {
        self.config.surface.as_ref()?.animations
    }

    /// `AnimationSpeedMs` (Surface1) - transition duration in
    /// milliseconds (prefixed like `surfaceAnimations`).
    async fn surface_animation_speed_ms(&self) -> Option<u64> {
        self.config.surface.as_ref()?.animation_speed_ms.map(|ms| ms.as_u64())
    }

    /// `AnimationEasing` (Surface1) - the transition timing curve.
    async fn surface_animation_easing(&self) -> Option<AnimationEasing> {
        self.config.surface.as_ref()?.animation_easing
    }

    /// `ClickThroughRegion` (Surface1, read) - the surface-coordinate
    /// rectangles still taking input while `ClickThrough` is on, as
    /// last reported by the child.
    async fn surface_click_through_region(&self) -> Option<Vec<Rectangle<i32>>> {
        self.surface_report.click_through_region.as_ref().map(|region| region.rects().to_vec())
    }

    /// `SupportedProperties` (Surface1) - the contract properties the
    /// child's surface backend declares; `None` while unreported.
    async fn surface_supported_properties(&self) -> Option<Vec<String>> {
        let names = &self.surface_report.supported_properties;
        (!names.is_empty()).then(|| names.clone())
    }

    /// `Mode` (Presentation1) - the desired surface mode (prefixed:
    /// `mode`/`layer` are too generic for the flat field set).
    async fn presentation_mode(&self) -> Option<DisplayMode> {
        self.config.presentation.as_ref()?.mode
    }

    /// `Layer` (Presentation1) - the desired layer-shell level.
    async fn presentation_layer(&self) -> Option<SmearorLayer> {
        self.config.presentation.as_ref()?.layer
    }

    /// `ExclusiveZone` (Presentation1) - pixels reserved along the
    /// surface edges; `-2` asks for the automatic zone.
    async fn presentation_exclusive_zone(&self) -> Option<i32> {
        self.config.presentation.as_ref()?.exclusive_zone.map(|zone| zone.as_i32())
    }

    /// `IsLayer` (Presentation1) - the live surface is a layer surface.
    async fn presentation_is_layer(&self) -> Option<bool> {
        self.presentation_report.is_layer
    }

    /// `Namespace` (Presentation1) - the layer-shell namespace.
    async fn presentation_namespace(&self) -> Option<String> {
        self.presentation_report.namespace.clone()
    }

    /// `Anchors` (Presentation1) - the edges the desired layer surface
    /// docks to, as the contract's wire names.
    async fn presentation_anchors(&self) -> Option<Vec<String>> {
        self.config
            .presentation
            .as_ref()?
            .anchors
            .as_ref()
            .map(|anchors| anchors.as_slice().iter().map(|edge| edge.wire_name().to_string()).collect())
    }

    /// `Margins` (Presentation1) - the desired per-edge pixel offsets,
    /// as the contract's `a{si}` map.
    async fn presentation_margins(&self) -> Option<async_graphql::Json<Margins>> {
        self.config.presentation.as_ref()?.margins.clone().map(async_graphql::Json)
    }

    /// `KeyboardInteractivity` (Presentation1) - the desired
    /// layer-shell keyboard mode.
    async fn presentation_keyboard_interactivity(&self) -> Option<KeyboardInteractivity> {
        self.config.presentation.as_ref()?.keyboard_interactivity
    }

    /// `OnAllWorkspaces` (Presentation1) - the desired all-workspaces
    /// pick (inherent on layer surfaces; no toplevel apply path yet).
    async fn presentation_on_all_workspaces(&self) -> Option<bool> {
        self.config.presentation.as_ref()?.on_all_workspaces
    }

    /// `SupportedProperties` (Presentation1) - the contract properties
    /// the child's presentation backend declares; `None` while
    /// unreported.
    async fn presentation_supported_properties(&self) -> Option<Vec<String>> {
        let names = &self.presentation_report.supported_properties;
        (!names.is_empty()).then(|| names.clone())
    }

    /// `SupportedModes` (Presentation1) - the `Mode` values the
    /// child's backend accepts; `None` while unreported.
    async fn presentation_supported_modes(&self) -> Option<Vec<DisplayMode>> {
        let modes = &self.presentation_report.supported_modes;
        (!modes.is_empty()).then(|| modes.clone())
    }

    /// `SupportedLayers` (Presentation1) - the `Layer` values the
    /// child's backend accepts; `None` while unreported.
    async fn presentation_supported_layers(&self) -> Option<Vec<SmearorLayer>> {
        let layers = &self.presentation_report.supported_layers;
        (!layers.is_empty()).then(|| layers.clone())
    }
}
