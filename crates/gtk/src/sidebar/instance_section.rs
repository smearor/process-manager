//! `InstanceSection` - one named instance's contract slice in the
//! sidebar: a header group plus the four contract groups, built
//! against a `BuildContext` that stamps `Some(id)` into every
//! command and populate hold.

use crate::command::UiCommand;
use crate::i18n::language_loader;
use crate::sidebar::context::BuildContext;
use crate::sidebar::context::PopulateHold;
use crate::sidebar::context::sender;
use crate::sidebar::groups::presentation;
use crate::sidebar::groups::rotation;
use crate::sidebar::groups::style;
use crate::sidebar::groups::surface;
use crate::sidebar::populate::Populators;
use adw::PreferencesGroup;
use adw::PreferencesPage;
use adw::prelude::*;
use async_channel::Sender;
use process_manager_model::ContractInstance;
use process_manager_model::ProcessId;
use smearor_commons_i18n::fl;
use std::cell::Cell;
use std::rc::Rc;

/// One named instance's section - the four contract groups get their
/// own `Populators` and a `send` stamping `Some(id)`, so writes land
/// on the instance endpoint and the populate hold keys on it.
pub(crate) struct InstanceSection {
    /// The instance-stamping context - rows read `send`/`populators`
    /// from it exactly like the canonical groups.
    pub context: BuildContext,
    /// The header group - the instance id plus its served interfaces.
    pub header: PreferencesGroup,
    /// The four contract groups, in canonical build order.
    pub groups: Vec<PreferencesGroup>,
}

impl InstanceSection {
    /// Builds the section for the live `instance`; each contract
    /// group still gates itself on `view.capabilities`, so an
    /// instance serving only Surface1 shows only that group.
    pub(crate) fn build(
        commands: &Sender<UiCommand>,
        selected: &Rc<Cell<Option<ProcessId>>>,
        updating: &Rc<Cell<bool>>,
        populate_hold: &PopulateHold,
        live: &ContractInstance,
    ) -> Self {
        let loader = language_loader();
        let context = BuildContext {
            send: sender(commands, selected, updating, populate_hold, Some(live.id.clone())),
            instance: Some(live.id.clone()),
            updating: updating.clone(),
            populators: Populators::new(),
        };
        let interfaces = live.capabilities.iter().map(|interface| interface.dbus_name()).collect::<Vec<_>>().join(", ");
        let header = PreferencesGroup::builder()
            .title(fl!(loader, "instance-section", instance = live.id.as_str()))
            .description(&interfaces)
            .build();
        let groups = vec![
            rotation::build(&context),
            style::build(&context),
            surface::build(&context),
            presentation::build(&context),
        ];
        Self { context, header, groups }
    }

    /// Adds the section's widgets to `page` (header first).
    pub(crate) fn add_to(&self, page: &PreferencesPage) {
        page.add(&self.header);
        for group in &self.groups {
            page.add(group);
        }
    }

    /// Removes the section's widgets from `page`.
    pub(crate) fn remove_from(&self, page: &PreferencesPage) {
        page.remove(&self.header);
        for group in &self.groups {
            page.remove(group);
        }
    }
}
