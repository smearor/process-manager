//! The start dialog - an `adw::Dialog` offering the known programs
//! (`.desktop` entries merged with the daemon's allowlist) plus
//! free-form fields for command, arguments, environment and label.

use adw::Dialog;
use adw::EntryRow;
use adw::HeaderBar;
use adw::PreferencesGroup;
use adw::ToolbarView;
use adw::prelude::*;
use async_channel::Sender;
use gtk4::Align;
use gtk4::Box;
use gtk4::Button;
use gtk4::Image;
use gtk4::Label as GtkLabel;
use gtk4::ListBox;
use gtk4::ListBoxRow;
use gtk4::Orientation;
use gtk4::ScrolledWindow;
use gtk4::SearchEntry;
use gtk4::SelectionMode;
use gtk4::Widget;
use gtk4::gio::ListStore;
use gtk4::glib::BoxedAnyObject;
use process_manager_model::Label;
use process_manager_model::ProfileName;
use process_manager_model::StartProcessArgs;
use smearor_commons_i18n::fl;
use std::collections::HashMap;
use std::path::Path;

use crate::command::UiCommand;
use crate::contract_service::ContractService;
use crate::i18n::language_loader;
use crate::programs::KnownProgram;
use crate::programs::merge_allowed_commands;
use crate::programs::scan_desktop_entries;

/// Opens the modal start dialog on `parent` - rescanning the desktop
/// entries on every open so newly installed applications show up.
/// `allowed` is the daemon's `allowed_commands` allowlist; `contract`
/// mirrors the window's rotation into the dialog when set.
pub fn open(parent: &impl IsA<Widget>, allowed: Vec<String>, commands: Sender<UiCommand>, contract: Option<&ContractService>) {
    let loader = language_loader();
    let mut entries = scan_desktop_entries();
    merge_allowed_commands(&mut entries, &allowed);
    let programs = ListStore::new::<BoxedAnyObject>();
    for program in entries {
        programs.append(&BoxedAnyObject::new(program));
    }

    let search = SearchEntry::builder().placeholder_text(fl!(loader, "start-search")).build();
    let program_list = ListBox::builder().selection_mode(SelectionMode::Single).build();
    program_list.add_css_class("boxed-list");
    program_list.bind_model(Some(&programs), |object| {
        let program = object.downcast_ref::<BoxedAnyObject>().unwrap().borrow::<KnownProgram>().clone();
        program_row(&program).upcast()
    });

    let label_row = field_row(&fl!(loader, "start-field-label"));
    let command_row = field_row(&fl!(loader, "start-field-command"));
    let args_row = field_row(&fl!(loader, "start-field-args"));
    let env_row = field_row(&fl!(loader, "start-field-env"));
    // The contract profile resolved at spawn - empty means none;
    // invalid names mark the row and block the send.
    let profile_row = field_row(&fl!(loader, "start-field-profile"));
    profile_row.connect_changed(|row| {
        if row.text().is_empty() || ProfileName::new(row.text().as_str()).is_ok() {
            row.remove_css_class("error");
        } else {
            row.add_css_class("error");
        }
    });

    // Selecting a known program pre-fills the form - every field
    // stays editable afterwards (free-form start).
    {
        let label_row = label_row.clone();
        let command_row = command_row.clone();
        let args_row = args_row.clone();
        let programs = programs.clone();
        program_list.connect_row_selected(move |_, row| {
            let Some(index) = row.map(|row| row.index()) else { return };
            if index < 0 {
                return;
            }
            let Some(object) = programs.item(index as u32).and_downcast::<BoxedAnyObject>() else {
                return;
            };
            let program = object.borrow::<KnownProgram>();
            command_row.set_text(&program.command);
            args_row.set_text(&program.args.join(" "));
            if label_row.text().is_empty() {
                label_row.set_text(&program.name);
            }
        });
    }
    {
        let programs = programs.clone();
        let program_list = program_list.clone();
        search.connect_search_changed(move |search| {
            let needle = search.text().to_lowercase();
            let programs = programs.clone();
            program_list.set_filter_func(move |row| {
                if needle.is_empty() {
                    return true;
                }
                let Some(object) = programs.item(row.index() as u32).and_downcast::<BoxedAnyObject>() else {
                    return false;
                };
                let program = object.borrow::<KnownProgram>();
                program.name.to_lowercase().contains(&needle) || program.command.to_lowercase().contains(&needle)
            });
        });
    }

    let cancel = Button::with_label(&fl!(loader, "start-cancel"));
    let start = Button::builder()
        .child(
            &adw::ButtonContent::builder()
                .label(fl!(loader, "start-run"))
                .icon_name("media-playback-start-symbolic")
                .build(),
        )
        .sensitive(false)
        .build();
    start.add_css_class("suggested-action");
    {
        let start = start.clone();
        command_row.connect_changed(move |row| start.set_sensitive(!row.text().trim().is_empty()));
    }

    let dialog = Dialog::builder()
        .title(fl!(loader, "start-title"))
        .content_width(480)
        .content_height(560)
        .build();
    let header = HeaderBar::new();
    let toolbar = ToolbarView::new();
    toolbar.add_top_bar(&header);
    {
        let dialog = dialog.clone();
        cancel.connect_clicked(move |_| {
            dialog.close();
        });
    }
    {
        let dialog = dialog.clone();
        let label_row = label_row.clone();
        let command_row = command_row.clone();
        let args_row = args_row.clone();
        let env_row = env_row.clone();
        let profile_row = profile_row.clone();
        start.connect_clicked(move |_| {
            if let Some(command) = read_command(&label_row, &command_row, &args_row, &env_row, &profile_row) {
                let _ = commands.try_send(command);
                dialog.close();
            }
        });
    }

    let buttons = Box::new(Orientation::Horizontal, 8);
    buttons.set_halign(Align::End);
    buttons.append(&cancel);
    buttons.append(&start);

    let program_group = PreferencesGroup::new();
    program_group.add(&search);
    let scrolled = ScrolledWindow::builder().child(&program_list).min_content_height(200).build();
    program_group.add(&scrolled);
    program_group.set_margin_top(6);

    let form_group = PreferencesGroup::new();
    form_group.add(&label_row);
    form_group.add(&command_row);
    form_group.add(&args_row);
    form_group.add(&env_row);
    form_group.add(&profile_row);
    form_group.set_margin_top(6);

    let content = Box::new(Orientation::Vertical, 8);
    content.set_margin_start(12);
    content.set_margin_end(12);
    content.set_margin_top(12);
    content.set_margin_bottom(12);
    content.append(&program_group);
    content.append(&form_group);
    content.append(&buttons);
    toolbar.set_content(Some(&content));
    dialog.set_child(Some(&toolbar));
    if let Some(contract) = contract {
        contract.wrap_dialog(&dialog);
    }
    dialog.present(Some(parent));
}

