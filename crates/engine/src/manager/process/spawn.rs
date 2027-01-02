//! Spawn paths - `start`/`spawn_internal` building the `Command`, env
//! and `SpawnResult` for managed children.

use super::ProcessManager;
use crate::manager::ProcessManagerError;
use crate::manager::SpawnResult;
use crate::manager::all_deps_running;
use crate::manager::build_dependency_snapshot;
use crate::manager::detect_cycle;
use crate::manager::resolve_dependencies;
use crate::process::Process;
use crate::process::RestartState;
use process_manager_model::Label;
use process_manager_model::ProcessConfig;
use process_manager_model::ProcessConfigError;
use process_manager_model::ProcessId;
use process_manager_model::ProcessState;
use process_manager_model::SpawnSequence;
use process_manager_model::SpawnedAt;
use process_manager_model::StdioConfig;
use smearor_presentation_model::PresentationReport;
use smearor_rotation_model::RotationReport;
use smearor_theme_model::StyleReport;
use smearor_translucency_model::SurfaceReport;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Instant;
use tracing::debug;
use tracing::warn;

impl ProcessManager {
    /// Spawn a new child process with the given label and configuration.
    ///
    /// Returns the assigned `ProcessId`.
    /// If `config.forked` is `true`, `setsid()` is applied via `pre_exec`
    /// to detach from the controlling terminal. The process is still tracked
    /// in the `DashMap` (with its `Child` handle) for stop/reaper operations.
    ///
    /// If `config.depends_on` is non-empty and one or more dependencies are
    /// not yet `Running`, the process is inserted with `ProcessState::Waiting`
    /// and spawned asynchronously by the reaper once dependencies become
    /// `Running`. The `ProcessId` is assigned immediately and returned.
    pub fn start<L: Into<Label>>(&self, label: L, config: &ProcessConfig) -> Result<ProcessId, ProcessManagerError> {
        let label = label.into();
        ProcessConfigError::validate(config).map_err(ProcessManagerError::from)?;
        // Profile seed: `config.contract_profile` merges the stored
        // profile's `None`-field values into the spawn config before
        // anything else reads it.
        let config = &self.resolve_contract_profile(&label, config);
        let id = ProcessId::new(self.next_id.fetch_add(1, Ordering::Relaxed));

        // Cycle detection: build a snapshot of the dependency graph and check
        // for cycles before inserting anything into the DashMap.
        if !config.depends_on.is_empty() {
            let graph = build_dependency_snapshot(&self.processes, &label, &config.depends_on);
            detect_cycle(&graph, &label, &config.depends_on)?;
        }

        // Resolve dependencies (label -> ProcessId binding)
        let resolved_deps = if config.depends_on.is_empty() {
            Vec::new()
        } else {
            // Try to resolve - if any label is not found (no Running process),
            // we proceed with Waiting state. The reaper will re-resolve later.
            resolve_dependencies(&self.processes, &config.depends_on).unwrap_or_default()
        };

        // Check if all dependencies are Running
        let deps_ready = resolved_deps.len() == config.depends_on.len() && all_deps_running(&self.processes, &resolved_deps);

        if deps_ready || config.depends_on.is_empty() {
            // All deps Running (or no deps) - spawn immediately
            let spawn = self.spawn_internal(id, &label, config)?;
            let pid = spawn.child.id();
            let process = Process {
                id,
                pid,
                program_name: config.command.clone(),
                label: label.clone(),
                terminate_on_exit: config.terminate_on_exit,
                config: Arc::new(config.clone()),
                child: Some(spawn.child),
                stdout_reader: spawn.stdout_reader,
                stderr_reader: spawn.stderr_reader,
                state: ProcessState::Starting,
                restart_state: if config.restart_on_exit { Some(RestartState::new()) } else { None },
                spawn_sequence: SpawnSequence::new(self.next_spawn_sequence.fetch_add(1, Ordering::Relaxed)),
                cascade_flag: false,
                resolved_deps,
                waiting_since: None,
                spawned_at: Some(SpawnedAt::now()),
                cpu_sample: None,
                presentation_report: PresentationReport::default(),
                style_report: StyleReport::default(),
                surface_report: SurfaceReport::default(),
                rotation_report: RotationReport::default(),
                instances: Vec::new(),
            };
            self.processes.insert(id, process);

            // Mark started for restart tracking
            if let Some(mut entry) = self.processes.get_mut(&id)
                && let Some(restart_state) = &mut entry.restart_state
            {
                restart_state.mark_started(Instant::now());
            }

            debug!("Started process '{}' (pid={}, id={}, label='{}')", config.command, pid, id, label);
        } else {
            // Deps not ready - insert Waiting placeholder
            let unresolved_count = config.depends_on.len() - resolved_deps.len();
            let process = Process {
                id,
                pid: 0,
                program_name: config.command.clone(),
                label: label.clone(),
                terminate_on_exit: config.terminate_on_exit,
                config: Arc::new(config.clone()),
                child: None,
                stdout_reader: None,
                stderr_reader: None,
                state: ProcessState::Waiting,
                restart_state: if config.restart_on_exit { Some(RestartState::new()) } else { None },
                spawn_sequence: SpawnSequence::new(self.next_spawn_sequence.fetch_add(1, Ordering::Relaxed)),
                cascade_flag: false,
                resolved_deps,
                waiting_since: Some(Instant::now()),
                spawned_at: None,
                cpu_sample: None,
                presentation_report: PresentationReport::default(),
                style_report: StyleReport::default(),
                surface_report: SurfaceReport::default(),
                rotation_report: RotationReport::default(),
                instances: Vec::new(),
            };
            self.processes.insert(id, process);
            debug!(
                "Process '{}' (id={}, label='{}') inserted in Waiting state ({} deps not ready)",
                config.command, id, label, unresolved_count
            );
        }

        Ok(id)
    }

