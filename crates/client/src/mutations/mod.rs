//! Mutation methods of [`crate::ProcessManagerClient`] - one module
//! per schema field.

pub(crate) mod restart_process;
pub(crate) mod send_signal;
pub(crate) mod shutdown;
pub(crate) mod start_process;
pub(crate) mod stop_process;
