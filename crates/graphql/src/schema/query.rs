use async_graphql::Context;
use async_graphql::Object;
use async_graphql::Result;
use process_manager_model::DesktopApplication;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::ProcessInfo;
use process_manager_model::Rotation;
use process_manager_runtime::EngineHandle;
use process_manager_runtime::InterfaceAuth;

use crate::GraphqlError;

/// Read access to the managed process state.
pub struct QueryRoot;

#[Object]
impl QueryRoot {
    /// All managed processes with their current state.
    async fn processes(&self, ctx: &Context<'_>) -> Result<Vec<ProcessInfo>> {
        let handle = ctx.data::<EngineHandle>()?;
        Ok(handle.snapshot().state.clone())
    }

    /// Processes matching `id` or `label` - exactly one selector is
    /// required; a label can match several processes.
    async fn process(&self, ctx: &Context<'_>, id: Option<ProcessId>, label: Option<Label>) -> Result<Vec<ProcessInfo>> {
        let handle = ctx.data::<EngineHandle>()?;
        let processes = &handle.snapshot().state;
        match (id, label) {
            (Some(id), None) => Ok(processes.iter().filter(|info| info.id == id).cloned().collect()),
            (None, Some(label)) => Ok(processes.iter().filter(|info| info.label == label).cloned().collect()),
            _ => Err(GraphqlError::SelectorRequired.into_error()),
        }
    }

    /// The current view orientation of process `id` - `null` when the
    /// process has no rotation or does not exist.
    async fn rotation(&self, ctx: &Context<'_>, id: ProcessId) -> Result<Option<Rotation>> {
        let handle = ctx.data::<EngineHandle>()?;
        Ok(handle.snapshot().state.iter().find(|info| info.id == id).and_then(|info| info.rotation))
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
}
