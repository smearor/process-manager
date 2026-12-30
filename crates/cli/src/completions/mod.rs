//! Shell completion generation for `process-manager-cli` -
//! `clap_complete` produces the files from the clap command tree;
//! `print` writes them to stdout, `install` drops them into the
//! shell's completion dirs.

mod error;
mod install;
mod print;
mod run;
mod shell_argument;
mod shell_completions_action;

pub(crate) use error::InstallShellCompletionError;
pub(crate) use run::run;
pub(crate) use shell_completions_action::ShellCompletionsAction;
