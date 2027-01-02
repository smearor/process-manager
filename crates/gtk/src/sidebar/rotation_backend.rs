//! `ReportRotationBackend` - a `RotationBackend` adapter over the
//! report mirror: the contract controls (`TurnPick`, `RotationDial`)
//! bind to it like a local backend while `set_rotation` flows out as
//! `SetRotation` commands and the populate pass feeds the reads.

use crate::command::UiCommand;
use crate::sidebar::context::Send;
use crate::sidebar::contract_view::ContractView;
use crate::sidebar::report_snapshot::ReportSnapshot;
use gtk4::glib::timeout_add_local_once;
use smearor_commons_geometry::RotationRad;
use smearor_rotation_model::AllowedRotations;
use smearor_rotation_model::RotationMode;
use smearor_rotation_model::RotationProperty;
use smearor_wrot_rotation::RotationBackend;
use smearor_wrot_rotation::WatchCallback;
use smearor_wrot_rotation::property_name;
use std::cell::Cell;
use std::cell::RefCell;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::rc::Rc;
use std::time::Duration;
use std::time::Instant;

/// The coalescing window for `set_rotation` writes: a dial drag
/// produces one `SetRotation` per window carrying the newest angle
/// instead of one command per pointer event; a single pick or tap
/// sees at most this much latency.
const SEND_COALESCE: Duration = Duration::from_millis(100);

/// How long a written value wins over the still-stale report mirror:
/// the deferred refetch lands within the settle window, so a report
/// that disagrees after this long is treated as the authoritative
/// correction instead of pre-write state.
const ECHO_HOLD: Duration = Duration::from_secs(6);

/// `RotationBackend` over the report mirror: getters read the last
/// populated snapshot, `set_rotation` coalesces into `SetRotation`
/// commands through the shared `send`, `watch` callbacks fire from
/// `apply` - the populate pass is the only change signal
/// report-backed state has.
pub(crate) struct ReportRotationBackend {
    /// The guarded command emitter shared with the contract rows.
    send: Send,
    /// The latest populated report snapshot.
    snapshot: RefCell<ReportSnapshot>,
    /// The newest `set_rotation` value awaiting the flush timeout.
    pending: Rc<Cell<Option<RotationRad>>>,
    /// Whether the flush timeout is armed.
    flush_armed: Rc<Cell<bool>>,
    /// The last value optimistic-written by `set_rotation` and when;
    /// `apply` keeps it over stale reports until the echo lands or
    /// `ECHO_HOLD` expires.
    written: Cell<Option<(RotationRad, Instant)>>,
    /// Armed `watch` callbacks, fired by `apply`; `None` slots are
    /// disconnected watches waiting to be reused.
    watches: Rc<RefCell<Vec<Option<WatchCallback>>>>,
}

impl Debug for ReportRotationBackend {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ReportRotationBackend").field("snapshot", &self.snapshot).finish()
    }
}

impl ReportRotationBackend {
    /// Binds the adapter to the row `send` closure.
    pub(crate) fn new(send: Send) -> Self {
        Self {
            send,
            snapshot: RefCell::new(ReportSnapshot::default()),
            pending: Rc::new(Cell::new(None)),
            flush_armed: Rc::new(Cell::new(false)),
            written: Cell::new(None),
            watches: Rc::new(RefCell::new(Vec::new())),
        }
    }

    /// Mirrors the view's rotation slots into the snapshot and fires
    /// the armed `watch` callbacks once per moved property - the
    /// populate pass runs under the `updating` guard, so resyncs
    /// never echo as commands.
    pub(crate) fn apply(&self, view: &ContractView) {
        let rotation = view
            .rotation
            .map(|rotation| RotationRad::from_degrees(rotation.degrees()))
            .or_else(|| {
                view.rotation_config
                    .and_then(|config| config.rotation)
                    .map(|rotation| RotationRad::from_degrees(rotation.degrees()))
            })
            .unwrap_or_else(|| RotationRad::new(0.0));
        let mut rotation = rotation;
        if let Some((written, at)) = self.written.get() {
            if rotation == written {
                self.written.set(None);
            } else if at.elapsed() < ECHO_HOLD {
                rotation = written;
            } else {
                self.written.set(None);
            }
        }
        let mut moved = Vec::new();
        {
            let snapshot = &mut *self.snapshot.borrow_mut();
            if snapshot.rotation != rotation {
                snapshot.rotation = rotation;
                moved.push(property_name::ROTATION);
            }
            let rotation_mode = view.rotation_report.rotation_mode.unwrap_or_default();
            if snapshot.rotation_mode != rotation_mode {
                snapshot.rotation_mode = rotation_mode;
                moved.push(property_name::ROTATION_MODE);
            }
            if snapshot.allowed_rotations != view.rotation_report.allowed_rotations {
                snapshot.allowed_rotations = view.rotation_report.allowed_rotations.clone();
                moved.push(property_name::ALLOWED_ROTATIONS);
            }
            if snapshot.preferred_rotations != view.rotation_report.preferred_rotations {
                snapshot.preferred_rotations = view.rotation_report.preferred_rotations.clone();
                moved.push(property_name::PREFERRED_ROTATIONS);
            }
        }
        for name in moved {
            for watch in self.watches.borrow().iter().flatten() {
                watch(name);
            }
        }
    }
}

impl RotationBackend for ReportRotationBackend {
    fn rotation(&self) -> RotationRad {
        self.snapshot.borrow().rotation
    }

    fn set_rotation(&self, rotation: RotationRad) {
        // Optimistic mirror: the controls re-read the value on every
        // resync, so without it the dial would snap back to the stale
        // report value until the deferred refetch lands (~5s).
        self.written.set(Some((rotation, Instant::now())));
        if self.snapshot.borrow_mut().rotation != rotation {
            self.snapshot.borrow_mut().rotation = rotation;
            for watch in self.watches.borrow().iter().flatten() {
                watch(property_name::ROTATION);
            }
        }
        self.pending.set(Some(rotation));
        if self.flush_armed.replace(true) {
            return;
        }
        let pending = self.pending.clone();
        let flush_armed = self.flush_armed.clone();
        let send = self.send.clone();
        timeout_add_local_once(SEND_COALESCE, move || {
            flush_armed.set(false);
            if let Some(rotation) = pending.take() {
                send(&move |id, instance| UiCommand::SetRotation(id, instance, RotationProperty::Rotation(rotation.to_degrees())));
            }
        });
    }

    fn rotation_mode(&self) -> RotationMode {
        self.snapshot.borrow().rotation_mode
    }

    fn allowed_rotations(&self) -> AllowedRotations {
        self.snapshot.borrow().allowed_rotations.clone()
    }

    fn preferred_rotations(&self) -> AllowedRotations {
        self.snapshot.borrow().preferred_rotations.clone()
    }

    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        let mut watches = self.watches.borrow_mut();
        let slot = watches.iter().position(Option::is_none).unwrap_or(watches.len());
        if slot == watches.len() {
            watches.push(None);
        }
        watches[slot] = Some(callback);
        let watches = self.watches.clone();
        Some(Box::new(move || {
            if let Some(entry) = watches.borrow_mut().get_mut(slot) {
                *entry = None;
            }
        }))
    }
}
