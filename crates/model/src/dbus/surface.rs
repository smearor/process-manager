//! D-Bus client proxy for `io.smearor.ProcessManager1.Surface` - the
//! process-scoped mirror of `io.smearor.Surface1`: named `Set*`
//! methods per contract property, the generic `a{sv}` `ReportSurface`,
//! and the `ProcessSurfaceChanged` signal.

use crate::Label;
use crate::ProcessEventData;
use crate::ProcessId;
use zbus::fdo;

/// Typed client stub for `io.smearor.ProcessManager1.Surface`.
#[zbus::proxy(
    interface = "io.smearor.ProcessManager1.Surface",
    default_service = "io.smearor.ProcessManager",
    default_path = "/io/smearor/ProcessManager"
)]
pub trait ProcessManagerSurface {
    /// Sets `BackgroundColor` and `BackgroundOpacity` of process `id` -
    /// one `ProcessSurfaceChanged` per property, forwarded to the
    /// running child's `io.smearor.Surface1` when discovered.
    async fn set_background(&self, id: ProcessId, color: &str, opacity: f64) -> fdo::Result<()>;

    /// Sets background color and opacity of every process under
    /// `label`; returns the `ProcessId`s both properties merged into.
    async fn set_background_label(&self, label: Label, color: &str, opacity: f64) -> fdo::Result<Vec<ProcessId>>;

    /// Sets `ChildBackgroundColor` and `ChildBackgroundOpacity` of
    /// process `id` - same semantics as `SetBackground` for the child
    /// backdrop.
    async fn set_child_background(&self, id: ProcessId, color: &str, opacity: f64) -> fdo::Result<()>;

    /// Sets child background color and opacity of every process under
    /// `label`; returns the `ProcessId`s both properties merged into.
    async fn set_child_background_label(&self, label: Label, color: &str, opacity: f64) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `ClickThrough` of process `id` - input events pass
    /// through to windows below when `true`.
    async fn set_click_through(&self, id: ProcessId, click_through: bool) -> fdo::Result<()>;

    /// Sets the `ClickThrough` of every process under `label`; returns
    /// the affected `ProcessId`s.
    async fn set_click_through_label(&self, label: Label, click_through: bool) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `Hidden` of process `id` - the surface unmaps while
    /// the process keeps running.
    async fn set_hidden(&self, id: ProcessId, hidden: bool) -> fdo::Result<()>;

    /// Sets the `Hidden` of every process under `label`; returns the
    /// affected `ProcessId`s.
    async fn set_hidden_label(&self, label: Label, hidden: bool) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `Animations` of process `id` - animate background
    /// transitions.
    async fn set_animations(&self, id: ProcessId, animations: bool) -> fdo::Result<()>;

    /// Sets the `Animations` of every process under `label`.
    async fn set_animations_label(&self, label: Label, animations: bool) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `AnimationSpeedMs` of process `id` - background
    /// transition duration in milliseconds.
    async fn set_animation_speed_ms(&self, id: ProcessId, speed_ms: u64) -> fdo::Result<()>;

    /// Sets the `AnimationSpeedMs` of every process under `label`.
    async fn set_animation_speed_ms_label(&self, label: Label, speed_ms: u64) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `AnimationEasing` of process `id` - `easing` is a
    /// `smearor-translucency` easing name (e.g. `linear`, `ease-out`).
    async fn set_animation_easing(&self, id: ProcessId, easing: &str) -> fdo::Result<()>;

    /// Sets the `AnimationEasing` of every process under `label`.
    async fn set_animation_easing_label(&self, label: Label, easing: &str) -> fdo::Result<Vec<ProcessId>>;

    /// A process reports its current `io.smearor.Surface1` property
    /// values - same engine operation as the `Set*` calls, expressing
    /// actual state instead of a requested target. Unknown property
    /// names are skipped.
    async fn report_surface(&self, id: ProcessId, properties: std::collections::HashMap<String, zbus::OwnedVariant>) -> fdo::Result<()>;

    /// An `io.smearor.Surface1` property of a process changed -
    /// `property` is the interface's D-Bus name, `value` its
    /// wire-string form.
    #[zbus(signal)]
    fn process_surface_changed(&self, data: ProcessEventData, property: &str, value: &str) -> zbus::Result<()>;
}
