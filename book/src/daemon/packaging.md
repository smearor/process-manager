# Debian Package

`process-managerd`, `process-manager-cli` and `process-manager-gtk`
ship as three `.deb` packages built with
[`cargo-deb`](https://crates.io/crates/cargo-deb). The metadata lives
in `[package.metadata.deb]` sections of the crate `Cargo.toml`s —
no separate `debian/` directory.

## Building

```bash
cargo deb -p process-managerd     # → target/debian/process-managerd_<ver>_amd64.deb
cargo deb -p process-manager-gtk  # → target/debian/process-manager-gtk_<ver>_amd64.deb
cargo deb -p process-manager-cli  # → target/debian/process-manager-cli_<ver>_amd64.deb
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

## `process-manager-cli` package

| Path | Content |
|------|---------|
| `/usr/bin/process-manager-cli` | the remote control CLI |
| `/usr/share/bash-completion/completions/process-manager-cli` | bash completion |
| `/usr/share/zsh/functions/Completion/Base/_process-manager-cli` | zsh completion |
| `/usr/share/fish/vendor_completions.d/process-manager-cli.fish` | fish completion |

No maintainer scripts, no unit - a plain client tool. `depends =
"$auto"` resolves to just `libc6` (the GraphQL client uses rustls, so
no system TLS library is linked). Install it on any host that should
drive a reachable daemon; the endpoint defaults to
`http://127.0.0.1:7080/graphql`
(`--endpoint`/`PROCESS_MANAGER_ENDPOINT`).

The shell completions are checked in under `crates/cli/debian/` and
produced by the binary itself (`process-manager-cli
shell-completions print <SHELL>`), so they always match the clap
command tree. Regenerate them before building the package:

```bash
tools/update-debian-package.sh    # release build + regenerate completions
cargo deb -p process-manager-cli  # bundle
```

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
             process-manager-gtk_0.1.0-1_amd64.deb \
             process-manager-cli_0.1.0-1_amd64.deb
systemctl --user start process-managerd   # start now, or relog
```
