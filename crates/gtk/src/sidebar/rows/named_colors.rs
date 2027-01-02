//! `NamedColorsEditor` - an `ExpanderRow` listing one `ActionRow`
//! per `NamedColors` map entry (swatch + remove button) plus a
//! trailing add row (name entry + swatch + add button). Every
//! mutation sends the whole `name -> #rrggbb` map as
//! `StyleProperty::NamedColors`.

use crate::command::UiCommand;
use crate::i18n::language_loader;
use crate::sidebar::context::Send;
use crate::sidebar::rows::color::rgba_hex;
use adw::ActionRow;
use adw::ExpanderRow;
use adw::prelude::*;
use gtk4::Align;
use gtk4::Button;
use gtk4::DropDown;
use gtk4::Entry;
use gtk4::StringList;
use gtk4::gdk::RGBA;
use process_manager_client::theme_model::NamedColors;
use process_manager_client::theme_model::StyleProperty;
use smearor_commons_color::Color;
use smearor_commons_i18n::fl;
use smearor_dialog::SmearorColorDialogButton;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// The named-colors editor: an `ExpanderRow` listing one `ActionRow`
/// per map entry (swatch + remove button) plus a trailing add row
/// (name entry + swatch + add button). Every mutation sends the whole
/// `name -> #rrggbb` map as `StyleProperty::NamedColors`.
#[derive(Clone)]
pub(crate) struct NamedColorsEditor {
    /// The `ExpanderRow` added to the style group.
    pub widget: ExpanderRow,
    /// Current `name -> #rrggbb` contents - the wire value.
    colors: Rc<RefCell<BTreeMap<String, String>>>,
    /// The per-color rows currently inside the expander.
    color_rows: Rc<RefCell<Vec<ActionRow>>>,
    /// The trailing add row - rebuilt last so it stays at the bottom.
    add_row: ActionRow,
    /// The add row's name field - the free-text fallback shown while
    /// the child reported no `KnownColorNames` vocabulary.
    name_entry: Entry,
    /// The add row's name picker - shown instead of `name_entry` once
    /// the child declares its named-color slots.
    name_dropdown: DropDown,
    /// The vocabulary model behind `name_dropdown`.
    name_list: StringList,
    /// The add row's pending color.
    add_swatch: SmearorColorDialogButton,
    /// The guarded command emitter shared with the other rows.
    send: Send,
}

impl NamedColorsEditor {
    /// `ExpanderRow` editor for `StyleProperty::NamedColors` - replaces
    /// the `name=color,...` text entry with one row per pair.
    pub(crate) fn new(title: &str, send: Send) -> Self {
        let loader = language_loader();
        let widget = ExpanderRow::builder().title(title).show_enable_switch(false).build();
        let name_entry = Entry::builder()
            .placeholder_text(fl!(loader, "named-color-name"))
            .width_request(110)
            .valign(Align::Center)
            .build();
        let name_list = StringList::new(&[]);
        let name_dropdown = DropDown::builder()
            .model(&name_list)
            .width_request(140)
            .valign(Align::Center)
            .visible(false)
            .build();
        let add_swatch = SmearorColorDialogButton::new();
        let add_button = Button::builder()
            .icon_name("list-add-symbolic")
            .valign(Align::Center)
            .tooltip_text(fl!(loader, "action-add"))
            .build();
        add_button.add_css_class("flat");
        let add_row = ActionRow::builder().title(fl!(loader, "named-color-add")).build();
        add_row.add_suffix(&add_button);
        add_row.add_suffix(&add_swatch);
        add_row.add_suffix(&name_dropdown);
        add_row.add_suffix(&name_entry);
        let editor = Self {
            widget,
            colors: Rc::new(RefCell::new(BTreeMap::new())),
            color_rows: Rc::new(RefCell::new(Vec::new())),
            add_row,
            name_entry,
            name_dropdown,
            name_list,
            add_swatch,
            send,
        };
        add_button.connect_clicked({
            let editor = editor.clone();
            move |_| {
                let name = if editor.name_dropdown.is_visible() {
                    editor
                        .name_dropdown
                        .selected_item()
                        .and_then(|item| item.downcast::<gtk4::StringObject>().ok())
                        .map(|object| object.string().to_string())
                        .unwrap_or_default()
                } else {
                    editor.name_entry.text().trim().to_string()
                };
                let valid = !name.is_empty()
                    && name
                        .chars()
                        .enumerate()
                        .all(|(index, c)| c.is_ascii_alphabetic() || c == '-' || c == '_' || (index > 0 && c.is_ascii_digit()));
                let rgba = editor.add_swatch.rgba();
                if !valid || rgba.alpha() <= 0.0 {
                    editor.name_entry.add_css_class("error");
                    return;
                }
                editor.name_entry.remove_css_class("error");
                editor.colors.borrow_mut().insert(name, rgba_hex(&rgba));
                editor.fire();
                editor.rebuild();
                editor.name_entry.set_text("");
                editor.add_swatch.set_rgba(gtk4::gdk::RGBA::new(0.0, 0.0, 0.0, 0.0));
            }
        });
        editor.name_entry.connect_changed({
            let editor = editor.clone();
            move |_| editor.name_entry.remove_css_class("error")
        });
        editor.rebuild();
        editor
    }

