//! `ReportArgs` - the id-scoped `report` subcommand shared by all
//! three contract trees (`rotation|style|surface report`).

/// `report <id> <PROPERTY=VALUE>...` - report actual contract state
/// as desired-state entries (`a{sv}`-equivalent, no live apply).
/// Keys are camelCase property names (`fillStrategy`,
/// `animationSpeedMs`); values parse as JSON first, then as plain
/// strings: `fill=false animationSpeedMs=250 namedColors={"a":"#f00"}`.
#[derive(Debug, clap::Args)]
pub struct ReportArgs {
    /// The process id (reports are per-process, no label broadcast).
    pub id: u64,
    /// The contract instance to report into (absent = canonical
    /// surface).
    #[command(flatten)]
    pub instance: crate::args::InstanceFlag,
    /// `PROPERTY=VALUE` pairs in contract vocabulary.
    #[arg(required = true)]
    pub properties: Vec<String>,
}
