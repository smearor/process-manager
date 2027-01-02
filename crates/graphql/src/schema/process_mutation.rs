//! `ProcessMutation` - the mutation object bound to one selected
//! process. `MutationRoot::process(id)`/`processes(label)` return it,
//! so contract calls read as fields on the process:
//!
//! ```graphql
//! mutation { process(id: 1) { setFill(fill: false) setColorScheme(colorScheme: FORCE_DARK) } }
//! mutation { process(id: 1) { setHidden(enabled: true, instance: "north") } }
//! mutation { processes(label: "dock") { stop } }
//! ```

use async_graphql::Context;
use async_graphql::Error;
use async_graphql::Json;
use async_graphql::Object;
use async_graphql::Result;
use process_manager_model::InstanceId;
use process_manager_model::ProcessId;
use process_manager_model::Signal;
use process_manager_runtime::CommandReply;
use process_manager_runtime::ControlCommand;
use process_manager_runtime::ReplyReceiver;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_geometry::Factor;
use smearor_commons_geometry::Rotation;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_layer::Anchors;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::KeyboardInteractivity;
use smearor_commons_layer::Margins;
use smearor_commons_layer::SmearorLayer;
use smearor_commons_timing::Milliseconds;
use smearor_presentation_model::ExclusiveZone;
use smearor_presentation_model::PresentationProperty;
use smearor_rotation_model::AnimationKind;
use smearor_rotation_model::FillStrategy;
use smearor_rotation_model::RotationProperty;
use smearor_theme_model::ColorScheme;
use smearor_theme_model::NamedColors;
use smearor_theme_model::StyleMode;
use smearor_theme_model::StyleProperty;
use smearor_theme_model::Stylesheet;
use smearor_theme_model::ThemeName;
use smearor_translucency_model::AnimationEasing;
use smearor_translucency_model::SurfaceProperty;

use crate::GraphqlError;
use crate::InterfaceAuth;
use crate::schema::input::PresentationReportInput;
use crate::schema::input::RotationReportInput;
use crate::schema::input::StyleReportInput;
use crate::schema::input::SurfaceReportInput;
use crate::schema::mutation::dispatch;

/// Lifecycle and `io.smearor.*` contract mutations for one selected
/// process. All `set*`/`report*` fields emit the contract's
/// `*_CHANGED` event and merge the value into the process's desired
/// state - the next incarnation gets it via the matching
/// `IO_SMEAROR_*` env. Every contract field takes an optional
/// `instance` segment addressing a named contract instance of the
/// process; its absence targets the canonical contract surface.
pub struct ProcessMutation {
    /// The selected process.
    id: ProcessId,
}

impl ProcessMutation {
    /// Binds the mutation object to process `id`.
    pub fn new(id: ProcessId) -> Self {
        Self { id }
    }

    /// Policy check (`security.remote_mutation`), then dispatch of one
    /// property command - the shared spine of every `set*`/`report*`
    /// field.
    async fn set(&self, ctx: &Context<'_>, command: ControlCommand, reply: ReplyReceiver<()>) -> Result<bool> {
        ctx.data::<InterfaceAuth>()?
            .check_mutation()
            .map_err(|error| GraphqlError::from(error).into_error())?;
        dispatch(ctx, command, reply).await?;
        Ok(true)
    }
}

#[Object]
impl ProcessMutation {
    /// The bound process's identifier.
    async fn id(&self) -> ProcessId {
        self.id
    }

    /// Stops the process - signals, waits, escalates.
    async fn stop(&self, ctx: &Context<'_>) -> Result<bool> {
        ctx.data::<InterfaceAuth>()?
            .check_mutation()
            .map_err(|error| GraphqlError::from(error).into_error())?;
        let CommandReply { command, reply } = ControlCommand::stop(self.id);
        dispatch(ctx, command, reply).await?;
        Ok(true)
    }

    /// Restarts the process, returning the new `ProcessId`.
    async fn restart(&self, ctx: &Context<'_>) -> Result<ProcessId> {
        ctx.data::<InterfaceAuth>()?
            .check_mutation()
            .map_err(|error| GraphqlError::from(error).into_error())?;
        let CommandReply { command, reply } = ControlCommand::restart(self.id);
        dispatch(ctx, command, reply).await
    }