    /// Replaces the map from a populate pass and rebuilds the rows.
    pub(crate) fn set_map(&self, map: BTreeMap<String, String>) {
        *self.colors.borrow_mut() = map;
        self.rebuild();
    }

    /// Swaps the add row's name control: a reported `KnownColorNames`
    /// vocabulary turns the free-text entry into a drop-down of those
    /// names; an empty or absent report keeps free text so GTK apps
    /// without the report stay editable.
    pub(crate) fn set_known_names(&self, names: Vec<String>) {
        let strings: Vec<&str> = names.iter().map(String::as_str).collect();
        self.name_list.splice(0, self.name_list.n_items(), &strings);
        let known = !names.is_empty();
        self.name_dropdown.set_visible(known);
        self.name_entry.set_visible(!known);
    }

    /// Sends the current map through the `send` guard.
    fn fire(&self) {
        let map = self.colors.borrow().clone();
        (self.send)(&|id, instance| UiCommand::SetStyle(id, instance, StyleProperty::NamedColors(NamedColors::from(map.clone()))));
    }

    /// Drops and re-adds the per-color rows; the add row goes back in
    /// last so it always trails the list.
    fn rebuild(&self) {
        for row in self.color_rows.borrow().iter() {
            self.widget.remove(row);
        }
        if self.add_row.parent().is_some() {
            self.widget.remove(&self.add_row);
        }
        let mut rows = self.color_rows.borrow_mut();
        rows.clear();
        for (name, color) in self.colors.borrow().iter() {
            let row = self.named_color_row(name, color);
            self.widget.add_row(&row);
            rows.push(row);
        }
        self.widget.add_row(&self.add_row);
    }

    /// One map entry as `ActionRow`: name and value, swatch to
    /// re-pick, remove button to drop the pair.
    fn named_color_row(&self, name: &str, color: &str) -> ActionRow {
        let row = ActionRow::builder().title(name).subtitle(color).build();
        let swatch = SmearorColorDialogButton::new();
        swatch.set_rgba(color.parse::<Color<f64>>().map(RGBA::from).unwrap_or_else(|_| RGBA::new(0.0, 0.0, 0.0, 0.0)));
        let remove = Button::builder()
            .icon_name("list-remove-symbolic")
            .valign(Align::Center)
            .tooltip_text(fl!(language_loader(), "action-remove"))
            .build();
        remove.add_css_class("flat");
        swatch.connect_notify_local(Some("rgba"), {
            let editor = self.clone();
            let name = name.to_string();
            move |button, _| {
                let hex = rgba_hex(&button.rgba());
                editor.colors.borrow_mut().insert(name.clone(), hex.clone());
                if let Some(row) = editor.color_rows.borrow().iter().find(|row| row.title() == name) {
                    row.set_subtitle(&hex);
                }
                editor.fire();
            }
        });
        remove.connect_clicked({
            let editor = self.clone();
            let name = name.to_string();
            move |_| {
                if editor.colors.borrow_mut().remove(&name).is_some() {
                    editor.fire();
                    editor.rebuild();
                }
            }
        });
        row.add_suffix(&remove);
        row.add_suffix(&swatch);
        row
    }
}
