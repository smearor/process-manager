//! Process management for Wayland compositors and desktop launchers.
//!
//! `process-manager-engine` provides a [`ProcessManager`] that spawns, tracks,
//! and terminates child processes with support for:
//!
//! - **Labels** - group processes and operate on them collectively ([`stop_label`], [`restart_label`])
//! - **Forked mode** - detach processes via `setsid()` while keeping them tracked
//! - **Reaper thread** - detect process exits without a thread-per-process blocking `wait()`
//! - **Graceful shutdown** - `SIGTERM` → `SIGKILL` escalation with configurable timeout
//! - **Wayland sockets** - automatically set `WAYLAND_DISPLAY` when a [`Socket`] is configured
//! - **Terminate-on-exit** - kill processes when the manager is dropped
//!
//! The domain types are re-exported from [`process_manager_model`] so
//! consumers only need this crate as a dependency.
//!
//! # Key types
//!
//! - [`ProcessManager`] - central handle for spawning, stopping, and inspecting processes
//! - [`ProcessConfig`] - builder-based configuration for each spawned process
//! - [`ProcessId`] - opaque identifier assigned by the manager
//! - [`ProcessInfo`] - lightweight snapshot of a running process (no `Child` handle)
//! - [`ProcessExitEvent`] - emitted by the reaper when a process exits
//! - [`KillSignal`] - `SIGTERM` or `SIGKILL` (used for termination config)
//! - [`Signal`] - broader signal enum for general process control (`SIGHUP`, `SIGUSR1`, `SIGSTOP`, etc.)
//! - [`StdioConfig`] - `Inherit`, `Null`, or `Piped` for stdin/stdout/stderr
//!
//! # Usage
//!
//! ```no_run
//! use process_manager_engine::{ProcessConfig, ProcessManager, StdioConfig};
//!
//! let manager = ProcessManager::new();
//!
//! let config = ProcessConfig::builder()
//!     .command("sleep".to_string())
//!     .args(vec!["10".to_string()])
//!     .stdout(StdioConfig::Null)
//!     .stderr(StdioConfig::Null)
//!     .build();
//!
//! let id = manager.start("worker", &config).unwrap();
//! assert_eq!(manager.is_running(id), Some(true));
//!
//! manager.stop(id).unwrap();
//! assert!(manager.is_empty());
//! ```
//!
//! [`stop_label`]: ProcessManager::stop_label
//! [`restart_label`]: ProcessManager::restart_label
//! [`Socket`]: process_manager_socket::Socket

pub mod manager;
pub mod process;
pub mod profile;
pub mod reaper;

pub use manager::ProcessManager;
pub use manager::ProcessManagerError;
pub use manager::StopManyError;
pub use process::Process;
pub use process::RestartState;
pub use process_manager_model::BackoffConfig;
pub use process_manager_model::DependencyRef;
pub use process_manager_model::DomainEvent;
pub use process_manager_model::EventKind;
pub use process_manager_model::ExitCode;
pub use process_manager_model::ExitSignal;
pub use process_manager_model::KillSignal;
pub use process_manager_model::Label;
pub use process_manager_model::ProcessConfig;
pub use process_manager_model::ProcessConfigError;
pub use process_manager_model::ProcessEventData;
pub use process_manager_model::ProcessExitEvent;
pub use process_manager_model::ProcessId;
pub use process_manager_model::ProcessInfo;
pub use process_manager_model::ProcessState;
pub use process_manager_model::RestartPolicy;
pub use process_manager_model::RestartTrigger;
pub use process_manager_model::Signal;
pub use process_manager_model::SpawnSequence;
pub use process_manager_model::SpawnedAt;
pub use process_manager_model::StartProcessArgs;
pub use process_manager_model::StdioConfig;
pub use process_manager_model::SupervisorStrategy;
pub use profile::ContractProfileStore;
pub use profile::ProfileStoreError;
