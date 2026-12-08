//! `schemars`-driven tool argument types - the MCP input schemas derive
//! from these.

mod label_args;
mod process_id_args;
mod rotation_args;
mod send_signal_args;
mod start_application_args;
mod start_process_args;

pub use label_args::LabelArgs;
pub use process_id_args::ProcessIdArgs;
pub use rotation_args::SetRotationArgs;
pub use rotation_args::SetRotationLabelArgs;
pub use send_signal_args::SendSignalArgs;
pub use start_application_args::StartApplicationToolArgs;
pub use start_process_args::StartToolArgs;
