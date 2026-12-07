# Runtime Hub

`process-manager-runtime` glues the engine to the interfaces. It owns
three channels — the `RuntimeHub` pattern from `smearor-commons-daemon`:

| Channel | Type | Direction | Content |
|---------|------|-----------|---------|
| events | `broadcast` | engine → subscribers | `DomainEvent` per lifecycle transition |
| snapshot | `watch` | engine → readers | `EngineSnapshot` (process list + `SnapshotRevision`) |
| commands | `mpsc` + `oneshot` | interfaces → engine | `ControlCommand` with typed replies |

## `EngineRuntime` / `EngineHandle`

`EngineRuntime::with_reaper(interval)` spawns the engine loop on its
own thread — snapshot publication, command dispatch and the reaper
poll all share the loop interval. `EngineHandle` is the cloneable
client side; every interface server and every test gets a handle:

```rust,ignore
let (runtime, handle) = EngineRuntime::with_reaper(Duration::from_millis(100))?;
let events = handle.subscribe();           // broadcast::Receiver<DomainEvent>
let snapshot = handle.snapshot();          // EngineSnapshot
let reply = handle.send_command(cmd);      // oneshot -> typed reply
```

`ControlCommand` covers the mutation surface: `Start`,
`Stop`/`StopLabel`, `Restart`/`RestartLabel`,
`SendSignal`/`SendSignalLabel`, `Shutdown` — each carrying the oneshot
that returns the typed result to its caller.

## `InterfaceAuth`

Both HTTP interfaces (GraphQL, MCP-HTTP) share the same credential
check — `InterfaceAuth` lives here so the policy logic is written once:

```rust,ignore
let auth = InterfaceAuth {
    token: auth_token,                       // Option<AuthToken>
    remote_mutation: config.security.remote_mutation,
    allowed_commands: config.security.allowed_commands,
};
auth.accepts_bearer(header);                 // transport-facing check
auth.check_mutation("startProcess", Some("firefox"))?; // policy gate
```

- `accepts_bearer` / `accepts_token` compare against the ephemeral
  `AuthToken` (constant-time, `None` = auth disabled → accept).
- `check_mutation` / `check_command_allowed` enforce
  `security.remote_mutation`: `off` rejects every mutation, `token`
  accepts, `allowlist` additionally requires the command in
  `security.allowed_commands`. Violations surface as `PolicyError` —
  GraphQL maps it to a `PROCESS_MANAGER_ERROR` extension.

## Remote shutdown

The daemon `main` races its signal wait against a shared
`Arc<Notify>`: any interface that dispatches `Shutdown` notifies it,
and the daemon walks the normal `stop_all` path — a remote shutdown
terminates the daemon, not just the engine runtime.