    /// Internal helper: spawn a child process from config and label.
    ///
    /// Returns the `Child`, stdout reader handle, and stderr reader handle.
    /// Does not insert into the `DashMap` or assign a `ProcessId` - the
    /// caller's `id` is forwarded to the child via
    /// `IO_SMEAROR_PROCESS_ID` so integrating apps can name themselves in
    /// `Report*` calls even after a `forked` re-parenting.
    pub(super) fn spawn_internal(&self, id: ProcessId, label: &Label, config: &ProcessConfig) -> Result<SpawnResult, ProcessManagerError> {
        ProcessConfigError::validate(config).map_err(ProcessManagerError::from)?;
        let program_name = config.command.clone();

        // 1. Resolve executable
        let (executable, args) = if config.shell {
            let full_command = if config.args.is_empty() {
                config.command.clone()
            } else {
                format!("{} {}", config.command, config.args.join(" "))
            };
            ("sh".to_string(), vec!["-c".to_string(), full_command])
        } else {
            let exe = if PathBuf::from(&config.command).is_absolute() {
                config.command.clone()
            } else {
                which::which(&config.command)
                    .map_err(|_| ProcessManagerError::ExecutableNotFound(config.command.clone()))?
                    .to_string_lossy()
                    .to_string()
            };
            (exe, config.args.clone())
        };

        // 2. Build Command
        let mut command = Command::new(&executable);
        command.args(&args);
        if let (Some(value), Some(flag)) = (config.rotation.as_ref().and_then(|rotation| rotation.rotation), &config.rotation_arg) {
            command.arg(flag).arg(value.degrees().to_string());
        }

        // 3. Set environment variables
        for (key, value) in &config.env {
            command.env(key, value);
        }
        if let Some(socket) = &config.socket {
            command.env("WAYLAND_DISPLAY", socket);
        }
        if let Some(rotation) = &config.rotation {
            for (name, value) in rotation.env_pairs() {
                command.env(name, value);
            }
        }
        if let Some(surface) = &config.surface {
            for (name, value) in surface.env_pairs() {
                command.env(name, value);
            }
        }
        if let Some(style) = &config.style {
            for (name, value) in style.env_pairs() {
                command.env(name, value);
            }
        }
        if let Some(presentation) = &config.presentation {
            for (name, value) in presentation.env_pairs() {
                command.env(name, value);
            }
        }
        command.env("IO_SMEAROR_PROCESS_ID", id.to_string());

        // 4. Set working directory
        if let Some(working_dir) = &config.working_dir {
            command.current_dir(working_dir);
        }

        // 5. Configure stdio
        command.stdin(config.stdin.to_stdio());
        command.stdout(config.stdout.to_stdio());
        command.stderr(config.stderr.to_stdio());

        // 6. Forked mode: setsid() via pre_exec
        if config.forked {
            use std::os::unix::process::CommandExt;
            unsafe {
                command.pre_exec(|| {
                    if libc::setsid() < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
        }

        // 7. Spawn
        let mut child = command.spawn().map_err(ProcessManagerError::SpawnFailed)?;

        // 8. Spawn reader threads for piped stdout/stderr
        let stdout_reader = if config.stdout == StdioConfig::Piped
            && let Some(stdout) = child.stdout.take()
        {
            let program_name_clone = program_name.clone();
            let label_clone = label.clone();
            thread::Builder::new()
                .name(format!("stdout-reader-{}", program_name_clone))
                .spawn(move || {
                    use std::io::BufRead;
                    let reader = std::io::BufReader::new(stdout);
                    for line in reader.lines() {
                        match line {
                            Ok(line) => debug!("[{}:{}] stdout: {}", label_clone, program_name_clone, line),
                            Err(_) => break,
                        }
                    }
                })
                .ok()
        } else {
            None
        };
        let stderr_reader = if config.stderr == StdioConfig::Piped
            && let Some(stderr) = child.stderr.take()
        {
            let program_name_clone = program_name.clone();
            let label_clone = label.clone();
            thread::Builder::new()
                .name(format!("stderr-reader-{}", program_name_clone))
                .spawn(move || {
                    use std::io::BufRead;
                    let reader = std::io::BufReader::new(stderr);
                    for line in reader.lines() {
                        match line {
                            Ok(line) => warn!("[{}:{}] stderr: {}", label_clone, program_name_clone, line),
                            Err(_) => break,
                        }
                    }
                })
                .ok()
        } else {
            None
        };

        Ok(SpawnResult {
            child,
            stdout_reader,
            stderr_reader,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use process_manager_socket::Socket;
    use smearor_theme_model::StyleConfig;
    use smearor_theme_model::StyleMode;
    use smearor_theme_model::Stylesheet;
    use std::collections::HashMap;
    use std::time::Duration;

    #[test]
    fn test_process_manager_start_and_stop() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("test", &config).unwrap();
        assert!(!manager.is_empty());
        assert_eq!(manager.len(), 1);
        manager.stop(id).unwrap();
        assert!(manager.is_empty());
    }

    #[test]
    fn test_process_manager_start_multiple() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let _id1 = manager.start("test1", &config).unwrap();
        let _id2 = manager.start("test2", &config).unwrap();
        assert_eq!(manager.len(), 2);
        assert_eq!(manager.ids().len(), 2);
        manager.stop_all();
        assert!(manager.is_empty());
    }

    #[test]
    fn test_process_executable_not_found() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder().command("nonexistent-binary-xyz".to_string()).build();
        let result = manager.start("test", &config);
        assert!(matches!(result, Err(ProcessManagerError::ExecutableNotFound(_))));
    }

    #[test]
    fn test_process_manager_start_with_label() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let _ = manager.start("mylabel", &config).unwrap();
        let _ = manager.start("mylabel", &config).unwrap();
        let _ = manager.start("other", &config).unwrap();
        assert_eq!(manager.pids_by_label("mylabel").len(), 2);
        assert_eq!(manager.pids_by_label("other").len(), 1);
        assert_eq!(manager.pids_by_label("nonexistent").len(), 0);
        manager.stop_all();
    }

    #[test]
    fn test_process_forked_setsid() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("sleep".to_string())
            .args(vec!["10".to_string()])
            .forked(true)
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("test", &config).unwrap();
        assert_eq!(manager.len(), 1);
        // Verify it's tracked
        assert!(manager.get_info(id).is_some());
        manager.stop(id).unwrap();
        assert!(manager.is_empty());
    }

    #[test]
    fn test_stdio_config_null() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("echo".to_string())
            .args(vec!["hello".to_string()])
            .stdin(StdioConfig::Null)
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("test", &config).unwrap();
        // Wait for exit
        thread::sleep(Duration::from_millis(100));
        manager.stop(id).unwrap();
    }

