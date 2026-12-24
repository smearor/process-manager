//! Process-control tools - `list_processes`, `start_process`,
//! `stop_process`, `restart_process`, `send_signal`, `stop_label`,
//! `restart_label`. Mutating tools check `security.remote_mutation` via
//! the shared [`InterfaceAuth`] policy.

use crate::server::ProcessManagerMcp;
use crate::server::helpers::json_pretty;
use crate::tool_args::LabelArgs;
use crate::tool_args::ProcessIdArgs;
use crate::tool_args::SendSignalArgs;
use crate::tool_args::SetRotationArgs;
use crate::tool_args::SetRotationLabelArgs;
use crate::tool_args::StartApplicationToolArgs;
use crate::tool_args::StartToolArgs;
use process_manager_model::Label;
use process_manager_runtime::ControlCommand;
use process_manager_runtime::PolicyError;
use process_manager_runtime::ReplyReceiver;
use rmcp::ErrorData;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::model::ContentBlock;
use rmcp::tool;
use rmcp::tool_router;
use std::fmt::Display;

/// Process query and control tools.
#[tool_router(router = process_router, vis = "pub(crate)")]
impl ProcessManagerMcp {
    /// All managed processes with their current state and configuration.
    #[tool(description = "List all processes managed by the daemon, with state, pid, label and spawn configuration.")]
    async fn list_processes(&self) -> Result<CallToolResult, ErrorData> {
        let snapshot = self.handle.snapshot();
        Ok(CallToolResult::success(vec![ContentBlock::text(json_pretty(&snapshot.state)?)]))
    }

