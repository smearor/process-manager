use async_graphql::Context;
use async_graphql::Object;
use async_graphql::Result;
use process_manager_model::DesktopApplication;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::ProcessInfo;
use process_manager_runtime::EngineHandle;
use process_manager_runtime::InterfaceAuth;

/// Read access to the managed process state.
pub struct QueryRoot;

#[Object]
impl QueryRoot {
    /// All managed processes with their current state; `label` filters
    /// to the processes registered under that label.
    async fn processes(&self, ctx: &Context<'_>, label: Option<Label>) -> Result<Vec<ProcessInfo>> {
        let handle = ctx.data::<EngineHandle>()?;
        let processes = &handle.snapshot().state;
        Ok(match label {
            Some(label) => processes.iter().filter(|info| info.label == label).cloned().collect(),
            None => processes.clone(),
        })
    }

    /// The process with `id` - `null` when it does not exist. The
    /// returned `Process` object carries typed `io.smearor.*` contract
    /// fields (`colorScheme`, `fill`, `rotation`, ...).
    async fn process(&self, ctx: &Context<'_>, id: ProcessId) -> Result<Option<ProcessInfo>> {
        let handle = ctx.data::<EngineHandle>()?;
        Ok(handle.snapshot().state.iter().find(|info| info.id == id).cloned())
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
