use crate::args::Cli;
use crate::completions::InstallShellCompletionError;
use crate::completions::ShellCompletionsAction;
use crate::completions::install::install_shell_completions;
use crate::completions::print::print_shell_completions;
use clap::CommandFactory;

/// Executes `shell-completions` locally - no daemon connection, no
/// async runtime needed.
pub(crate) fn run(action: &ShellCompletionsAction) -> Result<(), InstallShellCompletionError> {
    let mut cmd = Cli::command();
    match action {
        ShellCompletionsAction::Print(argument) => {
            print_shell_completions(argument.shell, &mut cmd);
            Ok(())
        }
        ShellCompletionsAction::Install(argument) => install_shell_completions(argument.shell, argument.shell, &mut cmd),
    }
}
