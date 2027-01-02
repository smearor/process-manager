//! Entry rows - `adw::EntryRow` contract inputs applying through
//! their apply button (`show-apply-button`).

use adw::EntryRow;
use adw::prelude::*;
use process_manager_model::InstanceId;
use process_manager_model::ProcessId;

use crate::command::UiCommand;
use crate::sidebar::context::Send;

/// `adw::EntryRow` - applies on the apply button (`show-apply-button`).
fn entry_row(title: &str) -> EntryRow {
    EntryRow::builder().title(title).show_apply_button(true).build()
}

/// Wires an [`entry_row`] to `send(|id, instance| command(id, instance, text))` on apply.
pub(crate) fn entry(title: &str, send: Send, command: impl Fn(ProcessId, Option<InstanceId>, String) -> UiCommand + 'static) -> EntryRow {
    let row = entry_row(title);
    row.connect_apply(move |row| send(&|id, instance| command(id, instance, row.text().to_string())));
    row
}
