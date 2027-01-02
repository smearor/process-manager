//! Shared row-building context - the guarded command emitter, the
//! populate-pass flag and the populate registry every group builder
//! wires its rows into.

use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use std::time::Instant;

use async_channel::Sender;
use gtk4::glib::timeout_add_local_once;
use process_manager_model::InstanceId;
use process_manager_model::ProcessId;

use crate::command::UiCommand;
use crate::sidebar::populate::Populators;

/// How long `apply` skips populates after a setter went out - covers
/// the immediate post-set snapshot fetch that would otherwise read
/// the animating mid-state and revert the edit.
const POPULATE_HOLD: Duration = Duration::from_millis(1200);
/// When the deferred re-fetch asks the child for its settled state -
/// past the capped 5000ms animation duration.
const SETTLE_REFETCH: Duration = Duration::from_millis(5500);

/// The contract command factory: rows call
/// `send(|id, instance| ...)` with a closure building the
/// [`UiCommand`] for the selected endpoint - the instance selector
/// arrives *with* the id (no post-stamping on enum variants).
pub(crate) type Send = Rc<dyn Fn(&dyn Fn(ProcessId, Option<InstanceId>) -> UiCommand)>;

/// The populate-suppression window a sent setter opens, keyed on the
/// `(ProcessId, endpoint)` pair the command targeted - a fetched
/// apply for that pair is skipped until the `Instant` passes.
pub(crate) type PopulateHold = Rc<RefCell<Option<(ProcessId, Option<InstanceId>, Instant)>>>;

/// Shared row-building state handed to every group builder: the
/// guarded `send` closure, the populate-pass flag and the registry
/// the group's rows wire their populate closures into.
pub(crate) struct BuildContext {
    /// The `ProcessId`-carrying send closure shared by every row.
    pub send: Send,
    /// The endpoint this context's rows address - `None` for the
    /// canonical groups, `Some(segment)` inside an instance section.
    /// Carried as identity: `send` already stamps it into commands.
    #[allow(dead_code)]
    pub instance: Option<InstanceId>,
    /// Suppresses send-back while `apply` writes widget state.
    pub updating: Rc<Cell<bool>>,
    /// Per-row `ContractView -> widget` appliers, run on every fetch.
    pub populators: Populators,
}

/// `ProcessId`-carrying send closure shared by every row; silent
/// while `updating` (populate pass) or nothing is selected. `instance`
/// stamps the endpoint the calling section addresses - canonical
/// rows send `None`, instance sections their segment. Every command
/// also bumps the populate hold and queues a deferred re-fetch, so a
/// mid-animation fetch can't revert the edit and the settled target
/// value still lands once the animation ends.
pub(crate) fn sender(
    commands: &Sender<UiCommand>,
    selected: &Rc<Cell<Option<ProcessId>>>,
    updating: &Rc<Cell<bool>>,
    populate_hold: &PopulateHold,
    instance: Option<InstanceId>,
) -> Send {
    let commands = commands.clone();
    let selected = selected.clone();
    let updating = updating.clone();
    let populate_hold = populate_hold.clone();
    Rc::new(move |command| {
        if updating.get() {
            return;
        }
        if let Some(id) = selected.get() {
            let _ = commands.try_send(command(id, instance.clone()));
            *populate_hold.borrow_mut() = Some((id, instance.clone(), Instant::now() + POPULATE_HOLD));
            let commands = commands.clone();
            timeout_add_local_once(SETTLE_REFETCH, move || {
                let _ = commands.try_send(UiCommand::FetchContract(id));
            });
        }
    })
}
