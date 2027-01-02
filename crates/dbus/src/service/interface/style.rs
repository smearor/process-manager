//! `#[interface]` impl for [`StyleService`] -
//! `io.smearor.ProcessManager1.Style`: the named `Set*` methods of
//! `io.smearor.Style1` with a process/label selector prefix, the
//! `a{sv}` `ReportStyle` covering every contract property, and the
//! `ProcessStyleChanged` signal. The interface serves once at
//! [`crate::OBJECT_PATH`] (canonical) and once per named instance
//! under `<OBJECT_PATH>/<segment>` - the service's `instance`
//! selector is the only difference between them.

use super::report_value;
use crate::DbusError;
use crate::properties::parse_wire;
use crate::service::StyleService;
use crate::service::dispatch::dispatch;
use process_manager_model::Label;
use process_manager_model::ProcessEventData;
use process_manager_model::ProcessId;
use process_manager_runtime::CommandReply;
use process_manager_runtime::ControlCommand;
use smearor_theme_model::ColorScheme;
use smearor_theme_model::NamedColors;
use smearor_theme_model::StyleMode;
use smearor_theme_model::StyleProperty;
use smearor_theme_model::Stylesheet;
use smearor_theme_model::ThemeName;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::str::FromStr;
use tracing::warn;
use zbus::OwnedVariant;
use zbus::fdo;
use zbus::interface;
use zbus::object_server::SignalEmitter;

