//! `Widgets` - the bundle the `UiMsg` pump mutates: the process
//! store, title, toasts, allowlist, sidebar and selection, plus the
//! `apply` translating each runtime message into widget updates.

use adw::Toast;
use adw::ToastOverlay;
use adw::WindowTitle;
use adw::prelude::*;
use gtk4::SingleSelection;
use gtk4::ToggleButton;
use gtk4::gio::ListModel;
use gtk4::gio::ListStore;
use gtk4::glib::BoxedAnyObject;
use process_manager_model::ProcessId;
use process_manager_model::ProcessMetrics;
use smearor_commons_i18n::fl;
use std::cell::RefCell;
use std::rc::Rc;

use crate::i18n::language_loader;
use crate::row::ProcessRow;
use crate::sidebar::Sidebar;
use crate::ui_msg::UiMsg;

/// The widgets the [`UiMsg`] pump touches (bundled to keep `apply`
/// under the argument-count lint).
pub(crate) struct Widgets {
    /// The process rows backing the `ColumnView`.
    pub(crate) store: ListStore,
    /// The header-bar title showing the connection state.
    pub(crate) title: WindowTitle,
    /// Where action outcomes and errors surface.
    pub(crate) toast_overlay: ToastOverlay,
    /// The daemon's start-allowlist for the start dialog.
    pub(crate) allowlist: Rc<RefCell<Vec<String>>>,
    /// The contract panel's populate entry point.
    pub(crate) sidebar: Rc<Sidebar>,
    /// The list's selection model.
    pub(crate) selection: SingleSelection,
    /// The header button toggling the sidebar.
    pub(crate) sidebar_toggle: ToggleButton,
}

impl Widgets {
    /// Applies one runtime message to the widgets.
    pub(crate) fn apply(&self, message: UiMsg) {
        let loader = language_loader();
        match message {
            UiMsg::Snapshot(processes) => {
                self.store.remove_all();
                for info in &processes {
                    self.store.append(&BoxedAnyObject::new(ProcessRow::from(info)));
                }
                // Re-select the sidebar's process - the rebuild dropped the
                // selection; a real disappearance drops the sidebar target.
                // Positions come from the selection's (sorted) model,
                // not the raw store.
                match self
                    .sidebar
                    .process()
                    .and_then(|id| self.selection.model().and_then(|model| position_of(&model, id)))
                {
                    Some(position) => self.selection.set_selected(position),
                    None => {
                        self.sidebar.set_process(None);
                        self.sidebar_toggle.set_active(false);
                    }
                }
                // The snapshot's `config` carries live-merged contract
                // state (`apply_live` in the GraphQL resolver); feed it
                // straight into the sidebar so child-side writes surface
                // without waiting for a selection-driven `FetchContract`.
                if let Some(id) = self.sidebar.process() {
                    self.sidebar.apply(id, processes.iter().find(|info| info.id == id));
                }
            }
            UiMsg::Connected => self.title.set_subtitle(&fl!(loader, "status-connected")),
            UiMsg::AllowedCommands(commands) => *self.allowlist.borrow_mut() = commands,
            // A dropped session invalidates every listed row - the daemon
            // either died (list is stale) or was replaced by a new
            // instance (ids and pids no longer apply).
            UiMsg::Disconnected => {
                self.store.remove_all();
                self.sidebar.set_process(None);
                self.title.set_subtitle(&fl!(loader, "status-disconnected", seconds = 3));
            }
            UiMsg::ContractState { id, info } => self.sidebar.apply(id, info.as_deref()),
            UiMsg::Profiles { application, profiles } => self.sidebar.set_profiles(&application, &profiles),
            UiMsg::Metrics { id, metrics } => self.update_metrics(id, &metrics),
            UiMsg::ActionDone(action) => self.toast_overlay.add_toast(Toast::new(&fl!(loader, action.fl_key()))),
            UiMsg::Error(error) => self.toast_overlay.add_toast(Toast::new(&fl!(loader, "status-error", error = error))),
        }
    }

    /// Patches one row's utilization fields in place - the cells
    /// re-render via their tick callbacks and the sidebar's info rows
    /// refresh when it's the selected process.
    fn update_metrics(&self, id: ProcessId, metrics: &ProcessMetrics) {
        let Some(position) = position_of(self.store.upcast_ref(), id) else { return };
        let Some(object) = self.store.item(position).and_downcast::<BoxedAnyObject>() else {
            return;
        };
        {
            let mut row = object.borrow_mut::<ProcessRow>();
            row.cpu_percent = metrics.cpu_percent;
            row.pss_bytes = metrics.pss_bytes;
            if self.sidebar.process() == Some(id) {
                self.sidebar.set_process(Some(&row));
            }
        }
        // `items_changed` does not rebind the same `GtkListItem:item`
        // (the cells re-render per tick), but it lets the
        // `SortListModel` re-sort the row under a CPU/memory ordering.
        self.store.items_changed(position, 1, 1);
    }
}

/// The model position of the row for `id`, if it still exists - the
/// caller passes the selection's model so positions stay valid under
/// column sorting.
fn position_of(model: &ListModel, id: ProcessId) -> Option<u32> {
    (0..model.n_items()).find(|&index| {
        model
            .item(index)
            .and_downcast::<BoxedAnyObject>()
            .is_some_and(|object| ProcessId::from(object.borrow::<ProcessRow>().id) == id)
    })
}
