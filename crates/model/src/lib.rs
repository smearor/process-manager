//! Domain model for the process-manager workspace.
//!
//! `process-manager-model` contains the serializable domain types shared
//! by the engine, the daemon interfaces and the client crates:
//!
//! - **Configuration** - [`ProcessConfig`], [`StdioConfig`], [`RestartPolicy`],
//!   [`RestartTrigger`], [`SupervisorStrategy`], [`DependencyRef`], [`Label`]
//! - **Lifecycle** - [`ProcessState`], [`ProcessId`], [`ProcessInfo`],
//!   [`ProcessExitEvent`]
//! - **Events** - [`DomainEvent`], [`EventKind`], [`ProcessEventData`] -
//!   the wire format published on the runtime's broadcast channel
//! - **Signals** - [`KillSignal`], [`Signal`]
//!
//! The types are free of runtime behavior - process management lives in
//! `process-manager-engine`. Interface integrations for the daemon
//! (`async-graphql`, `cynic`, `mcp`, `zbus`) are feature-gated.

pub mod applications;
pub mod config;
#[cfg(feature = "cynic")]
mod cynic_schema;
#[cfg(feature = "zbus")]
pub mod dbus;
pub mod process;
pub mod profile;
pub mod signal;

pub use applications::DesktopApplication;
pub use config::BackoffConfig;
pub use config::CommandWrapper;
pub use config::DependencyRef;
pub use config::InstanceConfig;
pub use config::Label;
pub use config::Namespace;
pub use config::ProcessConfig;
pub use config::ProcessConfigError;
pub use config::RestartPolicy;
pub use config::RestartTrigger;
pub use config::StartApplicationArgs;
pub use config::StartProcessArgs;
pub use config::StdioConfig;
pub use config::SupervisorStrategy;
#[cfg(feature = "cynic")]
pub use cynic_schema::schema;
pub use process::BusName;
pub use process::ContractInstance;
pub use process::DomainEvent;
pub use process::EventKind;
pub use process::ExitCode;
pub use process::ExitSignal;
pub use process::InstanceId;
pub use process::ProcessEventData;
pub use process::ProcessExitEvent;
pub use process::ProcessId;
pub use process::ProcessInfo;
pub use process::ProcessMetrics;
pub use process::ProcessState;
pub use process::SmearorInterface;
pub use process::SpawnSequence;
pub use process::SpawnedAt;
pub use profile::ApplicationKey;
pub use profile::ContractProfile;
pub use profile::ContractProperty;
pub use profile::InvalidProfileKeyError;
pub use profile::ProfileName;
pub use profile::ProfileVersion;
pub use signal::KillSignal;
pub use signal::Signal;
