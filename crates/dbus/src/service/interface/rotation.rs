//! `#[interface]` impl for [`RotationService`] -
//! `io.smearor.ProcessManager1.Rotation`: the named `Set*`
//! methods of `io.smearor.Rotation1` with a process/label selector
//! prefix, the `a{sv}` `ReportRotation` covering every contract
//! property, `GetRotation`, and the `ProcessRotationChanged` signal.
//! The interface serves once at [`crate::OBJECT_PATH`] (canonical) and
//! once per named instance under `<OBJECT_PATH>/<segment>` - the
//! service's `instance` selector is the only difference between them.

use super::report_value;
use crate::DbusError;
use crate::properties::parse_wire;
use crate::service::RotationService;
use crate::service::dispatch::dispatch;
use process_manager_model::Label;
use process_manager_model::ProcessEventData;
use process_manager_model::ProcessId;
use process_manager_runtime::CommandReply;
use process_manager_runtime::ControlCommand;
use smearor_commons_geometry::Factor;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_timing::Milliseconds;
use smearor_rotation_model::AnimationKind;
use smearor_rotation_model::FillStrategy;
use smearor_rotation_model::RotationProperty;
use std::collections::HashMap;
use std::str::FromStr;
use tracing::warn;
use zbus::OwnedVariant;
use zbus::fdo;
use zbus::interface;
use zbus::object_server::SignalEmitter;

#[interface(name = "io.smearor.ProcessManager1.Rotation")]
impl RotationService {
    /// Sets the view orientation of process `id` to `degrees` -
    /// emits a `ProcessRotationChanged` signal and injects the value as
    /// `IO_SMEAROR_ROTATION_ROTATION` into the next incarnation's
    /// environment. `0`/`90`/`180`/`270` select a table edge; any other
    /// value is a free rotation.
    async fn set_rotation(&self, id: ProcessId, degrees: f64) -> fdo::Result<()> {
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(id, self.instance(), RotationProperty::Rotation(degrees));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the view orientation of every process under `label` to
    /// `degrees` - one `ProcessRotationChanged` signal per process.
    /// Returns the affected `ProcessId`s (empty when `label` matched
    /// nothing).
    async fn set_rotation_label(&self, label: Label, degrees: f64) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_label_at(label, self.instance(), RotationProperty::Rotation(degrees));
        dispatch(self.handle(), command, reply).await
    }

    /// A process reports its current `io.smearor.Rotation1` property
    /// values - `{"Rotation": 90.0}` reports the orientation after e.g.
    /// a user gesture; any other contract property (`FillStrategy`,
    /// `AnimationKind`, `GestureRotation`, ...) reports the same way.
    /// Same engine operation as `SetRotation` (last writer wins on the
    /// stored desired state, `ProcessRotationChanged` per merged
    /// property, re-injected as `IO_SMEAROR_ROTATION_*` on the next
    /// spawn), expressing actual state instead of a requested target.
    /// Unknown property names are skipped.
    async fn report_rotation(&self, id: ProcessId, properties: HashMap<String, OwnedVariant>) -> fdo::Result<()> {
        for (name, value) in properties {
            let Some(value) = report_value(&value) else { continue };
            match parse_wire::<RotationProperty>(&name, &value) {
                Ok(property) => {
                    let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(id, self.instance(), property);
                    dispatch(self.handle(), command, reply).await?;
                }
                Err(error) => warn!("ReportRotation from process {} skipped: {}", id, error),
            }
        }
        Ok(())
    }

    /// The current view orientation of process `id` in degrees -
    /// `None` when the process has no rotation or does not exist. On
    /// an instance-scoped object this reads the named instance's
    /// mirror instead of the canonical live value.
    async fn get_rotation(&self, id: ProcessId) -> fdo::Result<Option<f64>> {
        Ok(self
            .handle()
            .snapshot()
            .state
            .iter()
            .find(|info| info.id == id)
            .and_then(|info| match self.instance() {
                None => info.rotation,
                Some(segment) => info
                    .instances
                    .iter()
                    .find(|instance| instance.id == segment)
                    .and_then(|instance| instance.rotation),
            })
            .map(|rotation| rotation.degrees()))
    }

