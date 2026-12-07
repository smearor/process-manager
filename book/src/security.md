# Security

The process manager can spawn arbitrary commands — its interfaces are
a privilege boundary by definition.

## Threat model

The daemon scopes to **same-user processes in the same session**.
Same-user processes can't be told apart cryptographically — the real
boundary is not *which* process, but *which sandbox*:

- other user accounts — can't read `$XDG_RUNTIME_DIR` (0700) and the
  session bus isn't theirs;
- sandboxed apps (e.g. Flatpak) with network but no filesystem access
  to the token file — stopped by the bearer requirement;
- honest mistakes — `remote_mutation = "off"` makes the surfaces
  read-only.

It does **not** protect against same-user unsandboxed processes —
those already share the whole trust domain.

## Interfaces & auth

| Surface | Boundary | Auth |
|---------|----------|------|
| GraphQL HTTP/WS | loopback by default | `Authorization: Bearer` / `connection_init` `authToken` |
| MCP streamable HTTP | loopback by default | `Authorization: Bearer` |
| MCP stdio | the host spawned the daemon | none needed |
| D-Bus | session bus = same-UID | none needed |

The token is a 256-bit ephemeral value generated per daemon start and
written to `$XDG_RUNTIME_DIR/process-manager/auth.token` (mode `0600`,
tmpfs, wiped at logout). `security.auth.enabled = false` disables the
check for trusted-only environments.

Binding to `0.0.0.0` exposes a surface to the network — it stays
protected by the token and `remote_mutation`, but loopback is the
intended default.

## Mutation policy (`security.remote_mutation`)

| Value | Effect |
|-------|--------|
| `off` | every mutation rejected with `FORBIDDEN` — read-only daemon |
| `token` (default) | any authenticated caller may mutate |
| `allowlist` | `startProcess` additionally requires `config.command` in `security.allowed_commands` |

Applied by `InterfaceAuth` in `process-manager-runtime` — GraphQL and
MCP-HTTP/stdio share it; D-Bus does not (session-bus scope, see
[D-Bus](interfaces/dbus.md)).

## Hardening notes

- `limits.max_processes` caps uncontrolled spawning.
- The token file is the single credential — don't copy it outside
  `$XDG_RUNTIME_DIR`, don't commit it.
- A future option is a Unix socket
  (`$XDG_RUNTIME_DIR/process-manager/api.sock`) with `SO_PEERCRED`
  auditing instead of TCP.

---

{{#include ../../SECURITY.md}}