    #[test]
    fn test_stdio_config_piped() {
        let manager = ProcessManager::new();
        let config = ProcessConfig::builder()
            .command("echo".to_string())
            .args(vec!["hello".to_string()])
            .stdout(StdioConfig::Piped)
            .stderr(StdioConfig::Piped)
            .build();
        let id = manager.start("test", &config).unwrap();
        // Give reader threads time to capture output
        thread::sleep(Duration::from_millis(200));
        manager.stop(id).unwrap();
    }

    /// The `style` config lands as `IO_SMEAROR_STYLE_*` variables in
    /// the child's environment - the Style1 desired-state seed.
    #[test]
    fn test_style_env_pairs_injected_at_spawn() {
        let manager = ProcessManager::new();
        let output = std::env::temp_dir().join(format!("pm-style-env-{}.txt", std::process::id()));
        let style = StyleConfig {
            stylesheet: Some(Stylesheet::from("window { color: red; }")),
            style_mode: Some(StyleMode::Follow),
            ..Default::default()
        };
        let config = ProcessConfig::builder()
            .command("sh".to_string())
            .args(vec![
                "-c".to_string(),
                format!("printenv IO_SMEAROR_STYLE_STYLESHEET > {0} && printenv IO_SMEAROR_STYLE_MODE >> {0}", output.display()),
            ])
            .style(Some(style))
            .stdout(StdioConfig::Null)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("test", &config).unwrap();
        thread::sleep(Duration::from_millis(300));
        manager.stop(id).unwrap();
        let injected = std::fs::read_to_string(&output).expect("env output written");
        let _ = std::fs::remove_file(&output);
        assert_eq!(injected, "window { color: red; }\nfollow\n");
    }

    #[test]
    fn test_process_with_socket_sets_wayland_display() {
        let manager = ProcessManager::new();
        let socket = Socket::from(PathBuf::from("/tmp/test-wayland-0"));
        let mut env = HashMap::new();
        // Child will print WAYLAND_DISPLAY env var
        env.insert("TEST_PRINT_WAYLAND_DISPLAY".to_string(), "1".to_string());
        let config = ProcessConfig::builder()
            .command("sh".to_string())
            .args(vec!["-c".to_string(), "echo $WAYLAND_DISPLAY".to_string()])
            .env(env)
            .socket(Some(socket))
            .stdout(StdioConfig::Piped)
            .stderr(StdioConfig::Null)
            .build();
        let id = manager.start("test", &config).unwrap();
        // Wait for the process to finish
        thread::sleep(Duration::from_millis(200));
        manager.stop(id).unwrap();
    }
}