    /// Sets the `Fill` of process `id` - grow the child to fill the
    /// rotated allocation. One `ProcessRotationChanged` signal,
    /// forwarded to the running child's `io.smearor.Rotation1` when
    /// discovered, and carried into the next incarnation via
    /// `IO_SMEAROR_ROTATION_FILL`.
    async fn set_fill(&self, id: ProcessId, fill: bool) -> fdo::Result<()> {
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(id, self.instance(), RotationProperty::Fill(fill));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `Fill` of every process under `label` - one
    /// `ProcessRotationChanged` signal per process. Returns the
    /// affected `ProcessId`s.
    async fn set_fill_label(&self, label: Label, fill: bool) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_label_at(label, self.instance(), RotationProperty::Fill(fill));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `FillStrategy` of process `id` - `strategy` is one of
    /// `fit`, `cover`, `clamp`. Same signal/forwarding semantics as
    /// `SetFill`.
    async fn set_fill_strategy(&self, id: ProcessId, strategy: &str) -> fdo::Result<()> {
        let strategy = FillStrategy::from_str(strategy).map_err(|error| DbusError::InvalidConfig(error.to_string()))?;
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(id, self.instance(), RotationProperty::FillStrategy(strategy));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `FillStrategy` of every process under `label` - returns
    /// the affected `ProcessId`s.
    async fn set_fill_strategy_label(&self, label: Label, strategy: &str) -> fdo::Result<Vec<ProcessId>> {
        let strategy = FillStrategy::from_str(strategy).map_err(|error| DbusError::InvalidConfig(error.to_string()))?;
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_label_at(label, self.instance(), RotationProperty::FillStrategy(strategy));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `NaturalChildSize` of process `id` - measure the child
    /// at its natural size. Same signal/forwarding semantics as
    /// `SetFill`.
    async fn set_natural_child_size(&self, id: ProcessId, natural_child_size: bool) -> fdo::Result<()> {
        let CommandReply { command, reply } =
            ControlCommand::set_rotation_property_at(id, self.instance(), RotationProperty::NaturalChildSize(natural_child_size));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `NaturalChildSize` of every process under `label` -
    /// returns the affected `ProcessId`s.
    async fn set_natural_child_size_label(&self, label: Label, natural_child_size: bool) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } =
            ControlCommand::set_rotation_property_label_at(label, self.instance(), RotationProperty::NaturalChildSize(natural_child_size));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `MeasureRotatedBounds` of process `id` - report the
    /// rotated bounding box to the layout. Same signal/forwarding
    /// semantics as `SetFill`.
    async fn set_measure_rotated_bounds(&self, id: ProcessId, measure_rotated_bounds: bool) -> fdo::Result<()> {
        let CommandReply { command, reply } =
            ControlCommand::set_rotation_property_at(id, self.instance(), RotationProperty::MeasureRotatedBounds(measure_rotated_bounds));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `MeasureRotatedBounds` of every process under `label` -
    /// returns the affected `ProcessId`s.
    async fn set_measure_rotated_bounds_label(&self, label: Label, measure_rotated_bounds: bool) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } =
            ControlCommand::set_rotation_property_label_at(label, self.instance(), RotationProperty::MeasureRotatedBounds(measure_rotated_bounds));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `GestureRotation` of process `id` - two-finger rotate
    /// gesture. Same signal/forwarding semantics as `SetFill`.
    async fn set_gesture_rotation(&self, id: ProcessId, gesture_rotation: bool) -> fdo::Result<()> {
        let CommandReply { command, reply } =
            ControlCommand::set_rotation_property_at(id, self.instance(), RotationProperty::GestureRotation(gesture_rotation));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `GestureRotation` of every process under `label` -
    /// returns the affected `ProcessId`s.
    async fn set_gesture_rotation_label(&self, label: Label, gesture_rotation: bool) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } =
            ControlCommand::set_rotation_property_label_at(label, self.instance(), RotationProperty::GestureRotation(gesture_rotation));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `Animations` of process `id` - animate rotation
    /// transitions. Same signal/forwarding semantics as `SetFill`.
    async fn set_animations(&self, id: ProcessId, animations: bool) -> fdo::Result<()> {
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(id, self.instance(), RotationProperty::Animations(animations));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `Animations` of every process under `label` - returns
    /// the affected `ProcessId`s.
    async fn set_animations_label(&self, label: Label, animations: bool) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_label_at(label, self.instance(), RotationProperty::Animations(animations));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `AnimationSpeedMs` of process `id` - rotation
    /// transition duration in milliseconds. Same signal/forwarding
    /// semantics as `SetFill`.
    async fn set_animation_speed_ms(&self, id: ProcessId, speed_ms: u64) -> fdo::Result<()> {
        let CommandReply { command, reply } =
            ControlCommand::set_rotation_property_at(id, self.instance(), RotationProperty::AnimationSpeedMs(Milliseconds::new(speed_ms)));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `AnimationSpeedMs` of every process under `label` -
    /// returns the affected `ProcessId`s.
    async fn set_animation_speed_ms_label(&self, label: Label, speed_ms: u64) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } =
            ControlCommand::set_rotation_property_label_at(label, self.instance(), RotationProperty::AnimationSpeedMs(Milliseconds::new(speed_ms)));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `AnimationOvershoot` of process `id` - overshoot factor
    /// of the rotation spring. Same signal/forwarding semantics as
    /// `SetFill`.
    async fn set_animation_overshoot(&self, id: ProcessId, overshoot: f64) -> fdo::Result<()> {
        let CommandReply { command, reply } =
            ControlCommand::set_rotation_property_at(id, self.instance(), RotationProperty::AnimationOvershoot(Factor::new(overshoot)));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `AnimationOvershoot` of every process under `label` -
    /// returns the affected `ProcessId`s.
    async fn set_animation_overshoot_label(&self, label: Label, overshoot: f64) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } =
            ControlCommand::set_rotation_property_label_at(label, self.instance(), RotationProperty::AnimationOvershoot(Factor::new(overshoot)));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `AnimationZoom` of process `id` - zoom-out scale during
    /// animated rotations. Same signal/forwarding semantics as
    /// `SetFill`.
    async fn set_animation_zoom(&self, id: ProcessId, zoom: f64) -> fdo::Result<()> {
        let CommandReply { command, reply } =
            ControlCommand::set_rotation_property_at(id, self.instance(), RotationProperty::AnimationZoom(ScaleFactor::new(zoom)));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `AnimationZoom` of every process under `label` -
    /// returns the affected `ProcessId`s.
    async fn set_animation_zoom_label(&self, label: Label, zoom: f64) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } =
            ControlCommand::set_rotation_property_label_at(label, self.instance(), RotationProperty::AnimationZoom(ScaleFactor::new(zoom)));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `AnimationKind` of process `id` - `kind` is one of
    /// `rotation`, `rotation-zoom`. Same signal/forwarding semantics
    /// as `SetFill`.
    async fn set_animation_kind(&self, id: ProcessId, kind: &str) -> fdo::Result<()> {
        let kind = AnimationKind::from_str(kind).map_err(|error| DbusError::InvalidConfig(error.to_string()))?;
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(id, self.instance(), RotationProperty::AnimationKind(kind));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `AnimationKind` of every process under `label` -
    /// returns the affected `ProcessId`s.
    async fn set_animation_kind_label(&self, label: Label, kind: &str) -> fdo::Result<Vec<ProcessId>> {
        let kind = AnimationKind::from_str(kind).map_err(|error| DbusError::InvalidConfig(error.to_string()))?;
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_label_at(label, self.instance(), RotationProperty::AnimationKind(kind));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `InputRegion` of process `id` - rotate the input region
    /// along with the view. Same signal/forwarding semantics as
    /// `SetFill`.
    async fn set_input_region(&self, id: ProcessId, input_region: bool) -> fdo::Result<()> {
        let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(id, self.instance(), RotationProperty::InputRegion(input_region));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `InputRegion` of every process under `label` - returns
    /// the affected `ProcessId`s.
    async fn set_input_region_label(&self, label: Label, input_region: bool) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } =
            ControlCommand::set_rotation_property_label_at(label, self.instance(), RotationProperty::InputRegion(input_region));
        dispatch(self.handle(), command, reply).await
    }

    /// An `io.smearor.Rotation1` property of a process changed via a
    /// `Set*`/`ReportRotation` call - `instance` names the instance
    /// segment the change applies to (the empty string addresses the
    /// canonical contract surface), `property` is the interface's
    /// D-Bus name (usually `Rotation`), `value` its wire-string form.
    #[zbus(signal)]
    pub async fn process_rotation_changed(
        emitter: &SignalEmitter<'_>,
        data: &ProcessEventData,
        instance: &str,
        property: &str,
        value: &str,
    ) -> zbus::Result<()>;
}
