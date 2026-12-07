# systemd

`process-managerd` ships a systemd **user** unit — the daemon lives in
the session, not the system manager.

## Install

```bash
process-managerd service install --now
```

writes the unit to `~/.config/systemd/user/process-managerd.service`
(`ExecStart` resolved to the running binary), enables it for
`graphical-session.target` and — with `--now` — starts it right away.
`service uninstall` disables and removes it.

## The unit

```ini
[Unit]
Description=smearor process manager daemon
PartOf=graphical-session.target
After=graphical-session.target

[Service]
Type=notify
NotifyAccess=main
WatchdogSec=30s
TimeoutStopSec=15s
ExecStart=%h/.cargo/bin/process-managerd
Restart=on-failure
RestartSec=1

[Install]
WantedBy=graphical-session.target
```

- **`Type=notify`**: the daemon calls `sd_notify READY=1` once its
  interfaces are bound — `systemctl start` waits for readiness.
- **`WatchdogSec=30s`**: the engine loop feeds the watchdog at half the
  interval; a stalled loop restarts the daemon.
- **`TimeoutStopSec=15s`**: budget for the graceful
  SIGTERM→SIGKILL-escalation shutdown path.
- **`PartOf=graphical-session.target`**: the daemon dies with the
  session — which also terminates managed processes that kept the
  `terminate_on_exit` default.

## Inspecting

```bash
systemctl --user status process-managerd
journalctl --user -u process-managerd -f
```
