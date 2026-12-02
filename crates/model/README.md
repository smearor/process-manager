# process-manager-model

Domain model for the process-manager workspace.

Serializable configuration and state types shared by the engine, the
daemon interfaces and the client crates:

- `ProcessConfig` — builder-based process configuration
- `ProcessState` / `ProcessId` / `ProcessInfo` / `ProcessExitEvent` — lifecycle types
- `Label`, `RestartPolicy`, `RestartTrigger`, `SupervisorStrategy`,
  `StdioConfig`, `KillSignal`, `Signal`, `DependencyRef`, `BackoffConfig`

Interface integrations (GraphQL, cynic, D-Bus, MCP) are feature-gated:

- `async-graphql`
- `cynic`
- `mcp`
- `zbus`
