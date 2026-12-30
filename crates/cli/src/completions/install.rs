use crate::completions::InstallShellCompletionError;
use clap::Command;
use clap_complete::Generator;
use clap_complete::Shell;
use clap_complete::generate;
use smearor_commons_xdg::AppDirs;
use std::fs::create_dir_all;

/// Generates the completions for `generator` from `cmd` and installs
/// them at the shell's location: bash and zsh land in the shared
/// system dirs, fish in the user's XDG config dir.
pub(crate) fn install_shell_completions<G: Generator>(generator: G, shell: Shell, cmd: &mut Command) -> Result<(), InstallShellCompletionError> {
    let bin_name = cmd.get_name().to_string();
    let path = match shell {
        Shell::Fish => AppDirs::new("fish")
            .config_dir()
            .map(|dir| dir.join(format!("completions/{bin_name}.fish")))
            .ok_or(InstallShellCompletionError::NoConfigDir)?,
        Shell::Bash => format!("/usr/share/bash-completion/completions/{bin_name}").into(),
        Shell::Zsh => format!("/usr/share/zsh/functions/Completion/Base/_{bin_name}").into(),
        _ => {
            return Err(InstallShellCompletionError::UnsupportedShell(shell));
        }
    };
    if let Some(parent) = path.parent() {
        create_dir_all(parent).map_err(InstallShellCompletionError::Io)?;
    }
    eprintln!("Writing completions to {}", path.display());
    let mut buffer = Vec::with_capacity(512);
    generate(generator, cmd, &bin_name, &mut buffer);
    std::fs::write(path, buffer).map_err(InstallShellCompletionError::Io)?;
    Ok(())
}
