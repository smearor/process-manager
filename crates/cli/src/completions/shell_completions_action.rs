use crate::completions::shell_argument::ShellArgument;
use clap::Subcommand;

/// `shell-completions <ACTION> <SHELL>` - print or install the
/// generated completion script.
#[derive(Debug, Subcommand)]
pub(crate) enum ShellCompletionsAction {
    /// Writes the completion script to stdout.
    Print(ShellArgument),
    /// Writes the completion script to the shell's conventional
    /// location (bash/zsh: system dir, fish: XDG config).
    Install(ShellArgument),
}
