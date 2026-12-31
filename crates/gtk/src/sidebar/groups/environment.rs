//! `group-environment` - the selected process's configured
//! environment variables (`ProcessConfig.env`, the extras the daemon
//! merges into the spawned environment), one read-only row per
//! `NAME=value` pair; the group hides while nothing is selected or
//! the process declares no extras.

use adw::ActionRow;
use adw::PreferencesGroup;
use adw::prelude::*;
use gtk4::Label;
use gtk4::pango::EllipsizeMode;
use smearor_commons_i18n::fl;
use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::i18n::language_loader;

/// The read-only environment-variable rows below the process info;
/// hidden while the selected process declares no extras.
pub(crate) struct EnvironmentGroup {
    /// The preferences group - hidden while the map is empty.
    pub group: PreferencesGroup,
    /// The per-variable rows currently inside the group.
    rows: RefCell<Vec<ActionRow>>,
}

impl EnvironmentGroup {
    /// Replaces the listed variables with `env`'s `NAME -> value`
    /// rows; an empty or absent map empties and hides the group.
    pub(crate) fn set_map(&self, env: Option<BTreeMap<String, String>>) {
        let mut rows = self.rows.borrow_mut();
        for row in rows.drain(..) {
            self.group.remove(&row);
        }
        let env = env.unwrap_or_default();
        for (name, value) in &env {
            let label = Label::builder().selectable(true).ellipsize(EllipsizeMode::End).build();
            label.set_text(value);
            let row = ActionRow::builder().title(name).build();
            row.add_suffix(&label);
            self.group.add(&row);
            rows.push(row);
        }
        self.group.set_visible(!env.is_empty());
    }

    /// Builds the environment group; hidden until a selection with a
    /// non-empty `env` lands.
    pub(crate) fn build() -> EnvironmentGroup {
        let loader = language_loader();
        let group = PreferencesGroup::builder().title(fl!(loader, "group-environment")).visible(false).build();
        EnvironmentGroup {
            group,
            rows: RefCell::new(Vec::new()),
        }
    }
}
