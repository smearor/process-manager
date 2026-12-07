//! Window construction and UI message application - `ColumnView` on
//! a `gio::ListStore` of `BoxedAnyObject` rows (no GObject
//! subclassing), header-bar actions, status line.

use std::rc::Rc;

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
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Box, Button, HeaderBar, Orientation};
use i18n_embed_fl::fl;
use process_manager_model::ProcessId;
use process_manager_model::Signal;

use crate::command::UiCommand;
use crate::format;
use crate::i18n::language_loader;
use crate::row::ProcessRow;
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
pub fn build(app: &Application, ui: Receiver<UiMsg>, commands: Sender<UiCommand>) {
    let loader = language_loader();
    let store = gio::ListStore::new::<BoxedAnyObject>();
    let selection = SingleSelection::new(Some(store.clone()));
    let view = ColumnView::new(Some(selection.clone()));
    for column in [
        text_column(&fl!(loader, "col-id"), |row| row.id.to_string()),
        text_column(&fl!(loader, "col-pid"), |row| row.pid.to_string()),
        text_column(&fl!(loader, "col-label"), |row| row.label.clone()),
        text_column(&fl!(loader, "col-program"), |row| row.program.clone()),
        text_column(&fl!(loader, "col-state"), |row| row.state.clone()),
        text_column(&fl!(loader, "col-uptime"), |row| format::uptime(row.spawned_at)),
        text_column(&fl!(loader, "col-restarts"), |row| row.restarts.to_string()),
    ] {
        view.append_column(&column);
    }

    let stop = Button::with_label(&fl!(loader, "action-stop"));
    let restart = Button::with_label(&fl!(loader, "action-restart"));
    let signal_names: Vec<&str> = SIGNALS.iter().map(|(_, name)| *name).collect();
    let signal_choice = DropDown::from_strings(&signal_names);
    let send_signal = Button::with_label(&fl!(loader, "action-signal"));
    let refresh = Button::with_label(&fl!(loader, "action-refresh"));
    stop.set_sensitive(false);
    restart.set_sensitive(false);
    send_signal.set_sensitive(false);
    signal_choice.set_sensitive(false);

    let header = HeaderBar::new();
    header.pack_start(&refresh);
    header.pack_end(&stop);
    header.pack_end(&restart);
    header.pack_end(&send_signal);
    header.pack_end(&signal_choice);

    let status = Label::new(Some(&fl!(loader, "status-connecting")));
    status.set_xalign(0.0);
    status.set_margin_start(8);
    status.set_margin_end(8);
    status.set_margin_top(4);
    status.set_margin_bottom(4);

    let content = Box::new(Orientation::Vertical, 0);
    let scrolled = ScrolledWindow::builder().child(&view).vexpand(true).build();
    content.append(&scrolled);
    content.append(&gtk4::Separator::new(Orientation::Horizontal));
    content.append(&status);

    let window = ApplicationWindow::builder()
        .application(app)
        .title(fl!(loader, "window-title"))
        .default_width(860)
        .default_height(420)
        .build();
    window.set_titlebar(Some(&header));
    window.set_child(Some(&content));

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
        let status = status.clone();
        glib::MainContext::default().spawn_local(async move {
            while let Ok(message) = ui.recv().await {
                apply(&store, &status, message);
            }
        });
    }

    // Uptime cells re-render once a second: `items_changed` forces the
    // factories to re-bind visible rows with freshly computed text.
    glib::timeout_add_seconds_local(1, move || {
        let items = store.n_items();
        if items > 0 {
            store.items_changed(0, 0, items);
        }
        glib::ControlFlow::Continue
    });

    window.present();
}

/// Applies one runtime message to the widgets.
fn apply(store: &gio::ListStore, status: &Label, message: UiMsg) {
    let loader = language_loader();
    match message {
        UiMsg::Snapshot(processes) => {
            store.remove_all();
            for info in &processes {
                store.append(&BoxedAnyObject::new(ProcessRow::from(info)));
            }
        }
        UiMsg::Connected => status.set_text(&fl!(loader, "status-connected")),
        UiMsg::Disconnected => status.set_text(&fl!(loader, "status-disconnected", seconds = 3)),
        UiMsg::ActionDone(key) => status.set_text(&match key {
            "status-restarted" => fl!(loader, "status-restarted"),
            "status-signal-sent" => fl!(loader, "status-signal-sent"),
            _ => fl!(loader, "status-stopped"),
        }),
        UiMsg::Error(error) => status.set_text(&fl!(loader, "status-error", error = error)),
    }
}

/// The selected row's id, if any.
fn selected_id(selection: &SingleSelection) -> Option<ProcessId> {
    selection
        .selected_item()
        .and_downcast::<BoxedAnyObject>()
        .map(|object| ProcessId::from(object.borrow::<ProcessRow>().id))
}

/// A text [`ColumnViewColumn`] bound via [`SignalListItemFactory`] to
/// `render(row)`.
fn text_column(title: &str, render: impl Fn(&ProcessRow) -> String + 'static) -> ColumnViewColumn {
    let factory = SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        if let Some(item) = item.downcast_ref::<ListItem>() {
            item.set_child(Some(&Label::new(None)));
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
    ColumnViewColumn::builder().title(title).factory(&factory).build()
}
