//! `build` - the main window: the Adwaita shell around the process
//! `ColumnView` and the contract `Sidebar` revealer, plus every
//! signal wiring between selection, actions and the `UiMsg` pump.

use adw::ApplicationWindow;
use adw::ButtonContent;
use adw::HeaderBar;
use adw::ToastOverlay;
use adw::ToolbarView;
use adw::WindowTitle;
use adw::prelude::*;
use async_channel::Receiver;
use async_channel::Sender;
use gtk4::Button;
use gtk4::ColumnView;
use gtk4::GestureClick;
use gtk4::Orientation;
use gtk4::PickFlags;
use gtk4::PropagationPhase;
use gtk4::Revealer;
use gtk4::RevealerTransitionType;
use gtk4::ScrolledWindow;
use gtk4::SingleSelection;
use gtk4::SortListModel;
use gtk4::ToggleButton;
use gtk4::Widget;
use gtk4::gdk::BUTTON_PRIMARY;
use gtk4::gio::ListStore;
use gtk4::glib::BoxedAnyObject;
use gtk4::glib::ControlFlow;
use gtk4::glib::MainContext;
use gtk4::glib::timeout_add_seconds_local;
use process_manager_model::ProcessId;
use smearor_commons_i18n::fl;
use smearor_dialog::SmearorOverlay;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

use crate::app::column::ProcessColumn;
use crate::app::widgets::Widgets;
use crate::command::UiCommand;
use crate::contract_service::ContractService;
use crate::i18n::language_loader;
use crate::row::ProcessRow;
use crate::sidebar::Sidebar;
use crate::start_dialog;
use crate::ui_msg::UiMsg;

