//! `#[interface]` impl for [`SurfaceService`] -
//! `io.smearor.ProcessManager1.Surface`: the named `Set*` methods of
//! `io.smearor.Surface1` with a process/label selector prefix, the
//! `a{sv}` `ReportSurface` covering every contract property, and the
//! `ProcessSurfaceChanged` signal. The interface serves once at
//! [`crate::OBJECT_PATH`] (canonical) and once per named instance under
//! `<OBJECT_PATH>/<segment>` - the service's `instance` selector is
//! the only difference between them.

use super::report_value;
use crate::DbusError;
use crate::properties::parse_wire;
use crate::service::SurfaceService;
use crate::service::dispatch::dispatch;
use process_manager_model::Label;
use process_manager_model::ProcessEventData;
use process_manager_model::ProcessId;
use process_manager_runtime::CommandReply;
use process_manager_runtime::ControlCommand;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_timing::Milliseconds;
use smearor_translucency_model::AnimationEasing;
use smearor_translucency_model::SurfaceProperty;
use std::collections::HashMap;
use std::str::FromStr;
use tracing::warn;
use zbus::OwnedVariant;
use zbus::fdo;
use zbus::interface;
use zbus::object_server::SignalEmitter;

#[interface(name = "io.smearor.ProcessManager1.Surface")]
impl SurfaceService {
    /// Sets `BackgroundColor` and `BackgroundOpacity` of process `id` -
    /// one `ProcessSurfaceChanged` signal per property, forwarded to
    /// the running child's `io.smearor.Surface1` when discovered, and
    /// carried into the next incarnation via `IO_SMEAROR_SURFACE_*`.
    async fn set_background(&self, id: ProcessId, color: &str, opacity: f64) -> fdo::Result<()> {
        let CommandReply { command, reply } = ControlCommand::set_surface_property_at(id, self.instance(), SurfaceProperty::BackgroundColor(color_arg(color)?));
        dispatch(self.handle(), command, reply).await?;
        let CommandReply { command, reply } =
            ControlCommand::set_surface_property_at(id, self.instance(), SurfaceProperty::BackgroundOpacity(Alpha::new(opacity)));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets background color and opacity of every process under
    /// `label` - returns the `ProcessId`s both properties merged into.
    async fn set_background_label(&self, label: Label, color: &str, opacity: f64) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } =
            ControlCommand::set_surface_property_label_at(label.clone(), self.instance(), SurfaceProperty::BackgroundColor(color_arg(color)?));
        dispatch(self.handle(), command, reply).await?;
        let CommandReply { command, reply } =
            ControlCommand::set_surface_property_label_at(label, self.instance(), SurfaceProperty::BackgroundOpacity(Alpha::new(opacity)));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets `ChildBackgroundColor` and `ChildBackgroundOpacity` of
    /// process `id` - same semantics as `SetBackground` for the child
    /// backdrop.
    async fn set_child_background(&self, id: ProcessId, color: &str, opacity: f64) -> fdo::Result<()> {
        let CommandReply { command, reply } =
            ControlCommand::set_surface_property_at(id, self.instance(), SurfaceProperty::ChildBackgroundColor(color_arg(color)?));
        dispatch(self.handle(), command, reply).await?;
        let CommandReply { command, reply } =
            ControlCommand::set_surface_property_at(id, self.instance(), SurfaceProperty::ChildBackgroundOpacity(Alpha::new(opacity)));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets child background color and opacity of every process under
    /// `label` - returns the affected `ProcessId`s.
    async fn set_child_background_label(&self, label: Label, color: &str, opacity: f64) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } =
            ControlCommand::set_surface_property_label_at(label.clone(), self.instance(), SurfaceProperty::ChildBackgroundColor(color_arg(color)?));
        dispatch(self.handle(), command, reply).await?;
        let CommandReply { command, reply } =
            ControlCommand::set_surface_property_label_at(label, self.instance(), SurfaceProperty::ChildBackgroundOpacity(Alpha::new(opacity)));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `ClickThrough` of process `id` - input events pass
    /// through to windows below when `true`. Same signal/forwarding
    /// semantics as `SetBackground`.
    async fn set_click_through(&self, id: ProcessId, click_through: bool) -> fdo::Result<()> {
        let CommandReply { command, reply } = ControlCommand::set_surface_property_at(id, self.instance(), SurfaceProperty::ClickThrough(click_through));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `ClickThrough` of every process under `label` - returns
    /// the affected `ProcessId`s.
    async fn set_click_through_label(&self, label: Label, click_through: bool) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } =
            ControlCommand::set_surface_property_label_at(label, self.instance(), SurfaceProperty::ClickThrough(click_through));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `Hidden` of process `id` - the surface unmaps while
    /// the process keeps running. Same signal/forwarding semantics
    /// as `SetBackground`.
    async fn set_hidden(&self, id: ProcessId, hidden: bool) -> fdo::Result<()> {
        let CommandReply { command, reply } = ControlCommand::set_surface_property_at(id, self.instance(), SurfaceProperty::Hidden(hidden));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `Hidden` of every process under `label` - returns
    /// the affected `ProcessId`s.
    async fn set_hidden_label(&self, label: Label, hidden: bool) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } = ControlCommand::set_surface_property_label_at(label, self.instance(), SurfaceProperty::Hidden(hidden));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `Animations` of process `id` - animate background
    /// transitions. Same signal/forwarding semantics as `SetBackground`.
    async fn set_animations(&self, id: ProcessId, animations: bool) -> fdo::Result<()> {
        let CommandReply { command, reply } = ControlCommand::set_surface_property_at(id, self.instance(), SurfaceProperty::Animations(animations));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `Animations` of every process under `label` - returns
    /// the affected `ProcessId`s.
    async fn set_animations_label(&self, label: Label, animations: bool) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } = ControlCommand::set_surface_property_label_at(label, self.instance(), SurfaceProperty::Animations(animations));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `AnimationSpeedMs` of process `id` - background
    /// transition duration in milliseconds. Same signal/forwarding
    /// semantics as `SetBackground`.
    async fn set_animation_speed_ms(&self, id: ProcessId, speed_ms: u64) -> fdo::Result<()> {
        let CommandReply { command, reply } =
            ControlCommand::set_surface_property_at(id, self.instance(), SurfaceProperty::AnimationSpeedMs(Milliseconds::new(speed_ms)));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `AnimationSpeedMs` of every process under `label` -
    /// returns the affected `ProcessId`s.
    async fn set_animation_speed_ms_label(&self, label: Label, speed_ms: u64) -> fdo::Result<Vec<ProcessId>> {
        let CommandReply { command, reply } =
            ControlCommand::set_surface_property_label_at(label, self.instance(), SurfaceProperty::AnimationSpeedMs(Milliseconds::new(speed_ms)));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `AnimationEasing` of process `id` - `easing` is a
    /// `smearor-translucency` easing name (e.g. `linear`, `ease-out`).
    /// Same signal/forwarding semantics as `SetBackground`.
    async fn set_animation_easing(&self, id: ProcessId, easing: &str) -> fdo::Result<()> {
        let easing = AnimationEasing::from_str(easing).map_err(|error| DbusError::InvalidConfig(error.to_string()))?;
        let CommandReply { command, reply } = ControlCommand::set_surface_property_at(id, self.instance(), SurfaceProperty::AnimationEasing(easing));
        dispatch(self.handle(), command, reply).await
    }

    /// Sets the `AnimationEasing` of every process under `label` -
    /// returns the affected `ProcessId`s.
    async fn set_animation_easing_label(&self, label: Label, easing: &str) -> fdo::Result<Vec<ProcessId>> {
        let easing = AnimationEasing::from_str(easing).map_err(|error| DbusError::InvalidConfig(error.to_string()))?;
        let CommandReply { command, reply } = ControlCommand::set_surface_property_label_at(label, self.instance(), SurfaceProperty::AnimationEasing(easing));
        dispatch(self.handle(), command, reply).await
    }

    /// A process reports its current `io.smearor.Surface1` property
    /// values - same engine operation as the `Set*` calls, expressing
    /// actual state instead of a requested target. Unknown property
    /// names are skipped.
    async fn report_surface(&self, id: ProcessId, properties: HashMap<String, OwnedVariant>) -> fdo::Result<()> {
        for (name, value) in properties {
            let Some(value) = report_value(&value) else { continue };
            match parse_wire::<SurfaceProperty>(&name, &value) {
                Ok(property) => {
                    let CommandReply { command, reply } = ControlCommand::set_surface_property_at(id, self.instance(), property);
                    dispatch(self.handle(), command, reply).await?;
                }
                Err(error) => warn!("ReportSurface from process {} skipped: {}", id, error),
            }
        }
        Ok(())
    }

    /// An `io.smearor.Surface1` property of a process changed via a
    /// `Set*`/`ReportSurface` call - `instance` names the instance
    /// segment the change applies to (the empty string addresses the
    /// canonical contract surface), `property` is the interface's
    /// D-Bus name, `value` its wire-string form.
    #[zbus(signal)]
    pub async fn process_surface_changed(emitter: &SignalEmitter<'_>, data: &ProcessEventData, instance: &str, property: &str, value: &str)
    -> zbus::Result<()>;
}

/// Decodes a `Set*Background` color argument - the empty wire string
/// carries "unset"; anything else must parse as [`Color`].
fn color_arg(color: &str) -> fdo::Result<Option<Color<f64>>> {
    if color.is_empty() {
        return Ok(None);
    }
    Ok(Some(color.parse::<Color<f64>>().map_err(|error| DbusError::InvalidConfig(error.to_string()))?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use process_manager_model::DomainEvent;
    use process_manager_model::InstanceId;
    use process_manager_model::ProcessId;
    use process_manager_runtime::ControlCommand;
    use process_manager_runtime::EngineSnapshot;
    use smearor_commons_daemon::RuntimeHub;
    use smearor_translucency_model::SurfaceProperty;

    /// Pumps `call` until the service's command lands in the hub queue -
    /// `dispatch` awaits the reply afterwards, so the caller answers the
    /// captured oneshot before awaiting the returned handle.
    async fn dispatch_one<F>(hub: &mut RuntimeHub<DomainEvent, EngineSnapshot, ControlCommand>, call: F) -> (ControlCommand, tokio::task::JoinHandle<F::Output>)
    where
        F: std::future::Future + Send + 'static,
        F::Output: Send,
    {
        let call = tokio::spawn(call);
        let command = loop {
            match hub.try_recv_command() {
                Ok(command) => break command,
                Err(_) => tokio::task::yield_now().await,
            }
        };
        (command, call)
    }

    #[tokio::test(flavor = "current_thread")]
    async fn instance_scoped_service_routes_the_segment() {
        let (mut hub, handle) = RuntimeHub::with_state_capacities(4, 4, Vec::new());
        let north = InstanceId::from_id("north").ok();
        let service = SurfaceService::new_at(handle, north.clone());
        let (command, call) = dispatch_one(&mut hub, async move { service.set_hidden(ProcessId::new(1), true).await }).await;
        match command {
            ControlCommand::SetSurfaceProperty { id, instance, property, reply } => {
                assert_eq!(id, ProcessId::new(1));
                assert_eq!(instance, north);
                assert_eq!(property, SurfaceProperty::Hidden(true));
                reply.send(Ok(())).unwrap();
            }
            other => panic!("unexpected command {other:?}"),
        }
        assert!(call.await.unwrap().is_ok());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn canonical_service_keeps_the_flat_addressing() {
        let (mut hub, handle) = RuntimeHub::with_state_capacities(4, 4, Vec::new());
        let service = SurfaceService::new(handle);
        let (command, call) = dispatch_one(&mut hub, async move { service.set_hidden(ProcessId::new(2), false).await }).await;
        match command {
            ControlCommand::SetSurfaceProperty { instance, property, reply, .. } => {
                assert_eq!(instance, None);
                assert_eq!(property, SurfaceProperty::Hidden(false));
                reply.send(Ok(())).unwrap();
            }
            other => panic!("unexpected command {other:?}"),
        }
        assert!(call.await.unwrap().is_ok());
    }
}
