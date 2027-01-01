//! `ProcessEventWire` - decode target for a `data.processEvents`
//! payload, shaped into the public [`ProcessEvent`] by `TryFrom`.

use crate::ClientError;
use crate::ProcessEvent;
use process_manager_model::EventKind;
use process_manager_model::ProcessEventData;
use process_manager_model::ProcessMetrics;
use serde::Deserialize;

/// Decode target for a `data.processEvents` payload - the public
/// [`ProcessEvent`] shapes the same information without
/// `Option`-padding.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProcessEventWire {
    /// The event kind.
    pub kind: EventKind,
    /// Dropped-event count (`LAGGED` only).
    pub skipped: Option<i64>,
    /// The process context (`null` on `LAGGED`).
    pub data: Option<ProcessEventData>,
    /// The utilization sample (`METRICS` only).
    pub metrics: Option<ProcessMetrics>,
}

impl TryFrom<ProcessEventWire> for ProcessEvent {
    type Error = ClientError;

    fn try_from(wire: ProcessEventWire) -> Result<Self, ClientError> {
        match wire.kind {
            EventKind::Lagged => Ok(Self::Lagged {
                skipped: wire.skipped.unwrap_or(0).max(0) as u64,
            }),
            kind => wire
                .data
                .map(|data| Self::Domain {
                    kind,
                    data,
                    metrics: wire.metrics,
                })
                .ok_or_else(|| ClientError::Protocol(format!("{kind:?} event without data payload"))),
        }
    }
}