/// Builds the main window and starts the message pump translating
/// [`UiMsg`]s from the client runtime into widget updates.
pub fn build(app: &adw::Application, ui: Receiver<UiMsg>, commands: Sender<UiCommand>) {
    let loader = language_loader();
    let store = ListStore::new::<BoxedAnyObject>();
    let view = ColumnView::new(None::<SingleSelection>);
    view.set_show_row_separators(true);
    view.set_reorderable(false);
    for column in ProcessColumn::ALL {
        view.append_column(&column.build());
    }
    // The view's `sorter` is read-only - sortability comes from
    // wrapping the store in a SortListModel driven by the view's
    // internal ColumnViewSorter, which reads the per-column sorters.
    // Header clicks then toggle which column sorts and its direction.
    let sort_model = SortListModel::new(Some(store.clone()), view.sorter());
    // Ctrl+click on the selected row deselects it - the sidebar
    // closes via `selected-item`'s `None` branch. `autoselect` must
    // stay off: each snapshot rebuild would otherwise re-select the
    // first row a beat after the user deselected.
    let selection = SingleSelection::new(Some(sort_model));
    selection.set_can_unselect(true);
    selection.set_autoselect(false);
    view.set_model(Some(&selection));

    let scrolled = ScrolledWindow::builder().child(&view).vexpand(true).hexpand(true).build();
    scrolled.add_css_class("card");

    // The contract sidebar (right side): shows and edits the selected
    // process's `io.smearor.*1` state; opens on selection.
    let sidebar = Rc::new(Sidebar::new(commands.clone()));
    let sidebar_revealer = Revealer::builder()
        .child(&sidebar.widget)
        .transition_type(RevealerTransitionType::SlideLeft)
        .reveal_child(false)
        .visible(false)
        .build();
    let content_split = gtk4::Box::builder().orientation(Orientation::Horizontal).build();
    content_split.append(&scrolled);
    content_split.append(&sidebar_revealer);
    let sidebar_toggle = ToggleButton::builder()
        .icon_name("sidebar-show-symbolic")
        .tooltip_text(fl!(loader, "action-contracts"))
        .active(false)
        .build();
    // `visible` gates the revealer's layout slot entirely - a collapsed
    // revealer would otherwise keep its child's size allocation in the
    // box. Showing first lets the slide animation run; hiding waits
    // for `child-revealed = false` so the close animation finishes.
    sidebar_toggle.connect_toggled({
        let revealer = sidebar_revealer.clone();
        move |button| {
            if button.is_active() {
                revealer.set_visible(true);
            }
            revealer.set_reveal_child(button.is_active());
        }
    });
    sidebar_revealer.connect_child_revealed_notify(|revealer| {
        if !revealer.is_child_revealed() {
            revealer.set_visible(false);
        }
    });

    let title = WindowTitle::new(&fl!(loader, "window-title"), &fl!(loader, "status-connecting"));
    let refresh = icon_button("view-refresh-symbolic", &fl!(loader, "action-refresh"));
    let start_content = ButtonContent::builder()
        .label(fl!(loader, "action-start"))
        .icon_name("list-add-symbolic")
        .build();
    let start_button = Button::builder().child(&start_content).tooltip_text(fl!(loader, "action-start")).build();

    let header = HeaderBar::new();
    header.set_title_widget(Some(&title));
    header.pack_start(&refresh);
    header.pack_start(&start_button);
    header.pack_end(&sidebar_toggle);

    let toolbar = ToolbarView::new();
    toolbar.add_top_bar(&header);
    // Dialog host like in smearor-news-flash-gtk: `SmearorDialog`s
    // (the in-window color picker) cover the content area instead of
    // opening separate toplevel windows.
    let dialog_overlay = SmearorOverlay::new();
    dialog_overlay.set_child(Some(content_split.upcast_ref::<Widget>()));
    toolbar.set_content(Some(dialog_overlay.upcast_ref::<Widget>()));

    let toast_overlay = ToastOverlay::new();
    toast_overlay.set_child(Some(&toolbar));

    let window = ApplicationWindow::builder()
        .application(app)
        .default_width(920)
        .default_height(440)
        .content(&toast_overlay)
        .build();

    // The daemon's start-allowlist - refreshed on every connect and
    // read by the start dialog when it opens.
    let allowlist = Rc::new(RefCell::new(Vec::<String>::new()));

    // Selection drives the contract sidebar (open on selection, fetch
    // the process's contract state; close on deselect).
    {
        let commands = commands.clone();
        let sidebar = sidebar.clone();
        let sidebar_toggle = sidebar_toggle.clone();
        selection.connect_selected_item_notify(move |selection| {
            match selection.selected_item().and_downcast::<BoxedAnyObject>() {
                Some(object) => {
                    let row = object.borrow::<ProcessRow>();
                    let id = ProcessId::from(row.id);
                    sidebar.set_process(Some(&*row));
                    sidebar_toggle.set_active(true);
                    let _ = commands.try_send(UiCommand::FetchContract(id));
                }
                // `remove_all` on a snapshot rebuild clears the
                // selection transiently - keep the sidebar's target
                // (and the panel) until the row is re-selected or a
                // snapshot confirms the process is really gone.
                None if selection.model().is_none_or(|model| model.n_items() == 0) => {}
                None => {
                    sidebar.set_process(None);
                    sidebar_toggle.set_active(false);
                }
            }
        });
    }

    // The app itself hosts the same `io.smearor.*1` contract it steers
    // in managed children - Rotation1/Surface1/Style1 on the
    // application's bus connection (`contract_service` keeps the
    // registrations alive through this handle).
    let contract = ContractService::install(&window).map(Rc::new);

    // Deselect on plain clicks too (GTK's `can-unselect` only covers
    // Ctrl+click). A capture-phase `pressed` records the selection
    // before the row's own gesture can change it; the bubble-phase
    // `released` then sees the updated state - a click on the already
    // selected row or on space that hits no `pm-cell` (empty area,
    // header, separators) clears the selection, which closes the
    // sidebar via the `None` branch above.
    let pressed_selected = Rc::new(Cell::new(None::<ProcessId>));
    let press_probe = GestureClick::new();
    press_probe.set_button(BUTTON_PRIMARY);
    press_probe.set_propagation_phase(PropagationPhase::Capture);
    {
        let selection = selection.clone();
        let pressed_selected = pressed_selected.clone();
        press_probe.connect_pressed(move |_, _, _, _| {
            pressed_selected.set(selected_id(&selection));
        });
    }
    view.add_controller(press_probe);
    let click = GestureClick::new();
    click.set_button(BUTTON_PRIMARY);
    {
        let view = view.clone();
        let selection = selection.clone();
        click.connect_released(move |_, _, x, y| {
            if !hits_row(&view, x, y) {
                selection.unselect_all();
                return;
            }
            // The release still lands on the row selected at press
            // time - a re-click toggle, not a selection change.
            if selected_id(&selection) == pressed_selected.get() {
                selection.unselect_all();
            }
        });
    }
    view.add_controller(click);

    // Actions send commands; the runtime reports back over UiMsg.
    {
        let commands = commands.clone();
        refresh.connect_clicked(move |_| {
            let _ = commands.try_send(UiCommand::Refresh);
        });
    }
    {
        let commands = commands.clone();
        let allowlist = allowlist.clone();
        let window = window.clone();
        let contract = contract.clone();
        start_button.connect_clicked(move |_| {
            start_dialog::open(&window, allowlist.borrow().clone(), commands.clone(), contract.as_deref());
        });
    }

    // Message pump: UiMsg -> widgets (runs on the GTK main context).
    {
        let widgets = Widgets {
            store: store.clone(),
            title,
            toast_overlay,
            allowlist,
            sidebar,
            selection,
            sidebar_toggle,
        };
        MainContext::default().spawn_local(async move {
            while let Ok(message) = ui.recv().await {
                widgets.apply(message);
            }
        });
    }

    // Uptime sorting re-evaluates once a second: `items_changed`
    // makes the `SortListModel` re-order the rows (the cells
    // themselves re-render via their tick callbacks).
    timeout_add_seconds_local(1, move || {
        let items = store.n_items();
        if items > 0 {
            store.items_changed(0, items, items);
        }
        ControlFlow::Continue
    });

    window.present();
}

/// The selected row's id, if any.
fn selected_id(selection: &SingleSelection) -> Option<ProcessId> {
    selection
        .selected_item()
        .and_downcast::<BoxedAnyObject>()
        .map(|object| ProcessId::from(object.borrow::<ProcessRow>().id))
}

/// Whether (`x`, `y`) lands on a data row - factory labels carry the
/// `pm-cell` class and the internal row widget is matched by type
/// name, so separators, the header and the empty area below the rows
/// all count as misses.
fn hits_row(view: &ColumnView, x: f64, y: f64) -> bool {
    let mut widget = view.pick(x, y, PickFlags::DEFAULT);
    while let Some(current) = widget {
        if current.has_css_class("pm-cell") || current.type_().name() == "GtkColumnViewRowWidget" {
            return true;
        }
        widget = current.parent();
    }
    false
}

/// A flat icon-only header-bar button with a tooltip.
fn icon_button(icon: &str, tooltip: &str) -> Button {
    Button::builder().icon_name(icon).tooltip_text(tooltip).build()
}
