use async_graphql::Context;
use async_graphql::Object;
use async_graphql::Result;
use process_manager_model::ApplicationKey;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::ProfileName;
use process_manager_runtime::CommandReply;
use process_manager_runtime::ControlCommand;
use process_manager_runtime::EngineHandle;
use process_manager_runtime::ReplyReceiver;
use std::sync::Arc;
use tokio::sync::Notify;

use crate::GraphqlError;
use crate::InterfaceAuth;
use crate::schema::ProcessMutation;
use crate::schema::input::ApplicationConfigInput;
use crate::schema::input::ProcessConfigInput;

/// Control operations forwarded to the engine runtime.
///
/// Process-bound operations live on [`ProcessMutation`]: select the
/// target(s) through `process(id)`/`processes(label)`, then call the
/// lifecycle or `io.smearor.*` contract fields on the returned
/// object(s).
pub struct MutationRoot;

/// Sends `command` over the control channel and awaits the reply
/// oneshot; channel and reply failures surface as GraphQL errors.
pub(crate) async fn dispatch<T, E: std::fmt::Display>(ctx: &Context<'_>, command: ControlCommand, reply: ReplyReceiver<T, E>) -> Result<T> {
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
    /// Binds the mutation fields to process `id` - lifecycle and
    /// `io.smearor.*` contract operations then run as fields on the
    /// returned [`ProcessMutation`]: `process(id) { setFill(fill:false) }`.
    async fn process(&self, ctx: &Context<'_>, id: ProcessId) -> Result<ProcessMutation> {
        ctx.data::<InterfaceAuth>()?
            .check_mutation()
            .map_err(|error| GraphqlError::from(error).into_error())?;
        Ok(ProcessMutation::new(id))
    }

    /// Binds the mutation fields to every process under `label` - the
    /// nested fields execute per matched process:
    /// `processes(label: "dock") { setFill(fill: false) }`.
    async fn processes(&self, ctx: &Context<'_>, label: Label) -> Result<Vec<ProcessMutation>> {
        ctx.data::<InterfaceAuth>()?
            .check_mutation()
            .map_err(|error| GraphqlError::from(error).into_error())?;
        let handle = ctx.data::<EngineHandle>()?;
        Ok(handle
            .snapshot()
            .state
            .iter()
            .filter(|info| info.label == label)
            .map(|info| ProcessMutation::new(info.id))
            .collect())
    }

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
        let CommandReply { command, reply } = ControlCommand::start(label, input.into());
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
        let CommandReply { command, reply } = ControlCommand::start(label, args.into_start_args(application.command, application.args).into());
        dispatch(ctx, command, reply).await
    }

    /// Captures the four desired `io.smearor.*` config sections of
    /// process `id` as the contract profile `<id's label>/<name>` -
    /// stored on the daemon's host under
    /// `profiles/<label>/<name>.json`.
    async fn save_contract_profile(&self, ctx: &Context<'_>, id: ProcessId, name: ProfileName) -> Result<bool> {
        ctx.data::<InterfaceAuth>()?
            .check_mutation()
            .map_err(|error| GraphqlError::from(error).into_error())?;
        let CommandReply { command, reply } = ControlCommand::save_contract_profile(id, name);
        dispatch(ctx, command, reply).await.map(|_| true)
    }

    /// Applies the contract profile `<label>/<name>` to every process
    /// under `label` - each profile property rides the
    /// `set*Property` path, emitting its `*Changed` events; returns
    /// the `ProcessId`s the profile applied to.
    async fn apply_contract_profile(&self, ctx: &Context<'_>, label: Label, name: ProfileName) -> Result<Vec<ProcessId>> {
        ctx.data::<InterfaceAuth>()?
            .check_mutation()
            .map_err(|error| GraphqlError::from(error).into_error())?;
        let CommandReply { command, reply } = ControlCommand::apply_contract_profile(label, name);
        dispatch(ctx, command, reply).await
    }

    /// Deletes the contract profile `<application>/<name>` - `true`
    /// when a stored file was removed.
    async fn delete_contract_profile(&self, ctx: &Context<'_>, application: ApplicationKey, name: ProfileName) -> Result<bool> {
        ctx.data::<InterfaceAuth>()?
            .check_mutation()
            .map_err(|error| GraphqlError::from(error).into_error())?;
        let CommandReply { command, reply } = ControlCommand::delete_contract_profile(application, name);
        dispatch(ctx, command, reply).await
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
