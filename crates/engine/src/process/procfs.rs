//! `ProcStats` - per-process utilization read from `/proc/<pid>`.

use std::fs;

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
        })
    }

    /// `_SC_CLK_TCK` - jiffies per second, used to turn `cpu_jiffies`
    /// deltas into wall-clock CPU time. Falls back to the ubiquitous
    /// 100 when `sysconf` reports nothing.
    pub(crate) fn ticks_per_second() -> f64 {
        let ticks = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
        if ticks > 0 { ticks as f64 } else { 100.0 }
    }
}
