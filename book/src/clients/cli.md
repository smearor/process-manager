# CLI

`process-manager-cli` is the scriptable client — every operation on
the daemon, one binary, GraphQL-only.

```bash
process-manager-cli [--endpoint http://host:7080/graphql] [--json] <command>
```

Endpoint resolution: `--endpoint` > `PROCESS_MANAGER_ENDPOINT` >
`client.toml` > localhost default. `--json` emits the model's
camelCase serde shape (`events` streams NDJSON) instead of tables.

## Commands

| Command | Maps to | Purpose |
|---------|---------|---------|
| `list` | `processes` | every managed process as a table (ID/PID/Label/Program/State/Uptime/Restarts) |
| `show <id \| --label>` | `process` | one process's fields + config JSON |
| `start [--label l] [--namespace ns] [--env K=V]... [--cwd d] [--shell] [--forked] [--terminate-on-exit] [--kill-signal s] [--terminate-timeout-ms n] [--restart] [--rotation deg] [--rotation-arg flag] [--stdin\|--stdout\|--stderr cfg] -- <command> [args...]` | `startProcess` | spawn — prints the bare id |
| `stop <id \| --label>` | `stopProcess`/`stopLabel` | terminate |
| `restart <id \| --label>` | `restartProcess`/`restartLabel` | respawn — prints the new id |
| `signal <SIGNAL> <id \| --label>` | `sendSignal`/`sendSignalLabel` | `SIGTERM` `SIGUSR_1` `signal-sent`… all parse case-insensitively |
| `events [--kind k] [--label l] [--json]` | `processEvents` | follow the live event stream, reconnecting |
| `shutdown` | `shutdown` | remote daemon shutdown |

Selectors are one-of positional `id` or `--label`; `start`'s label
defaults to the command's base name, and `--namespace` scopes it as
`"<ns>:<label>"`. `--rotation <deg>` makes orientation a managed
attribute (`IO_SMEAROR_ROTATION_ROTATION` env on spawn, survives
restarts); `--rotation-arg "--flag"` additionally appends the flag
and value to the child's argv.

## Exit codes

- `0` — success (`start` prints just the id for `id=$(...)`
  capture)
- `!= 0` — GraphQL `errors` (printed via `miette` including
  `extensions.code`) **or** a domain `false` result (`stop` on a
  dead process, empty restart)

## Typical workflows

```bash
# spawn + follow lifecycle
id=$(process-manager-cli start --label web -- cargo dev)
process-manager-cli events --kind spawned --kind stopped &
process-manager-cli show "$id" --json | jq '.[0].state'

# label-scoped control
process-manager-cli restart --label workers
process-manager-cli signal --label workers SIGHUP
```
