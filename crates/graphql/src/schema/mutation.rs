use async_graphql::Context;
use async_graphql::Object;
use async_graphql::Result;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::Rotation;
use process_manager_model::Signal;
use process_manager_runtime::ControlCommand;
use process_manager_runtime::EngineHandle;
use process_manager_runtime::ReplyReceiver;
use std::sync::Arc;
use tokio::sync::Notify;

use crate::GraphqlError;
use crate::InterfaceAuth;
use crate::schema::input::ApplicationConfigInput;
use crate::schema::input::ProcessConfigInput;

/// Control operations forwarded to the engine runtime.
///
/// Every mutation first passes the [`InterfaceAuth`] policy check
/// (`security.remote_mutation`), then dispatches a [`ControlCommand`]
/// whose reply oneshot resolves the mutation result.
pub struct MutationRoot;

/// Sends `command` over the control channel and awaits the reply
/// oneshot; channel and reply failures surface as GraphQL errors.
async fn dispatch<T, E: std::fmt::Display>(ctx: &Context<'_>, command: ControlCommand, reply: ReplyReceiver<T, E>) -> Result<T> {
    ctx.data::<EngineHandle>()?
        .send_command(command)
        .await
        .map_err(|_| GraphqlError::ChannelClosed.into_error())?;
    reply
        .await
        .map_err(|_| GraphqlError::ReplyDropped.into_error())?
        .map_err(|error| GraphqlError::EngineRejected(error.to_string()).into_error())
}

#[Object]
impl MutationRoot {
    /// Spawns a process under `label` with the given configuration and
    /// returns its `ProcessId`. Under `security.remote_mutation =
    /// "allowlist"`, `input.command` must be declared in
    /// `security.allowed_commands`.
    async fn start_process(&self, ctx: &Context<'_>, label: Label, input: ProcessConfigInput) -> Result<ProcessId> {
        let auth = ctx.data::<InterfaceAuth>()?;
        auth.check_mutation().map_err(|error| GraphqlError::from(error).into_error())?;
        auth.check_command_allowed(&input.command)
            .map_err(|error| GraphqlError::from(error).into_error())?;
        let label = Label::scoped(input.namespace.as_ref(), label.as_str());
        let (command, reply) = ControlCommand::start(label, input.into());
        dispatch(ctx, command, reply).await
    }

    /// Resolves a `.desktop` entry (path, desktop-file id or display
    /// name) on the daemon's host and spawns it under `label` - the
    /// entry supplies `command` and the base `args`; `input` carries
    /// the same optional overrides as `startProcess` (incl. `rotation`).
    /// Under `security.remote_mutation = "allowlist"`, the entry's
    /// resolved `command` must be declared in
    /// `security.allowed_commands`.
    async fn start_application(&self, ctx: &Context<'_>, label: Label, desktop_file: String, input: ApplicationConfigInput) -> Result<ProcessId> {
        let auth = ctx.data::<InterfaceAuth>()?;
        auth.check_mutation().map_err(|error| GraphqlError::from(error).into_error())?;
        let application =
            process_manager_applications::find(&desktop_file).ok_or_else(|| GraphqlError::ApplicationNotFound(desktop_file.clone()).into_error())?;
        auth.check_command_allowed(&application.command)
            .map_err(|error| GraphqlError::from(error).into_error())?;
        let args = process_manager_model::StartApplicationArgs::from(input);
        if let Some(wrapper) = &args.wrapper {
            auth.check_command_allowed(&wrapper.command)
                .map_err(|error| GraphqlError::from(error).into_error())?;
        }
        let label = Label::scoped(args.namespace.as_ref(), label.as_str());
        let (command, reply) = ControlCommand::start(label, args.into_start_args(application.command, application.args).into());
        dispatch(ctx, command, reply).await
    }

    /// Stops the selected process(es) - signals, waits, escalates.
    async fn stop_process(&self, ctx: &Context<'_>, id: Option<ProcessId>, label: Option<Label>) -> Result<bool> {
        ctx.data::<InterfaceAuth>()?
            .check_mutation()
            .map_err(|error| GraphqlError::from(error).into_error())?;
        if id.is_some() && label.is_some() {
            return Err(GraphqlError::SelectorRequired.into_error());
        }
        match id {
            Some(id) => {
                let (command, reply) = ControlCommand::stop(id);
                dispatch(ctx, command, reply).await?;
            }
            None => {
                let (command, reply) = ControlCommand::stop_label(label.ok_or_else(|| GraphqlError::SelectorRequired.into_error())?);
                dispatch(ctx, command, reply).await?;
            }
        }
        Ok(true)
    }

