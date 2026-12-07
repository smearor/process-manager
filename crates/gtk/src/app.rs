//! Window construction and UI message application - Adwaita shell
//! (`ToolbarView`, `HeaderBar`, `WindowTitle`, `ToastOverlay`) around
//! a `ColumnView` on a `gio::ListStore` of `BoxedAnyObject` rows.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use async_channel::Receiver;
use async_channel::Sender;
use gtk4::ColumnView;
use gtk4::ColumnViewColumn;
use gtk4::DropDown;
use gtk4::Label;
use gtk4::ListItem;
use gtk4::ScrolledWindow;
use gtk4::SignalListItemFactory;
use gtk4::SingleSelection;
use gtk4::gio;
use gtk4::glib;
use gtk4::glib::BoxedAnyObject;
use i18n_embed_fl::fl;
use process_manager_model::ProcessId;
use process_manager_model::Signal;

use crate::command::UiCommand;
use crate::format;
use crate::i18n::language_loader;
use crate::row::ProcessRow;
use crate::start_dialog;
use crate::ui_msg::UiMsg;

/// Signals offered by the action dropdown (schema names).
const SIGNALS: &[(Signal, &str)] = &[
    (Signal::Sigterm, "SIGTERM"),
    (Signal::Sigint, "SIGINT"),
    (Signal::Sighup, "SIGHUP"),
    (Signal::Sigkill, "SIGKILL"),
    (Signal::Sigusr1, "SIGUSR_1"),
    (Signal::Sigusr2, "SIGUSR_2"),
];

/// Builds the main window and starts the message pump translating
/// [`UiMsg`]s from the client runtime into widget updates.
pub fn build(app: &adw::Application, ui: Receiver<UiMsg>, commands: Sender<UiCommand>) {
    let loader = language_loader();
    let store = gio::ListStore::new::<BoxedAnyObject>();
    let selection = SingleSelection::new(Some(store.clone()));
    let view = ColumnView::new(Some(selection.clone()));
    view.set_show_row_separators(true);
    view.set_reorderable(false);
    for column in [
        text_column(&fl!(loader, "col-id"), |row| row.id.to_string(), true),
        text_column(&fl!(loader, "col-pid"), |row| row.pid.to_string(), true),
        text_column(&fl!(loader, "col-label"), |row| row.label.clone(), false),
        text_column(&fl!(loader, "col-program"), |row| row.program.clone(), false),
        state_column(&fl!(loader, "col-state")),
        text_column(&fl!(loader, "col-uptime"), |row| format::uptime(row.spawned_at), true),
        text_column(&fl!(loader, "col-restarts"), |row| row.restarts.to_string(), true),
    ] {
        view.append_column(&column);
    }

    let scrolled = ScrolledWindow::builder().child(&view).vexpand(true).build();
    scrolled.add_css_class("card");

    let title = adw::WindowTitle::new(&fl!(loader, "window-title"), &fl!(loader, "status-connecting"));
    let refresh = icon_button("view-refresh-symbolic", &fl!(loader, "action-refresh"));
    let start_content = adw::ButtonContent::builder()
        .label(fl!(loader, "action-start"))
        .icon_name("list-add-symbolic")
        .build();
    let start_button = gtk4::Button::builder().child(&start_content).tooltip_text(fl!(loader, "action-start")).build();
    let stop = icon_button("process-stop-symbolic", &fl!(loader, "action-stop"));
    let restart = icon_button("emblem-synchronizing-symbolic", &fl!(loader, "action-restart"));
    let signal_names: Vec<&str> = SIGNALS.iter().map(|(_, name)| *name).collect();
    let signal_choice = DropDown::from_strings(&signal_names);
    let send_signal = icon_button("mail-send-symbolic", &fl!(loader, "action-signal"));
    stop.set_sensitive(false);
    restart.set_sensitive(false);
    send_signal.set_sensitive(false);
    signal_choice.set_sensitive(false);

    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&title));
    header.pack_start(&refresh);
    header.pack_start(&start_button);
    header.pack_end(&stop);
    header.pack_end(&restart);
    header.pack_end(&send_signal);
    header.pack_end(&signal_choice);

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.set_content(Some(&scrolled));

    let toast_overlay = adw::ToastOverlay::new();
    toast_overlay.set_child(Some(&toolbar));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .default_width(920)
        .default_height(440)
        .content(&toast_overlay)
        .build();

    // The daemon's start-allowlist - refreshed on every connect and
    // read by the start dialog when it opens.
    let allowlist = Rc::new(RefCell::new(Vec::<String>::new()));

    // Selection gates the action widgets.
    {
        let widgets: Vec<gtk4::Widget> = vec![
            stop.clone().upcast(),
            restart.clone().upcast(),
            send_signal.clone().upcast(),
            signal_choice.clone().upcast(),
        ];
        selection.connect_selected_item_notify(move |selection| {
            let has_selection = selection.selected_item().is_some();
            for widget in &widgets {
                widget.set_sensitive(has_selection);
            }
        });
    }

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
        start_button.connect_clicked(move |_| {
            start_dialog::open(&window, allowlist.borrow().clone(), commands.clone());
        });
    }
    {
        let commands = commands.clone();
        let selection = selection.clone();
        stop.connect_clicked(move |_| {
            if let Some(id) = selected_id(&selection) {
                let _ = commands.try_send(UiCommand::Stop(id));
            }
        });
    }
    {
        let commands = commands.clone();
        let selection = selection.clone();
        restart.connect_clicked(move |_| {
            if let Some(id) = selected_id(&selection) {
                let _ = commands.try_send(UiCommand::Restart(id));
            }
        });
    }
    {
        let commands = commands.clone();
        let selection = selection.clone();
        let signal_choice = signal_choice.clone();
        send_signal.connect_clicked(move |_| {
            let Some(id) = selected_id(&selection) else { return };
            let Some((signal, _)) = SIGNALS.get(signal_choice.selected() as usize) else {
                return;
            };
            let _ = commands.try_send(UiCommand::SendSignal(id, *signal));
        });
    }

    // Message pump: UiMsg -> widgets (runs on the GTK main context).
    {
        let store = store.clone();
        let title = title.clone();
        let toast_overlay = toast_overlay.clone();
        let allowlist = allowlist.clone();
        glib::MainContext::default().spawn_local(async move {
            while let Ok(message) = ui.recv().await {
                apply(&store, &title, &toast_overlay, &allowlist, message);
            }
        });
    }

    // Uptime cells re-render once a second: `items_changed(0, n, n)`
    // forces the factories to unbind and re-bind visible rows with
    // freshly computed text.
    glib::timeout_add_seconds_local(1, move || {
        let items = store.n_items();
        if items > 0 {
            store.items_changed(0, items, items);
        }
        glib::ControlFlow::Continue
    });

    window.present();
}