    /// Spawns a process under `label` and returns its `ProcessId`. Under
    /// `security.remote_mutation = "allowlist"`, `config.command` must be
    /// declared in `security.allowed_commands`.
    #[tool(description = "Spawn a process under a label. config.command is required; other fields keep engine defaults.")]
    async fn start_process(&self, Parameters(args): Parameters<StartToolArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        self.auth.check_command_allowed(&args.config.command).map_err(policy_error)?;
        let label = Label::scoped(args.config.namespace.as_ref(), args.label.as_str());
        let (command, reply) = ControlCommand::start(label, args.config.into());
        match self.dispatch(command, reply).await? {
            Ok(id) => Ok(CallToolResult::success(vec![ContentBlock::text(format!("process started with id {}", id.raw()))])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Resolves a `.desktop` entry (path, desktop-file id or display
    /// name) on the daemon's host and spawns it under `label` - the entry
    /// supplies `command`/base `args`; `config` carries the same optional
    /// overrides as `start_process` (incl. `rotation`).
    #[tool(description = "Launch a desktop application by .desktop path, id or display name (resolved on the daemon's host).")]
    async fn start_application(&self, Parameters(args): Parameters<StartApplicationToolArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let Some(application) = process_manager_applications::find(&args.desktop_file) else {
            return Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                "unknown or unlaunchable desktop application: {}",
                args.desktop_file
            ))]));
        };
        self.auth.check_command_allowed(&application.command).map_err(policy_error)?;
        if let Some(wrapper) = &args.config.wrapper {
            self.auth.check_command_allowed(&wrapper.command).map_err(policy_error)?;
        }
        let label = Label::scoped(args.config.namespace.as_ref(), args.label.as_str());
        let (command, reply) = ControlCommand::start(label, args.config.into_start_args(application.command, application.args).into());
        match self.dispatch(command, reply).await? {
            Ok(id) => Ok(CallToolResult::success(vec![ContentBlock::text(format!("application started with id {}", id.raw()))])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Stops the process `id` - signals, waits, escalates to `SIGKILL`.
    #[tool(description = "Stop a managed process by id (graceful signal, escalation to SIGKILL).")]
    async fn stop_process(&self, Parameters(args): Parameters<ProcessIdArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let (command, reply) = ControlCommand::stop(args.id);
        match self.dispatch(command, reply).await? {
            Ok(()) => Ok(CallToolResult::success(vec![ContentBlock::text("process stopped")])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Restarts the process `id`, returning the new `ProcessId`.
    #[tool(description = "Restart a managed process by id and return the new process id.")]
    async fn restart_process(&self, Parameters(args): Parameters<ProcessIdArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let (command, reply) = ControlCommand::restart(args.id);
        match self.dispatch(command, reply).await? {
            Ok(id) => Ok(CallToolResult::success(vec![ContentBlock::text(format!("process restarted with id {}", id.raw()))])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// The current view orientation of process `id` in degrees -
    /// `null` when the process has no rotation or does not exist.
    #[tool(description = "Get the view orientation of a managed process in degrees.")]
    async fn get_rotation(&self, Parameters(args): Parameters<ProcessIdArgs>) -> Result<CallToolResult, ErrorData> {
        let rotation = self
            .handle
            .snapshot()
            .state
            .iter()
            .find(|info| info.id == args.id)
            .and_then(|info| info.rotation);
        Ok(CallToolResult::success(vec![ContentBlock::text(
            rotation.map(|rotation| rotation.degrees().to_string()).unwrap_or_else(|| "null".to_string()),
        )]))
    }

    /// Sets the view orientation of process `id` - emits a
    /// `RotationChanged` domain event; the value carries into the next
    /// incarnation via the `IO_SMEAROR_ROTATION_ROTATION` env on restart.
    #[tool(description = "Set the view orientation of a managed process (tabletop rotation, snapped or free).")]
    async fn set_rotation(&self, Parameters(args): Parameters<SetRotationArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let (command, reply) = ControlCommand::set_rotation(args.id, args.rotation);
        match self.dispatch(command, reply).await? {
            Ok(()) => Ok(CallToolResult::success(vec![ContentBlock::text("rotation set")])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// A process reports its own view orientation - e.g. a wrapper
    /// whose user rotated the window by gesture. Same engine operation
    /// as `set_rotation`, but expresses actual state instead of a
    /// requested target: the daemon learns the real orientation.
    #[tool(description = "Report a process's own view orientation (actual state, e.g. after a user rotation gesture).")]
    async fn report_rotation(&self, Parameters(args): Parameters<SetRotationArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let (command, reply) = ControlCommand::set_rotation(args.id, args.rotation);
        match self.dispatch(command, reply).await? {
            Ok(()) => Ok(CallToolResult::success(vec![ContentBlock::text("rotation reported")])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Sets the view orientation of every process under `label`,
    /// returning the affected `ProcessId`s.
    #[tool(description = "Set the view orientation of all processes registered under a label.")]
    async fn set_rotation_label(&self, Parameters(args): Parameters<SetRotationLabelArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let (command, reply) = ControlCommand::set_rotation_label(args.label, args.rotation);
        match self.dispatch(command, reply).await? {
            Ok(ids) => Ok(CallToolResult::success(vec![ContentBlock::text(format!(
                "rotation set on process ids {}",
                ids.iter().map(|id| id.raw().to_string()).collect::<Vec<_>>().join(", ")
            ))])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Delivers `signal` (variant name, e.g. `"SIGUSR_1"`) to the process
    /// `id`; emits a `SignalSent` domain event.
    #[tool(description = "Deliver a Unix signal to a managed process by id.")]
    async fn send_signal(&self, Parameters(args): Parameters<SendSignalArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let (command, reply) = ControlCommand::send_signal(args.id, args.signal);
        match self.dispatch(command, reply).await? {
            Ok(()) => Ok(CallToolResult::success(vec![ContentBlock::text("signal delivered")])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Stops every process under `label`.
    #[tool(description = "Stop all processes registered under a label.")]
    async fn stop_label(&self, Parameters(args): Parameters<LabelArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let (command, reply) = ControlCommand::stop_label(args.label);
        match self.dispatch(command, reply).await? {
            Ok(()) => Ok(CallToolResult::success(vec![ContentBlock::text("processes stopped")])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Restarts every process under `label`, returning the new
    /// `ProcessId`s.
    #[tool(description = "Restart all processes registered under a label and return the new process ids.")]
    async fn restart_label(&self, Parameters(args): Parameters<LabelArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let (command, reply) = ControlCommand::restart_label(args.label);
        match self.dispatch(command, reply).await? {
            Ok(ids) => Ok(CallToolResult::success(vec![ContentBlock::text(format!(
                "processes restarted with ids {}",
                ids.iter().map(|id| id.raw().to_string()).collect::<Vec<_>>().join(", ")
            ))])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }
}

/// Maps the shared mutation policy onto a protocol-level error.
fn policy_error(error: PolicyError) -> ErrorData {
    ErrorData::internal_error(error.to_string(), None)
}

impl ProcessManagerMcp {
    /// Rejects mutations under `security.remote_mutation = "off"`.
    fn check_policy(&self) -> Result<(), ErrorData> {
        self.auth.check_mutation().map_err(policy_error)
    }

    /// Sends `command` to the engine runtime and resolves its reply.
    /// Infra failures (closed channel, dropped reply) are protocol
    /// errors; domain rejections surface as tool error content.
    async fn dispatch<T, E: Display>(&self, command: ControlCommand, reply: ReplyReceiver<T, E>) -> Result<Result<T, String>, ErrorData> {
        self.handle
            .send_command(command)
            .await
            .map_err(|_| ErrorData::internal_error("engine runtime is not running", None))?;
        let result = reply.await.map_err(|_| ErrorData::internal_error("engine dropped the command reply", None))?;
        Ok(result.map_err(|error| error.to_string()))
    }
}