    /// Delivers `signal` to the process; emits a `SIGNAL_SENT` event.
    async fn send_signal(&self, ctx: &Context<'_>, signal: Signal) -> Result<bool> {
        ctx.data::<InterfaceAuth>()?
            .check_mutation()
            .map_err(|error| GraphqlError::from(error).into_error())?;
        let CommandReply { command, reply } = ControlCommand::send_signal(self.id, signal);
        dispatch(ctx, command, reply).await?;
        Ok(true)
    }

    /// `Rotation` - sets the view orientation in degrees.
    async fn set_rotation(&self, ctx: &Context<'_>, rotation: Rotation, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(self.id, instance, RotationProperty::Rotation(rotation.degrees()));
        self.set(ctx, command, reply).await
    }

    /// `Fill` - grow the child to fill the rotated allocation.
    async fn set_fill(&self, ctx: &Context<'_>, fill: bool, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(self.id, instance, RotationProperty::Fill(fill));
        self.set(ctx, command, reply).await
    }

    /// `FillStrategy` - how the child scales into the allocation.
    async fn set_fill_strategy(&self, ctx: &Context<'_>, strategy: FillStrategy, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(self.id, instance, RotationProperty::FillStrategy(strategy));
        self.set(ctx, command, reply).await
    }

    /// `NaturalChildSize` - measure the child at its natural size.
    async fn set_natural_child_size(&self, ctx: &Context<'_>, enabled: bool, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(self.id, instance, RotationProperty::NaturalChildSize(enabled));
        self.set(ctx, command, reply).await
    }

    /// `MeasureRotatedBounds` - report rotated bounds to the layout.
    async fn set_measure_rotated_bounds(&self, ctx: &Context<'_>, enabled: bool, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(self.id, instance, RotationProperty::MeasureRotatedBounds(enabled));
        self.set(ctx, command, reply).await
    }

    /// `GestureRotation` - enable touch rotation gestures.
    async fn set_gesture_rotation(&self, ctx: &Context<'_>, enabled: bool, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(self.id, instance, RotationProperty::GestureRotation(enabled));
        self.set(ctx, command, reply).await
    }

    /// `Animations` (Rotation1) - animate rotation transitions.
    async fn set_animations(&self, ctx: &Context<'_>, enabled: bool, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(self.id, instance, RotationProperty::Animations(enabled));
        self.set(ctx, command, reply).await
    }

    /// `AnimationSpeedMs` (Rotation1) - transition duration in milliseconds.
    async fn set_animation_speed_ms(&self, ctx: &Context<'_>, speed_ms: u64, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } =
            ControlCommand::set_rotation_property_at(self.id, instance, RotationProperty::AnimationSpeedMs(Milliseconds::new(speed_ms)));
        self.set(ctx, command, reply).await
    }

    /// `AnimationOvershoot` (Rotation1) - overshoot factor of the rotation spring.
    async fn set_animation_overshoot(&self, ctx: &Context<'_>, overshoot: f64, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } =
            ControlCommand::set_rotation_property_at(self.id, instance, RotationProperty::AnimationOvershoot(Factor::new(overshoot)));
        self.set(ctx, command, reply).await
    }

    /// `AnimationZoom` (Rotation1) - zoom-out scale during animated rotations.
    async fn set_animation_zoom(&self, ctx: &Context<'_>, zoom: f64, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } =
            ControlCommand::set_rotation_property_at(self.id, instance, RotationProperty::AnimationZoom(ScaleFactor::new(zoom)));
        self.set(ctx, command, reply).await
    }

    /// `AnimationKind` (Rotation1) - which transition animation runs.
    async fn set_animation_kind(&self, ctx: &Context<'_>, kind: AnimationKind, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(self.id, instance, RotationProperty::AnimationKind(kind));
        self.set(ctx, command, reply).await
    }

    /// `InputRegion` (Rotation1) - rotate the input region along with the view.
    async fn set_input_region(&self, ctx: &Context<'_>, enabled: bool, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(self.id, instance, RotationProperty::InputRegion(enabled));
        self.set(ctx, command, reply).await
    }

    /// The process reports its own `io.smearor.Rotation1` properties -
    /// same engine operation as the `set*` fields, but expresses
    /// actual state instead of a requested target.
    async fn report_rotation(&self, ctx: &Context<'_>, properties: RotationReportInput, instance: Option<InstanceId>) -> Result<bool> {
        for property in properties.into_properties() {
            let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(self.id, instance.clone(), property);
            self.set(ctx, command, reply).await?;
        }
        Ok(true)
    }

