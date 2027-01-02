//! `group-profiles` - the contract-profile group above the contract
//! groups: an `ExpanderRow` listing the selected process label's
//! stored profiles in a `DropDown`, with apply/delete buttons and a
//! save entry capturing the selected process's desired contract
//! state. `set_label` (driven by `Sidebar::set_process`) triggers the
//! `FetchProfiles` round-trip; `set_profiles` fills the dropdown.

use adw::ActionRow;
use adw::EntryRow;
use adw::ExpanderRow;
use adw::PreferencesGroup;
use adw::prelude::*;
use async_channel::Sender;
use gtk4::Align;
use gtk4::Button;
use gtk4::DropDown;
use gtk4::StringList;
use process_manager_model::ContractProfile;
use process_manager_model::Label;
use process_manager_model::ProfileName;
use smearor_commons_i18n::fl;
use std::cell::RefCell;
use std::rc::Rc;

use crate::command::UiCommand;
use crate::i18n::language_loader;
use crate::sidebar::context::BuildContext;

/// The contract-profile group; the expander holds the profile
/// `DropDown`, apply/delete buttons and the save-name entry. Its
/// content is driven by the selected process's label - `set_label`
/// fetches, `set_profiles` renders.
pub(crate) struct ProfilesGroup {
    /// The preferences group - always visible; insensitive without
    /// a selection.
    pub group: PreferencesGroup,
    /// The selected process's label - doubles as the profile's
    /// application directory.
    label: Rc<RefCell<Option<Label>>>,
    /// The dropdown's `ProfileName`s parallel to the `StringList`
    /// model - the selection index maps onto this list.
    names: Rc<RefCell<Vec<ProfileName>>>,
    /// The profile dropdown.
    dropdown: DropDown,
    /// Applies the selected profile to the label - sensitive only
    /// while a profile is listed.
    apply: Button,
    /// Deletes the selected profile - sensitive only while a
    /// profile is listed.
    delete: Button,
    /// The channel a changed label pushes `FetchProfiles` onto -
    /// reads bypass the populate-hold `send` guard.
    commands: Sender<UiCommand>,
}

impl ProfilesGroup {
    /// Builds the profiles group; `commands` carries the
    /// `FetchProfiles` reads, `context.send` the mutations.
    pub(crate) fn build(context: &BuildContext, commands: &Sender<UiCommand>) -> ProfilesGroup {
        let loader = language_loader();
        let label = Rc::new(RefCell::new(None::<Label>));
        let names = Rc::new(RefCell::new(Vec::<ProfileName>::new()));

        let group = PreferencesGroup::builder().title(fl!(loader, "group-profiles")).build();
        let expander = ExpanderRow::builder().title(fl!(loader, "row-profiles")).build();
        group.add(&expander);

        let dropdown = DropDown::builder().model(&StringList::new(&[])).valign(Align::Center).build();
        let apply = Button::builder()
            .icon_name("emblem-ok-symbolic")
            .valign(Align::Center)
            .tooltip_text(fl!(loader, "action-apply-profile"))
            .sensitive(false)
            .build();
        let delete = Button::builder()
            .icon_name("user-trash-symbolic")
            .valign(Align::Center)
            .tooltip_text(fl!(loader, "action-delete-profile"))
            .sensitive(false)
            .build();
        delete.add_css_class("destructive-action");

        {
            let send = context.send.clone();
            let label = label.clone();
            let names = names.clone();
            let dropdown = dropdown.clone();
            apply.connect_clicked(move |_| {
                let Some(label) = label.borrow().clone() else { return };
                let Some(name) = names.borrow().get(dropdown.selected() as usize).cloned() else {
                    return;
                };
                send(&|_id, _| UiCommand::ApplyContractProfile {
                    label: label.clone(),
                    name: name.clone(),
                });
            });
        }
        {
            let send = context.send.clone();
            let label = label.clone();
            let names = names.clone();
            let dropdown = dropdown.clone();
            delete.connect_clicked(move |_| {
                let Some(label) = label.borrow().clone() else { return };
                let Some(name) = names.borrow().get(dropdown.selected() as usize).cloned() else {
                    return;
                };
                send(&|_id, _| UiCommand::DeleteContractProfile {
                    label: label.clone(),
                    name: name.clone(),
                });
            });
        }
        // Applying or deleting through `send` also bumps the populate
        // hold - a mid-apply snapshot fetch must not revert the rows
        // while the properties funnel through.
        let profile_row = ActionRow::builder().title(fl!(loader, "row-profile")).build();
        profile_row.add_suffix(&dropdown);
        profile_row.add_suffix(&apply);
        profile_row.add_suffix(&delete);
        expander.add_row(&profile_row);

        let save_row = EntryRow::builder().title(fl!(loader, "row-save-profile")).show_apply_button(true).build();
        {
            let send = context.send.clone();
            save_row.connect_apply(move |row| {
                let Ok(name) = ProfileName::new(row.text().as_str()) else {
                    row.add_css_class("error");
                    return;
                };
                row.remove_css_class("error");
                send(&|id, _| UiCommand::SaveContractProfile { id, name: name.clone() });
            });
        }
        expander.add_row(&save_row);

        group.set_sensitive(false);
        ProfilesGroup {
            group,
            label,
            names,
            dropdown,
            apply,
            delete,
            commands: commands.clone(),
        }
    }

    /// Remembers the selected process's label and fetches its profile
    /// list; `None` clears the dropdown and insensitivates the group.
    pub(crate) fn set_label(&self, label: Option<Label>) {
        if *self.label.borrow() == label {
            return;
        }
        *self.label.borrow_mut() = label.clone();
        self.group.set_sensitive(label.is_some());
        match label {
            Some(label) => {
                let _ = self.commands.try_send(UiCommand::FetchProfiles(label));
            }
            None => self.set_profiles(&[]),
        }
    }

    /// Fills the dropdown from a fetched profile list - the
    /// `UiMsg::Profiles` handler calls it once the echoed application
    /// matched the stored label. Apply/delete gate on there being a
    /// selectable profile.
    pub(crate) fn set_profiles(&self, profiles: &[ContractProfile]) {
        let strings: Vec<&str> = profiles.iter().map(|profile| profile.name.as_str()).collect();
        *self.names.borrow_mut() = profiles.iter().map(|profile| profile.name.clone()).collect();
        self.dropdown.set_model(Some(&StringList::new(&strings)));
        self.dropdown.set_selected(0);
        let selectable = !profiles.is_empty();
        self.apply.set_sensitive(selectable);
        self.delete.set_sensitive(selectable);
    }

    /// The label string a `UiMsg::Profiles` reply must echo to be
    /// applied - guards the dropdown against a stale fetch landing
    /// after a reselection.
    pub(crate) fn application(&self) -> Option<String> {
        self.label.borrow().as_ref().map(|label| label.as_str().to_string())
    }
}
