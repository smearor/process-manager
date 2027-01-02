//! `#[interface]` impl for [`PresentationService`] -
//! `io.smearor.ProcessManager1.Presentation`: the named `Set*` methods
//! of `io.smearor.Presentation1` with a process/label selector prefix,
//! the `a{sv}` `ReportPresentation` covering every contract property,
//! and the `ProcessPresentationChanged` signal. The interface serves
//! once at [`crate::OBJECT_PATH`] (canonical) and once per named
//! instance under `<OBJECT_PATH>/<segment>` - the service's `instance`
//! selector is the only difference between them.

use super::report_value;
use crate::DbusError;
use crate::properties::parse_wire;
use crate::service::PresentationService;
use crate::service::dispatch::dispatch;
use process_manager_model::Label;
use process_manager_model::ProcessEventData;
use process_manager_model::ProcessId;
use process_manager_runtime::CommandReply;
use process_manager_runtime::ControlCommand;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::SmearorLayer;
use smearor_presentation_model::ExclusiveZone;
use smearor_presentation_model::PresentationProperty;
use std::collections::HashMap;
use std::str::FromStr;
use tracing::warn;
use zbus::OwnedVariant;
use zbus::fdo;
use zbus::interface;
use zbus::object_server::SignalEmitter;

#[interface(name = "io.smearor.ProcessManager1.Presentation")]
impl PresentationService {
    /// Sets the `Mode` of process `id` - `mode` is a
    /// `smearor-commons-layer` display-mode name (`windowed`,
    /// `fullscreen`, `layer`). One `ProcessPresentationChanged` signal,
    /// forwarded to the running child's `io.smearor.Presentation1` when
    /// discovered, and carried into the next incarnation via
    /// `IO_SMEAROR_PRESENTATION_*`.
    async fn set_mode(&self, id: ProcessId, mode: &str) -> fdo::Result<()> {
        let mode = DisplayMode::from_str(mode).map_err(|error| DbusError::InvalidConfig(error.to_string()))?;
        let CommandReply { command, reply } = ControlCommand::set_presentation_property_at(id, self.instance(), PresentationProperty::Mode(mode));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `Mode` of every process under `label` - returns the
    /// affected `ProcessId`s.
    async fn set_mode_label(&self, label: Label, mode: &str) -> fdo::Result<Vec<ProcessId>> {
        let mode = DisplayMode::from_str(mode).map_err(|error| DbusError::InvalidConfig(error.to_string()))?;
        let CommandReply { command, reply } = ControlCommand::set_presentation_property_label_at(label, self.instance(), PresentationProperty::Mode(mode));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `Layer` of process `id` - `layer` is a `SmearorLayer`
    /// name (`background`, `bottom`, `top`, `overlay`); only effective
    /// on layer surfaces. Same signal/forwarding semantics as
    /// `SetMode`.
    async fn set_layer(&self, id: ProcessId, layer: &str) -> fdo::Result<()> {
        let layer = SmearorLayer::from_str(layer).map_err(|error| DbusError::InvalidConfig(error.to_string()))?;
        let CommandReply { command, reply } = ControlCommand::set_presentation_property_at(id, self.instance(), PresentationProperty::Layer(layer));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `Layer` of every process under `label` - returns the
    /// affected `ProcessId`s.
    async fn set_layer_label(&self, label: Label, layer: &str) -> fdo::Result<Vec<ProcessId>> {
        let layer = SmearorLayer::from_str(layer).map_err(|error| DbusError::InvalidConfig(error.to_string()))?;
        let CommandReply { command, reply } = ControlCommand::set_presentation_property_label_at(label, self.instance(), PresentationProperty::Layer(layer));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `ExclusiveZone` of process `id` - pixels reserved along
    /// the surface edges; `-2` asks for the automatic zone. Same
    /// signal/forwarding semantics as `SetMode`.
    async fn set_exclusive_zone(&self, id: ProcessId, exclusive_zone: i32) -> fdo::Result<()> {
        let CommandReply { command, reply } = ControlCommand::set_presentation_property_at(
            id,
            self.instance(),
            PresentationProperty::ExclusiveZone(ExclusiveZone::try_from(exclusive_zone).map_err(|error| DbusError::InvalidConfig(error.to_string()))?),
        );
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `ExclusiveZone` of every process under `label` -
    /// returns the affected `ProcessId`s.
    async fn set_exclusive_zone_label(&self, label: Label, exclusive_zone: i32) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } = ControlCommand::set_presentation_property_label_at(
            label,
            self.instance(),
            PresentationProperty::ExclusiveZone(ExclusiveZone::try_from(exclusive_zone).map_err(|error| DbusError::InvalidConfig(error.to_string()))?),
        );
        dispatch(self.handle(), command, reply).await
    }

    /// A process reports its current `io.smearor.Presentation1`
    /// property values - same engine operation as the `Set*` calls,
    /// expressing actual state instead of a requested target. The
    /// read-only `IsLayer`/`Namespace` properties refresh the mirrored
    /// live state; unknown property names are skipped.
    async fn report_presentation(&self, id: ProcessId, properties: HashMap<String, OwnedVariant>) -> fdo::Result<()> {
        for (name, value) in properties {
            let Some(value) = report_value(&value) else { continue };
            match parse_wire::<PresentationProperty>(&name, &value) {
                Ok(property) => {
                    let CommandReply { command, reply } = ControlCommand::set_presentation_property_at(id, self.instance(), property);
                    dispatch(self.handle(), command, reply).await?;
                }
                Err(error) => warn!("ReportPresentation from process {} skipped: {}", id, error),
            }
        }
        Ok(())
    }

    /// An `io.smearor.Presentation1` property of a process changed via a
    /// `Set*`/`ReportPresentation` call - `instance` names the
    /// instance segment the change applies to (the empty string
    /// addresses the canonical contract surface), `property` is the
    /// interface's D-Bus name, `value` its wire-string form.
    #[zbus(signal)]
    pub async fn process_presentation_changed(
        emitter: &SignalEmitter<'_>,
        data: &ProcessEventData,
        instance: &str,
        property: &str,
        value: &str,
    ) -> zbus::Result<()>;
}