    /// `ColorScheme` - the requested color scheme.
    async fn set_color_scheme(&self, ctx: &Context<'_>, scheme: ColorScheme, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_style_property_at(self.id, instance, StyleProperty::ColorScheme(scheme));
        self.set(ctx, command, reply).await
    }

    /// `ThemeName` - the requested `gtk-theme-name`.
    async fn set_theme_name(&self, ctx: &Context<'_>, name: ThemeName, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_style_property_at(self.id, instance, StyleProperty::ThemeName(name));
        self.set(ctx, command, reply).await
    }

    /// `NamedColors` - `name -> CSS color` overrides.
    async fn set_named_colors(&self, ctx: &Context<'_>, colors: Json<NamedColors>, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_style_property_at(self.id, instance, StyleProperty::NamedColors(colors.0));
        self.set(ctx, command, reply).await
    }

    /// `Stylesheet` - inline CSS for the child's dedicated provider;
    /// `''` removes it.
    async fn set_stylesheet(&self, ctx: &Context<'_>, css: Stylesheet, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_style_property_at(self.id, instance, StyleProperty::Stylesheet(css));
        self.set(ctx, command, reply).await
    }

    /// `StyleMode` - the declared rollout participation (meta-state;
    /// the child holds and reports it, never branches on it).
    async fn set_style_mode(&self, ctx: &Context<'_>, mode: StyleMode, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_style_property_at(self.id, instance, StyleProperty::StyleMode(mode));
        self.set(ctx, command, reply).await
    }

    /// The process reports its own `io.smearor.Style1` properties.
    async fn report_style(&self, ctx: &Context<'_>, properties: StyleReportInput, instance: Option<InstanceId>) -> Result<bool> {
        for property in properties.into_properties() {
            let CommandReply { command, reply } = ControlCommand::set_style_property_at(self.id, instance.clone(), property);
            self.set(ctx, command, reply).await?;
        }
        Ok(true)
    }

    /// `BackgroundColor`+`BackgroundOpacity` - the surface backdrop
    /// (the contract's `SetBackground` pair).
    async fn set_background(&self, ctx: &Context<'_>, color: String, opacity: f64, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } =
            ControlCommand::set_surface_property_at(self.id, instance.clone(), SurfaceProperty::BackgroundColor(color_arg(&color)?));
        self.set(ctx, command, reply).await?;
        let CommandReply { command, reply } =
            ControlCommand::set_surface_property_at(self.id, instance, SurfaceProperty::BackgroundOpacity(Alpha::new(opacity)));
        self.set(ctx, command, reply).await
    }

    /// `ChildBackgroundColor`+`ChildBackgroundOpacity` - the child
    /// backdrop (the contract's `SetChildBackground` pair).
    async fn set_child_background(&self, ctx: &Context<'_>, color: String, opacity: f64, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } =
            ControlCommand::set_surface_property_at(self.id, instance.clone(), SurfaceProperty::ChildBackgroundColor(color_arg(&color)?));
        self.set(ctx, command, reply).await?;
        let CommandReply { command, reply } =
            ControlCommand::set_surface_property_at(self.id, instance, SurfaceProperty::ChildBackgroundOpacity(Alpha::new(opacity)));
        self.set(ctx, command, reply).await
    }

    /// `ClickThrough` - pass input through the surface to windows below.
    async fn set_click_through(&self, ctx: &Context<'_>, enabled: bool, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_surface_property_at(self.id, instance, SurfaceProperty::ClickThrough(enabled));
        self.set(ctx, command, reply).await
    }

    /// `Hidden` - unmap the surface while the process keeps running.
    async fn set_hidden(&self, ctx: &Context<'_>, enabled: bool, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_surface_property_at(self.id, instance, SurfaceProperty::Hidden(enabled));
        self.set(ctx, command, reply).await
    }

    /// `Animations` (Surface1) - animate opacity transitions
    /// (`surface` prefix: the name collides with Rotation1's
    /// `Animations` on the flat field set).
    async fn set_surface_animations(&self, ctx: &Context<'_>, enabled: bool, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_surface_property_at(self.id, instance, SurfaceProperty::Animations(enabled));
        self.set(ctx, command, reply).await
    }

    /// `AnimationSpeedMs` (Surface1) - transition duration in
    /// milliseconds.
    async fn set_surface_animation_speed_ms(&self, ctx: &Context<'_>, speed_ms: u64, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } =
            ControlCommand::set_surface_property_at(self.id, instance, SurfaceProperty::AnimationSpeedMs(Milliseconds::new(speed_ms)));
        self.set(ctx, command, reply).await
    }

