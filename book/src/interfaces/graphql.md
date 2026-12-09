# GraphQL

The canonical typed wire surface. `crates/graphql/schema.graphql` is
checked into the repository and the client crate's `cynic` documents
verify against it at compile time — schema drift fails the build, not
the runtime.

## Endpoint

Bound via `interfaces.graphql_listen` / `--graphql-listen`
(default `127.0.0.1:7080`).

| Route | Purpose |
|-------|---------|
| `GET /` | GraphiQL IDE — explore the schema live |
| `POST /graphql` | queries and mutations (`Authorization: Bearer`) |
| `GET /graphql` | WebSocket subscriptions (`graphql-transport-ws`, `authToken` in `connection_init`) |

## Shape

- **Queries** read the watch-published `EngineSnapshot`: `processes`,
  `process(id: ProcessId, label: Label)` (exactly one selector),
  `rotation(id: ProcessId)` (the managed rotation, `null` when unset),
  and `allowedCommands`. `applications` scans the daemon host's XDG
  `Type=Application` `.desktop` entries per request — spawnable
  `name`/`command`/`args`/`icon` records for `startProcess` plus the
  `genericName`/`comment`/`keywords`/`categories` search metadata and
  the canonical `path` — remote clients offer the right machine's
  programs instead of scanning locally.
- **Mutations** dispatch `ControlCommand`s: `startProcess(label,
  input: ProcessConfigInput)`, `startApplication(label, desktopFile,
  input: ApplicationConfigInput)`, `stopProcess(id | label) →
  Boolean`, `restartProcess(id | label) → [ProcessId!]`,
  `sendSignal(signal, id | label)`, `setRotation(rotation, id |
  label)`/`reportRotation` (same selector, last-writer-wins),
  `shutdown`. The `id`/`label` arguments are the selector — a label
  can match several processes.
- **Subscription** `processEvents(kinds, label)` streams
  `ProcessEvent` objects over `graphql-transport-ws` — `LAGGED`
  arrives as a synthetic `EventKind` with `skipped` set and `data`
  null after broadcast drops ([Events](../events.md)).

`ProcessConfigInput` is a dedicated `InputObject` on the server side
that converts through `StartProcessArgs` — both keep every field
optional so omitted inputs fall back to the `ProcessConfig` builder
defaults; `namespace` composes the registered label as
`"<namespace>:<label>"`, `rotation`/`rotationArg` carry the managed
view orientation. `startApplication` takes `ApplicationConfigInput`
(the same surface minus `command`/base `args`, plus `wrapper:
CommandWrapperInput`) — the daemon resolves the `.desktop` entry's
argv itself. `Process.config` is `#[graphql(skip)]`'d on the model and
served as serialized `JSON` via a `ComplexObject` resolver — the
query layer returns the model type without a hand-maintained
projection.

## Conventions

- camelCase operation and field names; enum values are
  `SCREAMING_SNAKE_CASE` (`ProcessState::RUNNING`,
  `Signal::SIGUSR_1`, `EventKind::LAGGED`).
- The serde shape of `ProcessInfo`/`ProcessEventData`/`StartProcessArgs`
  *is* the wire shape — no response DTOs.
- Errors carry `extensions.code` (`PROCESS_MANAGER_ERROR`, `FORBIDDEN`,
  …) plus the message.
- `spawnedAt`/`restartCount` are `Option`/default-tolerant so older
  daemons' payloads still decode client-side.

## The typed client

`process-manager-client` wraps this surface end to end — cynic
documents, rustls HTTP, a `graphql-transport-ws` socket on
`tokio-tungstenite` with reconnecting subscriptions
([Client Library](../clients/library.md)).
