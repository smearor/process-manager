# Domain Model

`process-manager-model` is the vocabulary every side shares — daemon,
interfaces and clients all serialize the same types. The serde shape
*is* the GraphQL wire shape: responses decode directly into model
types, no DTO layer.

## Core types

| Type | Shape | Purpose |
|------|-------|---------|
| `ProcessId` | newtype `u64` | the manager-assigned id (stable across restarts of the same entry) |
| `Label` | newtype `String`, transparent | process grouping for label-addressed operations |
| `Namespace` | validated newtype `String`, transparent | label namespace - interfaces compose `"<namespace>:<label>"`, isolating a consumer's process groups; `Empty` and `:` are rejected at deserialization |
| `Rotation` | `smearor-commons-geometry` enum | managed view orientation: `QuarterTurn`/`SixthTurn`/`EighthTurn` (snapped) or `Free(RotationRad)`; `from_degrees` re-quantizes wire values |
| `ProcessInfo` | `SimpleObject` + serde | the snapshot row: `id`, `pid`, `programName`, `label`, `state`, `terminateOnExit`, `spawnSequence`, `spawnedAt`, `restartCount`, `rotation`, `config` |
| `ProcessState` | enum | `STARTING` / `RUNNING` / `STOPPING` / `STOPPED` / `CRASHED` / `RESTARTING` / `WAITING` / `KILLED` / `FAILED` |
| `ProcessConfig` | builder | the engine's full spawn config (command, args, env, working_dir, shell, forked, terminate_on_exit, kill_signal, terminate_timeout, restart, stdio, socket, dependencies, strategies) |
| `StartProcessArgs` | serializable subset | the remote-spawn shape — every `Option` left `None` keeps the `ProcessConfig` builder default |
| `StartApplicationArgs` | `StartProcessArgs` minus `command`/base `args` | `StartApplication` input — the `.desktop` entry supplies the argv, client `args` append |
| `CommandWrapper` | `{command, args}` | argv prefix wrapped around the entry argv — `wrapper.command <wrapper.args> <entry.command> <entry.args> <client args>` |
| `DesktopApplication` | serde | a launchable `.desktop` record: `id` (file stem), `path`, `name`, `command`, `args`, `icon` plus the `genericName`/`comment`/`keywords`/`categories` search metadata — spawn-ready, field codes already resolved |
| `Signal` / `KillSignal` | enum, wire names | `SIGTERM`…`SIGUSR_2` for `sendSignal`; `SIGTERM`/`SIGKILL` for termination config |
| `StdioConfig` | enum | `INHERIT` / `NULL` / `PIPED` |
| `SpawnSequence` | newtype `u64` | increments per respawn — orders spawn attempts |
| `SpawnedAt` | newtype `u64` (epoch ms) | spawn timestamp of the current attempt; `None` while a dependency-wait placeholder exists |
| `ExitCode` / `ExitSignal` | newtype | wait status of the last exit |

## Events

| Type | Purpose |
|------|---------|
| `DomainEvent` | enum - most variants wrap `ProcessEventData`; `RotationChanged` additionally carries the new `rotation` |
| `EventKind` | `SPAWNED` / `RUNNING` / `STOPPED` / `CRASHED` / `RESTARTED` / `EXITED` / `DEPENDENCY_WAITING` / `DEPENDENCY_TIMEOUT` / `SIGNAL_SENT` / `ROTATION_CHANGED` / `HEALTH_CHECK_FAILED` / `LAGGED` |
| `ProcessEventData` | the carried fields: `id`, `pid`, `label`, `programName`, `state`, `exitCode`/`exitSignal`, `restartCount`, … |

`EventKind::Lagged` is synthetic — emitted by interfaces when the
broadcast receiver drops events ([Events](events.md)).

## Wire-binding features

The model keeps the crates pure — each binding lives behind a feature
named after its dependency:

| Feature | Derives |
|---------|---------|
| `async-graphql` | `Enum` on the enums, `scalar!` on the newtypes, `SimpleObject`/`ComplexObject` on `ProcessInfo`/`ProcessEventData` |
| `cynic` | `schema` module (`use_schema!` against `crates/graphql/schema.graphql`), `impl_scalar!` for the newtypes, manual `Enum`/`Variable` impls |
| `zbus` | `zbus::Type` impls for the D-Bus-carried types (`option-as-array`) |
| `mcp` | `schemars::JsonSchema` on tool-arg types (`StartProcessArgs`, `StartApplicationArgs`, `CommandWrapper`, `ProcessId`, `Label`, `Namespace`, `Rotation`, `Signal`, `KillSignal`, `StdioConfig`) |

Serde names match the GraphQL `SCREAMING_SNAKE_CASE` vocabulary
(`Signal::Sigterm` ⇄ `"SIGTERM"`, `EventKind::Lagged` ⇄ `"LAGGED"`),
and struct fields are `camelCase` (`restartCount`, `terminateOnExit`) —
one shape serves GraphQL, client JSON, MCP payloads and D-Bus's JSON
strings alike.
