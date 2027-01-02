//! `ToggleRow` - a contract row rendered as a linked group of
//! `gtk4::ToggleButton`s. Every boolean and enum option uses this
//! instead of a switch or dropdown, so the current value is always
//! visible at a glance.

use adw::ActionRow;
use adw::prelude::*;
use gtk4::Align;
use gtk4::Orientation;
use gtk4::ToggleButton;
use gtk4::glib::idle_add_local_once;
use process_manager_model::InstanceId;
use process_manager_model::ProcessId;
use smearor_commons_i18n::fl;
use std::rc::Rc;

use crate::command::UiCommand;
use crate::i18n::language_loader;
use crate::sidebar::context::Send;
use crate::sidebar::rows::option::ToggleOption;

/// A contract row rendered as a linked group of `gtk4::ToggleButton`s.
/// Every boolean and enum option uses this instead of a switch or
/// dropdown, so the current value is always visible at a glance.
#[derive(Clone)]
pub(crate) struct ToggleRow {
    /// The `ActionRow` added to its `PreferencesGroup`.
    pub widget: ActionRow,
    /// The option buttons in index order; grouped so exactly one is
    /// active at a time.
    pub buttons: Vec<ToggleButton>,
}

impl ToggleRow {
    /// `ToggleRow` over `options` in `orientation`, wired to
    /// `send(|id, instance| command(id, instance, index))`.
    pub(crate) fn new(
        title: &str,
        orientation: Orientation,
        options: &[ToggleOption],
        send: Send,
        command: impl Fn(ProcessId, Option<InstanceId>, u32) -> UiCommand + 'static,
    ) -> Self {
        let widget = ActionRow::builder().title(title).build();
        let group_box = gtk4::Box::new(orientation, 0);
        group_box.add_css_class("linked");
        group_box.set_valign(Align::Center);
        let command = Rc::new(command);
        let mut buttons = Vec::new();
        for (index, option) in options.iter().enumerate() {
            let button = match &option.child {
                Some(child) => {
                    let button = ToggleButton::new();
                    button.set_child(Some(child));
                    button.set_tooltip_text(Some(option.label));
                    button
                }
                None => ToggleButton::with_label(option.label),
            };
            if let Some(first) = buttons.first() {
                button.set_group(Some(first));
            }
            let send = send.clone();
            let command = command.clone();
            button.connect_toggled(move |button| {
                if button.is_active() {
                    send(&|id, instance| command(id, instance, index as u32));
                    return;
                }
                // A grouped ToggleButton can leave the group with no
                // active option when the user clicks the active one;
                // re-activate on idle once the sibling state settled.
                let button = button.clone();
                idle_add_local_once(move || {
                    let mut child = button.parent().and_then(|parent| parent.first_child());
                    let mut any_active = false;
                    while let Some(sibling) = child {
                        if sibling.downcast_ref::<ToggleButton>().is_some_and(|entry| entry.is_active()) {
                            any_active = true;
                            break;
                        }
                        child = sibling.next_sibling();
                    }
                    if !any_active {
                        button.set_active(true);
                    }
                });
            });
            buttons.push(button);
        }
        for button in &buttons {
            group_box.append(button);
        }
        widget.add_suffix(&group_box);
        Self { widget, buttons }
    }

    /// `ToggleRow` over text `items` wired to `send(|id, instance| command(id, instance, index))`.
    /// Groups with more than four options stack vertically so every
    /// button keeps a readable width in the 360px sidebar.
    pub(crate) fn group(title: &str, items: &[&str], send: Send, command: impl Fn(ProcessId, Option<InstanceId>, u32) -> UiCommand + 'static) -> Self {
        let orientation = if items.len() > 4 { Orientation::Vertical } else { Orientation::Horizontal };
        let options: Vec<ToggleOption> = items.iter().map(|label| ToggleOption::text(label)).collect();
        Self::new(title, orientation, &options, send, command)
    }

    /// Icon/glyph-bearing `ToggleRow`, always horizontal.
    pub(crate) fn group_visual(
        title: &str,
        options: &[ToggleOption],
        send: Send,
        command: impl Fn(ProcessId, Option<InstanceId>, u32) -> UiCommand + 'static,
    ) -> Self {
        Self::new(title, Orientation::Horizontal, options, send, command)
    }

    /// Boolean contract row - a two-option [`group`] labelled
    /// `choice-off`/`choice-on`, wired to `command(id, instance, enabled)`.
    pub(crate) fn boolean(title: &str, send: Send, command: impl Fn(ProcessId, Option<InstanceId>, bool) -> UiCommand + 'static) -> Self {
        let loader = language_loader();
        let off = fl!(loader, "choice-off");
        let on = fl!(loader, "choice-on");
        Self::group(title, &[off.as_str(), on.as_str()], send, move |id, instance, index| command(id, instance, index == 1))
    }

    /// The widget to add to a `PreferencesGroup`.
    pub(crate) fn row(&self) -> &ActionRow {
        &self.widget
    }
}
