//! `group-process` - the read-only process info rows at the
//! sidebar's top, filled by `Sidebar::set_process` for orientation
//! before acting on the selection.

use adw::ActionRow;
use adw::PreferencesGroup;
use adw::prelude::*;
use gtk4::Label;
use gtk4::pango::EllipsizeMode;
use smearor_commons_i18n::fl;

use crate::i18n::language_loader;

/// The read-only process-info rows shown at the sidebar's top;
/// `values` mirrors the `col-*` column order (id, pid, label,
/// program, state, uptime, restarts).
pub(crate) struct InfoGroup {
    /// The preferences group - insensitive without a selection.
    pub group: PreferencesGroup,
    /// The value labels in `col-*` order.
    pub values: Vec<Label>,
}

/// Builds the info group; insensitive until a selection lands.
pub(crate) fn build() -> InfoGroup {
    let loader = language_loader();
    let group = PreferencesGroup::builder().title(fl!(loader, "group-process")).build();
    let mut values = Vec::new();
    for title in [
        fl!(loader, "col-id"),
        fl!(loader, "col-pid"),
        fl!(loader, "col-label"),
        fl!(loader, "col-program"),
        fl!(loader, "col-state"),
        fl!(loader, "col-uptime"),
        fl!(loader, "col-restarts"),
    ] {
        let value = Label::builder().selectable(true).ellipsize(EllipsizeMode::End).build();
        let row = ActionRow::builder().title(title).build();
        row.add_suffix(&value);
        group.add(&row);
        values.push(value);
    }
    group.set_sensitive(false);
    InfoGroup { group, values }
}
