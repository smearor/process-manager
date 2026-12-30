#!/bin/bash
# Regenerates the generated files that ship in the process-manager-cli
# Debian package: shell completions for `process-manager-cli`,
# produced by the binary itself (`shell-completions print`). Run this
# before `cargo deb -p process-manager-cli` whenever the clap command
# tree changed.
set -e
cd "$(dirname "$0")/.."

cargo +stable build --release -p process-manager-cli
echo "Generate zsh completions"
target/release/process-manager-cli shell-completions print zsh > crates/cli/debian/usr/share/zsh/functions/Completion/Base/_process-manager-cli
echo "Generate bash completions"
target/release/process-manager-cli shell-completions print bash > crates/cli/debian/usr/share/bash-completion/completions/process-manager-cli
echo "Generate fish completions"
target/release/process-manager-cli shell-completions print fish > crates/cli/debian/usr/share/fish/vendor_completions.d/process-manager-cli.fish
