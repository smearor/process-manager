use clap::Command;
use clap_complete::Generator;
use clap_complete::generate;

/// Writes the completions for `generator` from `cmd` to stdout.
pub(crate) fn print_shell_completions<G: Generator>(generator: G, cmd: &mut Command) {
    generate(generator, cmd, cmd.get_name().to_string(), &mut std::io::stdout());
}
