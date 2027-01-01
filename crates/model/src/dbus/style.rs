//! D-Bus client proxy for `io.smearor.ProcessManager1.Style` - the
//! process-scoped mirror of `io.smearor.Style1`: named `Set*`
//! methods per contract property, the generic `a{sv}` `ReportStyle`,
//! and the `ProcessStyleChanged` signal.

use crate::Label;
use crate::ProcessEventData;
use crate::ProcessId;
use std::collections::HashMap;
use zbus::fdo;

/// Typed client stub for `io.smearor.ProcessManager1.Style`.
#[zbus::proxy(
    interface = "io.smearor.ProcessManager1.Style",
    default_service = "io.smearor.ProcessManager",
    default_path = "/io/smearor/ProcessManager"
)]
pub trait ProcessManagerStyle {
    /// Sets the `ColorScheme` of process `id` - forwards the property to
    /// the running child's `io.smearor.Style1` when discovered and
    /// carries it into the next incarnation; emits `ProcessStyleChanged`.
    /// `scheme` is one of `default`, `prefer-light`, `prefer-dark`,
    /// `force-light`, `force-dark`.
    async fn set_color_scheme(&self, id: ProcessId, scheme: &str) -> fdo::Result<()>;

    /// Sets the `ColorScheme` of every process under `label`; returns
    /// the affected `ProcessId`s.
    async fn set_color_scheme_label(&self, label: Label, scheme: &str) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `ThemeName` (`gtk-theme-name`) of process `id` - same
    /// forwarding/carry-over semantics as `SetColorScheme`.
    async fn set_theme_name(&self, id: ProcessId, name: &str) -> fdo::Result<()>;

    /// Sets the `ThemeName` of every process under `label`; returns the
    /// affected `ProcessId`s.
    async fn set_theme_name_label(&self, label: Label, name: &str) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `NamedColors` (`name -> CSS color` overrides) of process
    /// `id`; an empty map clears all named colors on the child.
    async fn set_named_colors(&self, id: ProcessId, colors: HashMap<String, String>) -> fdo::Result<()>;

    /// Sets the `NamedColors` of every process under `label`; returns
    /// the affected `ProcessId`s.
    async fn set_named_colors_label(&self, label: Label, colors: HashMap<String, String>) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `Stylesheet` of process `id` - inline CSS for the
    /// child's dedicated provider; `''` removes it. Same
    /// forwarding/carry-over semantics as `SetColorScheme`.
    async fn set_stylesheet(&self, id: ProcessId, css: &str) -> fdo::Result<()>;

    /// Sets the `Stylesheet` of every process under `label`; returns
    /// the affected `ProcessId`s.
    async fn set_stylesheet_label(&self, label: Label, css: &str) -> fdo::Result<Vec<ProcessId>>;

    /// Sets the `StyleMode` of process `id` - the declared rollout
    /// participation. `mode` is one of `none`, `fixed`, `remember`,
    /// `follow`. Same forwarding/carry-over semantics as
    /// `SetColorScheme`.
    async fn set_style_mode(&self, id: ProcessId, mode: &str) -> fdo::Result<()>;

    /// Sets the `StyleMode` of every process under `label`; returns
    /// the affected `ProcessId`s.
    async fn set_style_mode_label(&self, label: Label, mode: &str) -> fdo::Result<Vec<ProcessId>>;

    /// A process reports its current `io.smearor.Style1` property
    /// values - same engine operation as the `Set*` calls, expressing
    /// actual state instead of a requested target. Unknown property
    /// names are skipped.
    async fn report_style(&self, id: ProcessId, properties: HashMap<String, zbus::OwnedVariant>) -> fdo::Result<()>;

    /// An `io.smearor.Style1` property of a process changed -
    /// `property` is the interface's D-Bus name, `value` its
    /// wire-string form.
    #[zbus(signal)]
    fn process_style_changed(&self, data: ProcessEventData, property: &str, value: &str) -> zbus::Result<()>;
}
