use clap_complete::Shell;

/// The `<SHELL>` positional shared by `print` and `install`.
#[derive(Debug, clap::Args)]
pub(crate) struct ShellArgument {
    /// The shell to generate completions for.
    #[arg(value_enum)]
    pub(crate) shell: Shell,
}