#[interface(name = "io.smearor.ProcessManager1.Style")]
impl StyleService {
    /// Sets the `ColorScheme` of process `id` - emits a
    /// `ProcessStyleChanged` signal, forwards the property to the
    /// running child's `io.smearor.Style1` when discovered, and carries
    /// the value into the next incarnation via
    /// `IO_SMEAROR_STYLE_COLOR_SCHEME`. `scheme` is one of `default`,
    /// `prefer-light`, `prefer-dark`, `force-light`, `force-dark`.
    async fn set_color_scheme(&self, id: ProcessId, scheme: &str) -> fdo::Result<()> {
        let scheme = ColorScheme::from_str(scheme).map_err(|error| DbusError::InvalidConfig(error.to_string()))?;
        let CommandReply { command, reply } = ControlCommand::set_style_property_at(id, self.instance(), StyleProperty::ColorScheme(scheme));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `ColorScheme` of every process under `label` - one
    /// `ProcessStyleChanged` signal per process. Returns the affected
    /// `ProcessId`s.
    async fn set_color_scheme_label(&self, label: Label, scheme: &str) -> fdo::Result<Vec<ProcessId>> {
        let scheme = ColorScheme::from_str(scheme).map_err(|error| DbusError::InvalidConfig(error.to_string()))?;
        let CommandReply { command, reply } = ControlCommand::set_style_property_label_at(label, self.instance(), StyleProperty::ColorScheme(scheme));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `ThemeName` (`gtk-theme-name`) of process `id` - same
    /// signal/forwarding semantics as `SetColorScheme`.
    async fn set_theme_name(&self, id: ProcessId, name: &str) -> fdo::Result<()> {
        let CommandReply { command, reply } = ControlCommand::set_style_property_at(id, self.instance(), StyleProperty::ThemeName(ThemeName::new(name)));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `ThemeName` of every process under `label` - returns
    /// the affected `ProcessId`s.
    async fn set_theme_name_label(&self, label: Label, name: &str) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } =
            ControlCommand::set_style_property_label_at(label, self.instance(), StyleProperty::ThemeName(ThemeName::new(name)));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `NamedColors` (`name -> CSS color` overrides) of
    /// process `id` - an empty map clears all named colors on the
    /// child. Same signal/forwarding semantics as `SetColorScheme`.
    async fn set_named_colors(&self, id: ProcessId, colors: HashMap<String, String>) -> fdo::Result<()> {
        let colors = NamedColors::from(colors.into_iter().collect::<BTreeMap<_, _>>());
        let CommandReply { command, reply } = ControlCommand::set_style_property_at(id, self.instance(), StyleProperty::NamedColors(colors));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `NamedColors` of every process under `label` - returns
    /// the affected `ProcessId`s.
    async fn set_named_colors_label(&self, label: Label, colors: HashMap<String, String>) -> fdo::Result<Vec<ProcessId>> {
        let colors = NamedColors::from(colors.into_iter().collect::<BTreeMap<_, _>>());
        let CommandReply { command, reply } = ControlCommand::set_style_property_label_at(label, self.instance(), StyleProperty::NamedColors(colors));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `Stylesheet` of process `id` - inline CSS for the
    /// child's dedicated provider; `''` removes it. Same
    /// signal/forwarding semantics as `SetColorScheme`.
    async fn set_stylesheet(&self, id: ProcessId, css: &str) -> fdo::Result<()> {
        let CommandReply { command, reply } = ControlCommand::set_style_property_at(id, self.instance(), StyleProperty::Stylesheet(Stylesheet::new(css)));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `Stylesheet` of every process under `label` - returns
    /// the affected `ProcessId`s.
    async fn set_stylesheet_label(&self, label: Label, css: &str) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } =
            ControlCommand::set_style_property_label_at(label, self.instance(), StyleProperty::Stylesheet(Stylesheet::new(css)));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `StyleMode` of process `id` - the declared rollout
    /// participation (meta-state; the child holds and reports it,
    /// never branches on it). `mode` is one of `none`, `fixed`,
    /// `remember`, `follow`. Same signal/forwarding semantics as
    /// `SetColorScheme`.
    async fn set_style_mode(&self, id: ProcessId, mode: &str) -> fdo::Result<()> {
        let mode = StyleMode::from_str(mode).map_err(|error| DbusError::InvalidConfig(error.to_string()))?;
        let CommandReply { command, reply } = ControlCommand::set_style_property_at(id, self.instance(), StyleProperty::StyleMode(mode));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `StyleMode` of every process under `label` - returns
    /// the affected `ProcessId`s.
    async fn set_style_mode_label(&self, label: Label, mode: &str) -> fdo::Result<Vec<ProcessId>> {
        let mode = StyleMode::from_str(mode).map_err(|error| DbusError::InvalidConfig(error.to_string()))?;
        let CommandReply { command, reply } = ControlCommand::set_style_property_label_at(label, self.instance(), StyleProperty::StyleMode(mode));
        dispatch(self.handle(), command, reply).await
    }

    /// A process reports its current `io.smearor.Style1` property
    /// values - same engine operation as the `Set*` calls (last writer
    /// wins on the stored desired state, `ProcessStyleChanged` per
    /// merged property), expressing actual state instead of a
    /// requested target. Unknown property names are skipped.
    async fn report_style(&self, id: ProcessId, properties: HashMap<String, OwnedVariant>) -> fdo::Result<()> {
        for (name, value) in properties {
            let Some(value) = report_value(&value) else { continue };
            match parse_wire::<StyleProperty>(&name, &value) {
                Ok(property) => {
                    let CommandReply { command, reply } = ControlCommand::set_style_property_at(id, self.instance(), property);
                    dispatch(self.handle(), command, reply).await?;
                }
                Err(error) => warn!("ReportStyle from process {} skipped: {}", id, error),
            }
        }
        Ok(())
    }

    /// An `io.smearor.Style1` property of a process changed via a
    /// `Set*`/`ReportStyle` call - `instance` names the instance
    /// segment the change applies to (the empty string addresses the
    /// canonical contract surface), `property` is the interface's
    /// D-Bus name, `value` its wire-string form.
    #[zbus(signal)]
    pub async fn process_style_changed(emitter: &SignalEmitter<'_>, data: &ProcessEventData, instance: &str, property: &str, value: &str) -> zbus::Result<()>;
}