/// One Adwaita form row: an `EntryRow` whose title labels the field.
fn field_row(title: &str) -> EntryRow {
    EntryRow::builder().title(title).build()
}

/// A program list row - themed icon plus name and command line.
fn program_row(program: &KnownProgram) -> ListBoxRow {
    let icon = Image::from_icon_name(program.icon.as_deref().unwrap_or("application-x-executable-symbolic"));
    icon.set_pixel_size(24);
    let name = GtkLabel::builder().label(&program.name).xalign(0.0).build();
    name.add_css_class("heading");
    let command_line = GtkLabel::builder()
        .label(format!("{} {}", program.command, program.args.join(" ")).trim())
        .xalign(0.0)
        .build();
    command_line.add_css_class("dim-label");
    let text = Box::new(Orientation::Vertical, 2);
    text.append(&name);
    text.append(&command_line);
    let row_box = Box::new(Orientation::Horizontal, 8);
    row_box.set_margin_start(6);
    row_box.set_margin_end(6);
    row_box.set_margin_top(6);
    row_box.set_margin_bottom(6);
    row_box.append(&icon);
    row_box.append(&text);
    ListBoxRow::builder().child(&row_box).build()
}

/// Reads the form into a [`UiCommand::Start`] - `None` when the
/// command is empty or the profile name is invalid; the label
/// defaults to the command's file name.
fn read_command(label: &EntryRow, command: &EntryRow, args: &EntryRow, env: &EntryRow, profile: &EntryRow) -> Option<UiCommand> {
    let command_text = command.text().trim().to_string();
    if command_text.is_empty() {
        return None;
    }
    let profile_text = profile.text().trim().to_string();
    let contract_profile = if profile_text.is_empty() {
        None
    } else {
        // The row's error styling already marked it - the send just
        // refuses until the name validates.
        Some(ProfileName::new(profile_text).ok()?)
    };
    let label_text = label.text().trim().to_string();
    let label = if label_text.is_empty() {
        Path::new(&command_text)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or(command_text.clone())
    } else {
        label_text
    };
    let args_text = args.text();
    let env: HashMap<String, String> = env
        .text()
        .split_whitespace()
        .filter_map(|pair| pair.split_once('=').map(|(key, value)| (key.to_string(), value.to_string())))
        .collect();
    Some(UiCommand::Start {
        label: Label::from(label),
        input: std::boxed::Box::new(StartProcessArgs {
            command: command_text,
            args: (!args_text.trim().is_empty()).then(|| args_text.split_whitespace().map(str::to_string).collect()),
            env: (!env.is_empty()).then_some(env),
            contract_profile,
            ..Default::default()
        }),
    })
}
