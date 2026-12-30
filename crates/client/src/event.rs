//! `ProcessEvent` - the public item type of the `processEvents`
//! subscription stream.

use process_manager_model::EventKind;
use process_manager_model::ProcessEventData;
use process_manager_model::ProcessMetrics;

/// One item of the `processEvents` stream.
///
/// [`ProcessEvent::Domain`] wraps the engine's domain event; the
/// synthetic [`ProcessEvent::Lagged`] is emitted by the server when
/// the broadcast channel dropped events faster than the subscriber
/// consumed them - subscribers should re-read `processes()` to
/// resynchronize.
#[derive(Debug, Clone, PartialEq)]
pub enum ProcessEvent {
    /// A domain event for a managed process.
    Domain {
        /// The transition kind.
        kind: EventKind,
        /// The process context at the time of the event.
        data: ProcessEventData,
        /// The utilization sample - set only on `METRICS` events.
        metrics: Option<ProcessMetrics>,
    },
    /// `skipped` events were dropped between engine and subscriber.
    Lagged {
        /// Number of dropped events.
        skipped: u64,
    },
}
