//! D-Bus client proxy for `io.smearor.ProcessManager1.Rotation` - the
//! process-scoped mirror of `io.smearor.Rotation1`: named `Set*`
//! methods per contract property, the generic `a{sv}` `ReportRotation`,
//! `GetRotation`, and the `ProcessRotationChanged` signal.

use crate::Label;
use crate::ProcessEventData;
use crate::ProcessId;
use zbus::fdo;

/// Typed client stub for `io.smearor.ProcessManager1.Rotation`.
#[zbus::proxy(
    interface = "io.smearor.ProcessManager1.Rotation",
    default_service = "io.smearor.ProcessManager",
    default_path = "/io/smearor/ProcessManager"
)]
pub trait ProcessManagerRotation {
    /// Sets the view orientation of process `id` to `degrees`;
    /// emits `ProcessRotationChanged`.
    async fn set_rotation(&self, id: ProcessId, degrees: f64) -> fdo::Result<()>;

    /// Sets the view orientation of every process under `label` to
    /// `degrees`; returns the affected `ProcessId`s.
    async fn set_rotation_label(&self, label: Label, degrees: f64) -> fdo::Result<Vec<ProcessId>>;

    /// A process reports its current `io.smearor.Rotation1` property
    /// values - `{"Rotation": 90.0}` reports the orientation after e.g.
    /// a user gesture; any other contract property (`FillStrategy`,
    /// `AnimationKind`, `GestureRotation`, ...) reports the same way.
    /// Same engine operation as `SetRotation`, expressing actual state
    /// rather than a requested target. Unknown property names are
    /// skipped.
    async fn report_rotation(&self, id: ProcessId, properties: std::collections::HashMap<String, zbus::OwnedVariant>) -> fdo::Result<()>;

    /// The current view orientation of process `id` in degrees - `None`
    /// when the process has no rotation or does not exist.
    async fn get_rotation(&self, id: ProcessId) -> fdo::Result<Option<f64>>;

    /// Sets the `Fill` of process `id`; emits
    /// `ProcessRotationChanged` and forwards to the child's
    /// `io.smearor.Rotation1` when discovered.
    async fn set_fill(&self, id: ProcessId, fill: bool) -> fdo::Result<()>;

    /// Sets the `Fill` of every process under `label`; returns the
    /// affected `ProcessId`s.
    async fn set_fill_label(&self, label: Label, fill: bool) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `FillStrategy` of process `id` - `strategy` is `fit`,
    /// `cover` or `clamp`.
    async fn set_fill_strategy(&self, id: ProcessId, strategy: &str) -> fdo::Result<()>;

    /// Sets the `FillStrategy` of every process under `label`.
    async fn set_fill_strategy_label(&self, label: Label, strategy: &str) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `NaturalChildSize` of process `id`.
    async fn set_natural_child_size(&self, id: ProcessId, natural_child_size: bool) -> fdo::Result<()>;

    /// Sets the `NaturalChildSize` of every process under `label`.
    async fn set_natural_child_size_label(&self, label: Label, natural_child_size: bool) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `MeasureRotatedBounds` of process `id`.
    async fn set_measure_rotated_bounds(&self, id: ProcessId, measure_rotated_bounds: bool) -> fdo::Result<()>;

    /// Sets the `MeasureRotatedBounds` of every process under `label`.
    async fn set_measure_rotated_bounds_label(&self, label: Label, measure_rotated_bounds: bool) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `GestureRotation` of process `id`.
    async fn set_gesture_rotation(&self, id: ProcessId, gesture_rotation: bool) -> fdo::Result<()>;

    /// Sets the `GestureRotation` of every process under `label`.
    async fn set_gesture_rotation_label(&self, label: Label, gesture_rotation: bool) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `Animations` of process `id`.
    async fn set_animations(&self, id: ProcessId, animations: bool) -> fdo::Result<()>;

    /// Sets the `Animations` of every process under `label`.
    async fn set_animations_label(&self, label: Label, animations: bool) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `AnimationSpeedMs` of process `id` - transition
    /// duration in milliseconds.
    async fn set_animation_speed_ms(&self, id: ProcessId, speed_ms: u64) -> fdo::Result<()>;

    /// Sets the `AnimationSpeedMs` of every process under `label`.
    async fn set_animation_speed_ms_label(&self, label: Label, speed_ms: u64) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `AnimationOvershoot` of process `id` - spring
    /// overshoot factor.
    async fn set_animation_overshoot(&self, id: ProcessId, overshoot: f64) -> fdo::Result<()>;

    /// Sets the `AnimationOvershoot` of every process under `label`.
    async fn set_animation_overshoot_label(&self, label: Label, overshoot: f64) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `AnimationZoom` of process `id` - zoom-out scale
    /// during animated rotations.
    async fn set_animation_zoom(&self, id: ProcessId, zoom: f64) -> fdo::Result<()>;

    /// Sets the `AnimationZoom` of every process under `label`.
    async fn set_animation_zoom_label(&self, label: Label, zoom: f64) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `AnimationKind` of process `id` - `kind` is
    /// `rotation` or `rotation-zoom`.
    async fn set_animation_kind(&self, id: ProcessId, kind: &str) -> fdo::Result<()>;

    /// Sets the `AnimationKind` of every process under `label`.
    async fn set_animation_kind_label(&self, label: Label, kind: &str) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `InputRegion` of process `id` - rotate the input
    /// region along with the view.
    async fn set_input_region(&self, id: ProcessId, input_region: bool) -> fdo::Result<()>;

    /// Sets the `InputRegion` of every process under `label`.
    async fn set_input_region_label(&self, label: Label, input_region: bool) -> fdo::Result<Vec<ProcessId>>;

    /// An `io.smearor.Rotation1` property of a process changed -
    /// `property` is the interface's D-Bus name, `value` its
    /// wire-string form.
    #[zbus(signal)]
    fn process_rotation_changed(&self, data: ProcessEventData, property: &str, value: &str) -> zbus::Result<()>;
}