    /// Restarts the selected process(es), returning the new
    /// `ProcessId`(s).
    async fn restart_process(&self, ctx: &Context<'_>, id: Option<ProcessId>, label: Option<Label>) -> Result<Vec<ProcessId>> {
        ctx.data::<InterfaceAuth>()?
            .check_mutation()
            .map_err(|error| GraphqlError::from(error).into_error())?;
        if id.is_some() && label.is_some() {
            return Err(GraphqlError::SelectorRequired.into_error());
        }
        match id {
            Some(id) => {
                let (command, reply) = ControlCommand::restart(id);
                Ok(vec![dispatch(ctx, command, reply).await?])
            }
            None => {
                let (command, reply) = ControlCommand::restart_label(label.ok_or_else(|| GraphqlError::SelectorRequired.into_error())?);
                dispatch(ctx, command, reply).await
            }
        }
    }

    /// Sets the view orientation of the selected process(es); emits a
    /// `ROTATION_CHANGED` event per process and returns the affected
    /// `ProcessId`s.
    async fn set_rotation(&self, ctx: &Context<'_>, rotation: Rotation, id: Option<ProcessId>, label: Option<Label>) -> Result<Vec<ProcessId>> {
        ctx.data::<InterfaceAuth>()?
            .check_mutation()
            .map_err(|error| GraphqlError::from(error).into_error())?;
        if id.is_some() && label.is_some() {
            return Err(GraphqlError::SelectorRequired.into_error());
        }
        match id {
            Some(id) => {
                let (command, reply) = ControlCommand::set_rotation(id, rotation);
                dispatch(ctx, command, reply).await?;
                Ok(vec![id])
            }
            None => {
                let (command, reply) = ControlCommand::set_rotation_label(label.ok_or_else(|| GraphqlError::SelectorRequired.into_error())?, rotation);
                dispatch(ctx, command, reply).await
            }
        }
    }

    /// A process reports its own view orientation - e.g. a wrapper
    /// whose user rotated the window by gesture. Same engine operation
    /// as `setRotation` (emits `ROTATION_CHANGED`, carries into the next
    /// incarnation), but expresses actual state instead of a requested
    /// target.
    async fn report_rotation(&self, ctx: &Context<'_>, rotation: Rotation, id: Option<ProcessId>, label: Option<Label>) -> Result<Vec<ProcessId>> {
        ctx.data::<InterfaceAuth>()?
            .check_mutation()
            .map_err(|error| GraphqlError::from(error).into_error())?;
        if id.is_some() && label.is_some() {
            return Err(GraphqlError::SelectorRequired.into_error());
        }
        match id {
            Some(id) => {
                let (command, reply) = ControlCommand::set_rotation(id, rotation);
                dispatch(ctx, command, reply).await?;
                Ok(vec![id])
            }
            None => {
                let (command, reply) = ControlCommand::set_rotation_label(label.ok_or_else(|| GraphqlError::SelectorRequired.into_error())?, rotation);
                dispatch(ctx, command, reply).await
            }
        }
    }

    /// Delivers `signal` to the selected process(es); emits a
    /// `SIGNAL_SENT` event per process.
    async fn send_signal(&self, ctx: &Context<'_>, signal: Signal, id: Option<ProcessId>, label: Option<Label>) -> Result<bool> {
        ctx.data::<InterfaceAuth>()?
            .check_mutation()
            .map_err(|error| GraphqlError::from(error).into_error())?;
        if id.is_some() && label.is_some() {
            return Err(GraphqlError::SelectorRequired.into_error());
        }
        match id {
            Some(id) => {
                let (command, reply) = ControlCommand::send_signal(id, signal);
                dispatch(ctx, command, reply).await?;
            }
            None => {
                let (command, reply) = ControlCommand::send_signal_label(label.ok_or_else(|| GraphqlError::SelectorRequired.into_error())?, signal);
                dispatch(ctx, command, reply).await?;
            }
        }
        Ok(true)
    }

    /// Shuts the engine runtime down - the daemon then stops all
    /// managed processes and exits.
    async fn shutdown(&self, ctx: &Context<'_>) -> Result<bool> {
        ctx.data::<InterfaceAuth>()?
            .check_mutation()
            .map_err(|error| GraphqlError::from(error).into_error())?;
        ctx.data::<EngineHandle>()?
            .send_command(ControlCommand::Shutdown)
            .await
            .map_err(|_| GraphqlError::ChannelClosed.into_error())?;
        ctx.data::<Arc<Notify>>()?.notify_one();
        Ok(true)
    }
}
