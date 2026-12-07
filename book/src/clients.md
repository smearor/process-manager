# Clients

Three consumers build on `process-manager-client`, which is the only
crate that knows the GraphQL wire format:

| Client | Form | Use |
|--------|------|-----|
| `process-manager-client` | library | the typed Rust API — embed it in your application |
| `process-manager-cli` | binary | the scriptable front-end: tables, JSON, follow-mode events |
| `process-manager-gtk` | binary | the Adwaita overview app: live list, actions, start dialog |

All three share the same endpoint resolution and token loading —
`--endpoint`/flag > `PROCESS_MANAGER_ENDPOINT` > `client.toml` >
`http://127.0.0.1:7080/graphql`, token from
`$XDG_RUNTIME_DIR/process-manager/auth.token`.

Details: [Client Library](clients/library.md) · [CLI](clients/cli.md)
· [GTK](clients/gtk.md).