/// Applies one runtime message to the widgets.
fn apply(store: &gio::ListStore, title: &adw::WindowTitle, toast_overlay: &adw::ToastOverlay, allowlist: &RefCell<Vec<String>>, message: UiMsg) {
    let loader = language_loader();
    match message {
        UiMsg::Snapshot(processes) => {
            store.remove_all();
            for info in &processes {
                store.append(&BoxedAnyObject::new(ProcessRow::from(info)));
            }
        }
        UiMsg::Connected => title.set_subtitle(&fl!(loader, "status-connected")),
        UiMsg::AllowedCommands(commands) => *allowlist.borrow_mut() = commands,
        // A dropped session invalidates every listed row - the daemon
        // either died (list is stale) or was replaced by a new
        // instance (ids and pids no longer apply).
        UiMsg::Disconnected => {
            store.remove_all();
            title.set_subtitle(&fl!(loader, "status-disconnected", seconds = 3));
        }
        UiMsg::ActionDone(key) => {
            let text = match key {
                "status-restarted" => fl!(loader, "status-restarted"),
                "status-signal-sent" => fl!(loader, "status-signal-sent"),
                "status-started" => fl!(loader, "status-started"),
                _ => fl!(loader, "status-stopped"),
            };
            toast_overlay.add_toast(adw::Toast::new(&text));
        }
        UiMsg::Error(error) => toast_overlay.add_toast(adw::Toast::new(&fl!(loader, "status-error", error = error))),
    }
}

/// The selected row's id, if any.
fn selected_id(selection: &SingleSelection) -> Option<ProcessId> {
    selection
        .selected_item()
        .and_downcast::<BoxedAnyObject>()
        .map(|object| ProcessId::from(object.borrow::<ProcessRow>().id))
}

/// A flat icon-only header-bar button with a tooltip.
fn icon_button(icon: &str, tooltip: &str) -> gtk4::Button {
    gtk4::Button::builder().icon_name(icon).tooltip_text(tooltip).build()
}

/// A text [`ColumnViewColumn`] bound via [`SignalListItemFactory`] to
/// `render(row)` - `numeric` adds the Adwaita tabular-figures class.
fn text_column(title: &str, render: impl Fn(&ProcessRow) -> String + 'static, numeric: bool) -> ColumnViewColumn {
    let factory = SignalListItemFactory::new();
    factory.connect_setup(move |_, item| {
        if let Some(item) = item.downcast_ref::<ListItem>() {
            let label = Label::new(None);
            label.set_xalign(0.0);
            if numeric {
                label.add_css_class("numeric");
                label.add_css_class("dim-label");
            }
            item.set_child(Some(&label));
        }
    });
    let render = Rc::new(render);
    factory.connect_bind(move |_, item| {
        let Some(item) = item.downcast_ref::<ListItem>() else { return };
        let Some(object) = item.item().and_downcast::<BoxedAnyObject>() else { return };
        let row = object.borrow::<ProcessRow>();
        if let Some(label) = item.child().and_downcast::<Label>() {
            label.set_text(&render(&row));
        }
    });
    ColumnViewColumn::builder().title(title).factory(&factory).expand(true).build()
}

/// The state column renders the wire name tinted by lifecycle
/// severity (Adwaita accent classes).
fn state_column(title: &str) -> ColumnViewColumn {
    let factory = SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        if let Some(item) = item.downcast_ref::<ListItem>() {
            item.set_child(Some(&Label::new(None)));
        }
    });
    factory.connect_bind(|_, item| {
        let Some(item) = item.downcast_ref::<ListItem>() else { return };
        let Some(object) = item.item().and_downcast::<BoxedAnyObject>() else { return };
        let row = object.borrow::<ProcessRow>();
        let Some(label) = item.child().and_downcast::<Label>() else { return };
        for class in ["success", "warning", "error", "accent", "dim-label"] {
            label.remove_css_class(class);
        }
        label.add_css_class(match row.state.as_str() {
            "RUNNING" => "success",
            "STARTING" | "RESTARTING" | "WAITING" | "STOPPING" => "warning",
            "CRASHED" | "KILLED" => "error",
            _ => "dim-label",
        });
        label.set_text(&row.state);
    });
    ColumnViewColumn::builder().title(title).factory(&factory).expand(true).build()
}