    /// `AnimationEasing` (Surface1) - the transition timing curve.
    async fn set_surface_animation_easing(&self, ctx: &Context<'_>, easing: AnimationEasing, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_surface_property_at(self.id, instance, SurfaceProperty::AnimationEasing(easing));
        self.set(ctx, command, reply).await
    }

    /// The process reports its own `io.smearor.Surface1` properties.
    async fn report_surface(&self, ctx: &Context<'_>, properties: SurfaceReportInput, instance: Option<InstanceId>) -> Result<bool> {
        for property in properties.into_properties() {
            let CommandReply { command, reply } = ControlCommand::set_surface_property_at(self.id, instance.clone(), property);
            self.set(ctx, command, reply).await?;
        }
        Ok(true)
    }

    /// `Mode` (Presentation1) - the desired surface mode.
    async fn set_mode(&self, ctx: &Context<'_>, mode: DisplayMode, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_presentation_property_at(self.id, instance, PresentationProperty::Mode(mode));
        self.set(ctx, command, reply).await
    }

    /// `Layer` (Presentation1) - the desired layer-shell level.
    async fn set_layer(&self, ctx: &Context<'_>, layer: SmearorLayer, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_presentation_property_at(self.id, instance, PresentationProperty::Layer(layer));
        self.set(ctx, command, reply).await
    }

    /// `ExclusiveZone` (Presentation1) - pixels reserved along the
    /// surface edges; `-2` asks for the automatic zone.
    async fn set_exclusive_zone(&self, ctx: &Context<'_>, exclusive_zone: i32, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_presentation_property_at(
            self.id,
            instance,
            PresentationProperty::ExclusiveZone(ExclusiveZone::try_from(exclusive_zone).map_err(|error| Error::new(error.to_string()))?),
        );
        self.set(ctx, command, reply).await
    }

    /// `Anchors` (Presentation1) - the edges the layer surface docks
    /// to (`["top","left"]` wire-name list).
    async fn set_anchors(&self, ctx: &Context<'_>, anchors: Json<Anchors>, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_presentation_property_at(self.id, instance, PresentationProperty::Anchors(anchors.0));
        self.set(ctx, command, reply).await
    }

    /// `Margins` (Presentation1) - per-edge pixel offsets
    /// (`{"top": 12}` map over the anchor edges).
    async fn set_margins(&self, ctx: &Context<'_>, margins: Json<Margins>, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } = ControlCommand::set_presentation_property_at(self.id, instance, PresentationProperty::Margins(margins.0));
        self.set(ctx, command, reply).await
    }

    /// `KeyboardInteractivity` (Presentation1) - the layer-shell
    /// keyboard mode (`none`/`exclusive`/`on-demand`).
    async fn set_keyboard_interactivity(&self, ctx: &Context<'_>, keyboard_interactivity: KeyboardInteractivity, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } =
            ControlCommand::set_presentation_property_at(self.id, instance, PresentationProperty::KeyboardInteractivity(keyboard_interactivity));
        self.set(ctx, command, reply).await
    }

    /// `OnAllWorkspaces` (Presentation1) - the desired all-workspaces
    /// pick; inherent on layer surfaces, desired-only on toplevels.
    async fn set_on_all_workspaces(&self, ctx: &Context<'_>, on_all_workspaces: bool, instance: Option<InstanceId>) -> Result<bool> {
        let CommandReply { command, reply } =
            ControlCommand::set_presentation_property_at(self.id, instance, PresentationProperty::OnAllWorkspaces(on_all_workspaces));
        self.set(ctx, command, reply).await
    }

    /// The process reports its own `io.smearor.Presentation1`
    /// properties (`isLayer`/`namespace` refresh the mirrored live
    /// state only).
    async fn report_presentation(&self, ctx: &Context<'_>, properties: PresentationReportInput, instance: Option<InstanceId>) -> Result<bool> {
        for property in properties.into_properties() {
            let CommandReply { command, reply } = ControlCommand::set_presentation_property_at(self.id, instance.clone(), property);
            self.set(ctx, command, reply).await?;
        }
        Ok(true)
    }
}

/// Decodes a `set*Background` color argument - the empty string
/// carries "unset"; anything else must parse as [`Color`].
fn color_arg(color: &str) -> Result<Option<Color<f64>>> {
    if color.is_empty() {
        return Ok(None);
    }
    color.parse::<Color<f64>>().map(Some).map_err(|error| Error::new(error.to_string()))
}
