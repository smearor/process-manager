# Debian Package

`process-managerd` and `process-manager-gtk` ship as two `.deb`
packages built with [`cargo-deb`](https://crates.io/crates/cargo-deb).
The metadata lives in `[package.metadata.deb]` sections of the crate
`Cargo.toml`s — no separate `debian/` directory.

## Building

```bash
cargo deb -p process-managerd     # → target/debian/process-managerd_<ver>_amd64.deb
cargo deb -p process-manager-gtk  # → target/debian/process-manager-gtk_<ver>_amd64.deb
```

`cargo deb` builds the `release` profile (LTO + strip per workspace
profile) and packs the binary plus the declared `assets`.

## `process-managerd` package

| Path | Content |
|------|---------|
| `/usr/bin/process-managerd` | the daemon binary |
| `/usr/lib/systemd/user/process-managerd.service` | the packaged user unit (`ExecStart=/usr/bin/process-managerd`) |
| `/usr/lib/systemd/user-preset/50-process-managerd.preset` | `enable process-managerd.service` |
| `postinst` / `postrm` | `systemctl --global enable`/`disable` — enables the unit for **all** users under `graphical-session.target` |

`Depends` resolves to `libc6` only — the daemon is a mostly-static
Rust binary.

## `process-manager-gtk` package

| Path | Content |
|------|---------|
| `/usr/bin/process-manager-gtk` | the binary |
| `/usr/share/applications/process-manager-gtk.desktop` | launcher entry (validated, `System;Monitor` category) |

`depends = "$auto"` resolves the linked libraries:
`libgtk-4-1`, `libadwaita-1-0`, `libglib2.0-0`, `libc6`.

## Session integration

The packaged unit uses `WantedBy=graphical-session.target` +
`PartOf=` — the daemon starts with any session that activates that
target (GNOME/KDE natively, wlroots compositors via `uwsm` or a manual
`Requires=` pull like the smearor target's swipe-launcher unit) and
stops with it (graceful `stop_all`, no orphan children). See
[systemd](systemd.md) for the unit itself.

## Installing

```bash
sudo dpkg -i process-managerd_0.1.0-1_amd64.deb \
             process-manager-gtk_0.1.0-1_amd64.deb
systemctl --user start process-managerd   # start now, or relog
```
