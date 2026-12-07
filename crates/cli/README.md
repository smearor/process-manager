# process-manager-cli

[![Rust Edition](https://img.shields.io/badge/rust-2024-f5b700.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-89fc00.svg)](LICENSE.md)

Scriptable command-line client for the process-manager daemon — every
GraphQL operation as a subcommand, on `process-manager-client`.

## Usage

```sh
process-manager-cli list                                  # process table
process-manager-cli start --label web -- cargo dev        # spawn, prints the id
process-manager-cli show 1                                # details
process-manager-cli events --kind spawned --kind stopped  # follow events
process-manager-cli signal SIGUSR_1 1                     # send signal
process-manager-cli restart 1                             # respawn
process-manager-cli stop --label web                      # stop a group
process-manager-cli shutdown                              # stop the daemon
```

- Selectors: positional `id` or `--label` (one-of).
- `--json` emits the model's camelCase serde shape (`events` → NDJSON).
- Endpoint: `--endpoint` > `PROCESS_MANAGER_ENDPOINT` >
  `client.toml` > `http://127.0.0.1:7080/graphql`; token from the
  daemon's runtime-dir file.

## License

MIT
