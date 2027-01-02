use async_graphql::Context;
use async_graphql::Json;
use async_graphql::Object;
use async_graphql::Result;
use process_manager_dbus::ContractStateSource;
use process_manager_model::ApplicationKey;
use process_manager_model::ContractProfile;
use process_manager_model::DesktopApplication;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::ProcessInfo;
use process_manager_model::ProfileName;
use process_manager_runtime::CommandReply;
use process_manager_runtime::ControlCommand;
use process_manager_runtime::EngineHandle;
use process_manager_runtime::InterfaceAuth;
use std::sync::Arc;
use std::sync::OnceLock;

use crate::schema::mutation::dispatch;

/// Read access to the managed process state.
pub struct QueryRoot;

/// Live contract values from the child's own `io.smearor.*`
/// interfaces merged over the recorded desired state - `None` on
/// bus-less hosts where the D-Bus service never published its source.
fn live_source<'a>(ctx: &'a Context<'a>) -> Option<&'a ContractStateSource> {
    ctx.data::<Arc<OnceLock<ContractStateSource>>>().ok()?.get()
}

#[Object]
impl QueryRoot {
    /// All managed processes with their current state; `label` filters
    /// to the processes registered under that label.
    async fn processes(&self, ctx: &Context<'_>, label: Option<Label>) -> Result<Vec<ProcessInfo>> {
        let handle = ctx.data::<EngineHandle>()?;
        let processes = &handle.snapshot().state;
        let mut processes: Vec<ProcessInfo> = match label {
            Some(label) => processes.iter().filter(|info| info.label == label).cloned().collect(),
            None => processes.clone(),
        };
        if let Some(source) = live_source(ctx) {
            for info in &mut processes {
                source.apply_live(info).await;
            }
        }
        Ok(processes)
    }

    /// The process with `id` - `null` when it does not exist. The
    /// returned `Process` object carries typed `io.smearor.*` contract
    /// fields (`colorScheme`, `fill`, `rotation`, ...) merged from the
    /// child's live interfaces over the recorded desired state.
    async fn process(&self, ctx: &Context<'_>, id: ProcessId) -> Result<Option<ProcessInfo>> {
        let handle = ctx.data::<EngineHandle>()?;
        let mut info = handle.snapshot().state.iter().find(|info| info.id == id).cloned();
        if let (Some(source), Some(info)) = (live_source(ctx), info.as_mut()) {
            source.apply_live(info).await;
        }
        Ok(info)
    }

    /// Commands the daemon's `security.allowed_commands` allowlist
    /// permits for `startProcess` - enforced only under
    /// `remote_mutation = "allowlist"`. Clients (e.g. the GTK
    /// start dialog) surface this as the list of daemon-known
    /// commands; empty when the allowlist policy is not active.
    async fn allowed_commands(&self, ctx: &Context<'_>) -> Result<Vec<String>> {
        let auth = ctx.data::<InterfaceAuth>()?;
        let mut commands: Vec<String> = auth.allowed_commands.iter().cloned().collect();
        commands.sort();
        Ok(commands)
    }

    /// Desktop applications installed on the daemon's host - the XDG
    /// `Type=Application` `.desktop` entries, scanned per request.
    /// Remote clients use this to offer real programs for
    /// `startProcess` (local `.desktop` scans would list the wrong
    /// machine's applications on a remote endpoint).
    async fn applications(&self) -> Result<Vec<DesktopApplication>> {
        Ok(process_manager_applications::scan())
    }

    /// Contract profiles stored for `application` (the managed app's
    /// label) - named snapshots of the four writable `io.smearor.*`
    /// config sections, decodable as `ContractProfile`.
    async fn contract_profiles(&self, ctx: &Context<'_>, application: ApplicationKey) -> Result<Vec<Json<ContractProfile>>> {
        let CommandReply { command, reply } = ControlCommand::list_contract_profiles(application);
        let profiles = dispatch(ctx, command, reply).await?;
        Ok(profiles.into_iter().map(Json).collect())
    }

    /// The contract profile `<application>/<name>` - `null` when it
    /// does not exist.
    async fn contract_profile(&self, ctx: &Context<'_>, application: ApplicationKey, name: ProfileName) -> Result<Option<Json<ContractProfile>>> {
        let CommandReply { command, reply } = ControlCommand::get_contract_profile(application, name);
        dispatch(ctx, command, reply).await.map(|profile| profile.map(Json))
    }
}
