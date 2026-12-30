use clap_complete::Shell;
use std::io;
use thiserror::Error;

/// The failure modes of `shell-completions install`.
#[derive(Debug, Error)]
pub(crate) enum InstallShellCompletionError {
    /// The shell has no known install location.
    #[error("installing completions for {0:?} is not supported - write `shell-completions print` output yourself")]
    UnsupportedShell(Shell),
    /// `XDG_CONFIG_HOME`/`HOME` is unset, so the fish location cannot
    /// be resolved.
    #[error("cannot resolve the fish completions dir - XDG_CONFIG_HOME and HOME are both unset")]
    NoConfigDir,
    /// The completions file could not be written.
    #[error(transparent)]
    Io(#[from] io::Error),
}
