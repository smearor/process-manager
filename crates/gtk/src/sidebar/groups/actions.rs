//! `group-actions` - the process controls (restart / stop / signal),
//! scoped to the selected process through the same `send` guard as
//! the contract rows.

use adw::ActionRow;
use adw::ButtonContent;
use adw::PreferencesGroup;
use adw::prelude::*;
use gtk4::Align;
use gtk4::Button;
use gtk4::Orientation;
use gtk4::ToggleButton;
use process_manager_model::Signal;
use smearor_commons_i18n::fl;

use crate::command::UiCommand;
use crate::i18n::language_loader;
use crate::sidebar::context::BuildContext;

/// Signals offered by the action group's choice: the horizontal
/// group carries `short_name()`, the tooltip keeps `name()`.
const SIGNALS: &[Signal] = &[
    Signal::Sigterm,
    Signal::Sigint,
    Signal::Sighup,
    Signal::Sigkill,
    Signal::Sigusr1,
    Signal::Sigusr2,
];

/// The process-action group plus the controls `set_process` gates
/// per selection - restart stays sensitive only for managed
/// processes (externals have no spawn config to respawn from).
pub(crate) struct ActionsGroup {
    /// The preferences group - insensitive without a selection.
    pub group: PreferencesGroup,
    /// The restart button - insensitive while an external is
    /// selected.
    pub restart: Button,
}

impl ActionsGroup {
    /// Builds the process-action group; insensitive until a selection
    /// lands.
    pub(crate) fn build(context: &BuildContext) -> ActionsGroup {
        let loader = language_loader();
        let send = context.send.clone();
        let group = PreferencesGroup::builder().title(fl!(loader, "group-actions")).build();
        let restart = Button::builder()
            .child(
                &ButtonContent::builder()
                    .icon_name("emblem-synchronizing-symbolic")
                    .label(fl!(loader, "action-restart"))
                    .build(),
            )
            .valign(Align::Center)
            .build();
        let stop = Button::builder()
            .child(
                &ButtonContent::builder()
                    .icon_name("process-stop-symbolic")
                    .label(fl!(loader, "action-stop"))
                    .build(),
            )
            .valign(Align::Center)
            .build();
        stop.add_css_class("destructive-action");
        {
            let send = send.clone();
            restart.connect_clicked(move |_| send(&|id, _| UiCommand::Restart(id)));
        }
        {
            let send = send.clone();
            stop.connect_clicked(move |_| send(&|id, _| UiCommand::Stop(id)));
        }
        let process_row = ActionRow::builder().title(fl!(loader, "row-process")).build();
        process_row.add_suffix(&restart);
        process_row.add_suffix(&stop);
        group.add(&process_row);

        // The signal choice only parametrizes the send button - unlike the
        // contract toggles it must not fire on selection.
        let signal_box = gtk4::Box::new(Orientation::Horizontal, 0);
        signal_box.add_css_class("linked");
        signal_box.set_valign(Align::Center);
        let mut signal_buttons = Vec::new();
        for signal in SIGNALS {
            let button = ToggleButton::with_label(signal.short_name());
            button.set_tooltip_text(Some(signal.name()));
            if let Some(first) = signal_buttons.first() {
                button.set_group(Some(first));
            }
            signal_buttons.push(button);
        }
        if let Some(first) = signal_buttons.first() {
            first.set_active(true);
        }
        for button in &signal_buttons {
            signal_box.append(button);
        }
        let signal_send = Button::builder()
            .icon_name("mail-send-symbolic")
            .valign(Align::Center)
            .tooltip_text(fl!(loader, "action-send-signal"))
            .build();
        {
            let send = send.clone();
            signal_send.connect_clicked(move |_| {
                let index = signal_buttons.iter().position(|button| button.is_active()).unwrap_or(0);
                send(&|id, _| UiCommand::SendSignal(id, SIGNALS[index]));
            });
        }
        let signal_row = ActionRow::builder().title(fl!(loader, "action-signal")).build();
        signal_row.add_suffix(&signal_box);
        signal_row.add_suffix(&signal_send);
        group.add(&signal_row);
        group.set_sensitive(false);
        ActionsGroup { group, restart }
    }
}
