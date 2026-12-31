//! `ProcStats`/`ProcIdentity` - per-process data read from
//! `/proc/<pid>`.

use process_manager_model::ProcessMetrics;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

/// One `/proc/<pid>` sample - CPU jiffies (`utime` + `stime` from
/// `stat`) and the proportional set size (`Pss` from `smaps_rollup` -
/// shared pages attributed divided by their sharer count, so the
/// figure reflects the process's own contribution to memory
/// pressure).
#[derive(Debug, Clone, Copy)]
pub(crate) struct ProcStats {
    /// Accumulated CPU time in scheduler ticks (`_SC_CLK_TCK`).
    pub cpu_jiffies: u64,
    /// Proportional set size in bytes.
    pub pss_bytes: u64,
    /// Start time in scheduler ticks since boot (`stat` field 22) -
    /// used to backfill `spawned_at` for adopted external processes.
    pub starttime_jiffies: u64,
}

impl ProcStats {
    /// Reads the current sample for `pid` - `None` when the process is
    /// gone or the files are unreadable (zombie, permission).
    pub(crate) fn read(pid: u32) -> Option<Self> {
        let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        // The comm field (2nd) may contain spaces and parens - fields
        // restart after its closing paren; index 0 is then `state`
        // (field 3), so utime (14) is index 11, stime (15) index 12.
        let after_comm = stat.rsplit_once(')')?.1;
        let fields: Vec<&str> = after_comm.split_whitespace().collect();
        let utime: u64 = fields.get(11)?.parse().ok()?;
        let stime: u64 = fields.get(12)?.parse().ok()?;
        // starttime is `stat` field 22, i.e. index 19 after comm.
        let starttime_jiffies: u64 = fields.get(19)?.parse().ok()?;

        // `Pss: <kB> kB` - the summed proportional attribution over
        // all mappings; `smaps_rollup` costs one VMA walk per read.
        let rollup = fs::read_to_string(format!("/proc/{pid}/smaps_rollup")).ok()?;
        let pss_kb: u64 = rollup
            .lines()
            .find_map(|line| line.strip_prefix("Pss:"))?
            .split_whitespace()
            .next()?
            .parse()
            .ok()?;
        Some(Self {
            cpu_jiffies: utime + stime,
            pss_bytes: pss_kb * 1024,
            starttime_jiffies,
        })
    }

    /// Computes the utilization sample for `pid`, sharing the delta
    /// window `cpu_sample` with the caller's previous reading;
    /// `cpu_percent` is `100 × Δprocess_time / Δwall` (top-style
    /// percent of one core, multithreaded processes can exceed 100)
    /// and `pss_bytes` the proportional set size. Unreadable `/proc`
    /// resets the window so a respawn starts clean.
    pub(crate) fn sample_metrics(pid: u32, cpu_sample: &mut Option<(u64, Instant)>) -> ProcessMetrics {
        match Self::read(pid) {
            Some(stats) => {
                let now = Instant::now();
                let cpu_percent = cpu_sample.and_then(|(jiffies, sampled_at)| {
                    let cpu_seconds = stats.cpu_jiffies.checked_sub(jiffies)? as f64 / Self::ticks_per_second();
                    let wall_seconds = now.duration_since(sampled_at).as_secs_f64();
                    (wall_seconds > 0.0).then_some(100.0 * cpu_seconds / wall_seconds)
                });
                *cpu_sample = Some((stats.cpu_jiffies, now));
                ProcessMetrics {
                    cpu_percent,
                    pss_bytes: Some(stats.pss_bytes),
                }
            }
            None => {
                *cpu_sample = None;
                ProcessMetrics::default()
            }
        }
    }

    /// The kernel boot time as epoch milliseconds (`btime` in
    /// `/proc/stat`) - the base `starttime` jiffies count from.
    pub(crate) fn boot_time_ms() -> Option<u64> {
        let stat = fs::read_to_string("/proc/stat").ok()?;
        let seconds: u64 = stat.lines().find_map(|line| line.strip_prefix("btime"))?.trim().parse().ok()?;
        Some(seconds * 1000)
    }

    /// `_SC_CLK_TCK` - jiffies per second, used to turn `cpu_jiffies`
    /// deltas into wall-clock CPU time. Falls back to the ubiquitous
    /// 100 when `sysconf` reports nothing.
    pub(crate) fn ticks_per_second() -> f64 {
        let ticks = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
        if ticks > 0 { ticks as f64 } else { 100.0 }
    }
}

/// Stable identity details of a `/proc/<pid>` process, read once at
/// adoption to synthesize the [`process_manager_model::ProcessConfig`]
/// of an external process - `cmdline`/`environ`/`cwd` describe the
/// live process more truthfully than any recorded spawn config could.
#[derive(Debug)]
pub(crate) struct ProcIdentity {
    /// `argv[0]` from `cmdline` (or `comm` for empty cmdlines).
    pub command: String,
    /// `argv[1..]` from `cmdline`.
    pub args: Vec<String>,
    /// `K=V` pairs from `environ`.
    pub env: HashMap<String, String>,
    /// The `cwd` symlink target, when readable.
    pub working_dir: Option<PathBuf>,
    /// Epoch milliseconds the process started (`btime` +
    /// `starttime`/`_SC_CLK_TCK`), when both reads succeeded.
    pub spawned_at_ms: Option<u64>,
}

impl ProcIdentity {
    /// Reads the identity of `pid` - `None` when the process is gone
    /// or `/proc/<pid>` is unreadable.
    pub(crate) fn read(pid: u32) -> Option<Self> {
        // `cmdline` and `environ` are NUL-separated; kernel threads
        // have an empty cmdline - fall back to `comm` then.
        let argv: Vec<String> = fs::read(format!("/proc/{pid}/cmdline"))
            .ok()?
            .split(|byte| *byte == 0)
            .filter_map(|part| String::from_utf8(part.to_vec()).ok())
            .filter(|part| !part.is_empty())
            .collect();
        let command = match argv.first() {
            Some(command) => command.clone(),
            None => fs::read_to_string(format!("/proc/{pid}/comm")).ok()?.trim().to_string(),
        };
        let env = fs::read(format!("/proc/{pid}/environ"))
            .unwrap_or_default()
            .split(|byte| *byte == 0)
            .filter_map(|part| String::from_utf8(part.to_vec()).ok())
            .filter_map(|part| part.split_once('=').map(|(name, value)| (name.to_string(), value.to_string())))
            .collect();
        let working_dir = fs::read_link(format!("/proc/{pid}/cwd")).ok();
        let spawned_at_ms = ProcStats::read(pid).and_then(|stats| {
            let start_ms = stats.starttime_jiffies * 1000 / ProcStats::ticks_per_second() as u64;
            Some(ProcStats::boot_time_ms()? + start_ms)
        });
        Some(Self {
            command,
            args: argv.into_iter().skip(1).collect(),
            env,
            working_dir,
            spawned_at_ms,
        })
    }
}
