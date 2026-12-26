//! D-Bus client proxy for `io.smearor.ProcessManager1.Presentation` -
//! the process-scoped mirror of `io.smearor.Presentation1`: named
//! `Set*` methods per writable contract property, the generic `a{sv}`
//! `ReportPresentation`, and the `ProcessPresentationChanged` signal.

use crate::Label;
use crate::ProcessEventData;
use crate::ProcessId;
use zbus::fdo;

/// Typed client stub for `io.smearor.ProcessManager1.Presentation`.
#[zbus::proxy(
    interface = "io.smearor.ProcessManager1.Presentation",
    default_service = "io.smearor.ProcessManager",
    default_path = "/io/smearor/ProcessManager"
)]
pub trait ProcessManagerPresentation {
    /// Sets the `Mode` of process `id` - `windowed`, `fullscreen` or
    /// `layer`; one `ProcessPresentationChanged`, forwarded to the
    /// running child's `io.smearor.Presentation1` when discovered.
    async fn set_mode(&self, id: ProcessId, mode: &str) -> fdo::Result<()>;

    /// Sets the `Mode` of every process under `label`; returns the
    /// affected `ProcessId`s.
    async fn set_mode_label(&self, label: Label, mode: &str) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `Layer` of process `id` - `background`, `bottom`,
    /// `top` or `overlay`; only effective on layer surfaces.
    async fn set_layer(&self, id: ProcessId, layer: &str) -> fdo::Result<()>;

    /// Sets the `Layer` of every process under `label`; returns the
    /// affected `ProcessId`s.
    async fn set_layer_label(&self, label: Label, layer: &str) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `ExclusiveZone` of process `id` - pixels reserved
    /// along the surface edges; `-2` asks for the automatic zone.
    async fn set_exclusive_zone(&self, id: ProcessId, exclusive_zone: i32) -> fdo::Result<()>;

    /// Sets the `ExclusiveZone` of every process under `label`;
    /// returns the affected `ProcessId`s.
    async fn set_exclusive_zone_label(&self, label: Label, exclusive_zone: i32) -> fdo::Result<Vec<ProcessId>>;

    /// A process reports its current `io.smearor.Presentation1`
    /// property values - same engine operation as the `Set*` calls,
    /// expressing actual state instead of a requested target. The
    /// read-only `IsLayer`/`Namespace` properties refresh the mirrored
    /// live state; unknown property names are skipped.
    async fn report_presentation(&self, id: ProcessId, properties: std::collections::HashMap<String, zbus::OwnedVariant>) -> fdo::Result<()>;

    /// An `io.smearor.Presentation1` property of a process changed -
    /// `property` is the interface's D-Bus name, `value` its
    /// wire-string form.
    #[zbus(signal)]
    fn process_presentation_changed(&self, data: ProcessEventData, property: &str, value: &str) -> zbus::Result<()>;
}
