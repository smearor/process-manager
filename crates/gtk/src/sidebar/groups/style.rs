//! `group-style` - the `io.smearor.Style1` contract rows: color
//! scheme, theme name (entry plus installed-theme picker) and the
//! `NamedColors` map editor, gated on the child serving the
//! interface.

use adw::ExpanderRow;
use adw::PreferencesGroup;
use adw::PreferencesRow;
use adw::prelude::*;
use gtk4::FlowBox;
use gtk4::SelectionMode;
use gtk4::ToggleButton;
use gtk4::glib::idle_add_local_once;
use process_manager_client::theme_model::ColorScheme;
use process_manager_client::theme_model::StyleProperty;
use process_manager_client::theme_model::ThemeName;
use process_manager_client::theme_model::property as theme_property;
use process_manager_model::SmearorInterface;
use smearor_commons_i18n::fl;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::rc::Rc;

use crate::command::UiCommand;
use crate::i18n::language_loader;
use crate::sidebar::context::BuildContext;
use crate::sidebar::contract_report::ContractReport;
use crate::sidebar::rows::entry::entry;
use crate::sidebar::rows::named_colors::NamedColorsEditor;
use crate::sidebar::rows::option::ToggleOption;
use crate::sidebar::rows::toggle::ToggleRow;

/// `ColorScheme` combo order.
const COLOR_SCHEMES: &[ColorScheme] = &[
    ColorScheme::Default,
    ColorScheme::PreferLight,
    ColorScheme::PreferDark,
    ColorScheme::ForceLight,
    ColorScheme::ForceDark,
];

/// Builds the `io.smearor.Style1` contract group.
pub(crate) fn build(context: &BuildContext) -> PreferencesGroup {
    let loader = language_loader();
    let send = context.send.clone();
    let updating = context.updating.clone();
    let populators = &context.populators;
    let group = PreferencesGroup::builder().title(fl!(loader, "group-style")).build();
    let color_scheme = ToggleRow::group_visual(
        &fl!(loader, "row-color-scheme"),
        &[
            ToggleOption::icon("default", "computer-symbolic"),
            ToggleOption::icon("prefer-light", "display-brightness-symbolic"),
            ToggleOption::icon("prefer-dark", "night-light-symbolic"),
            ToggleOption::icon("force-light", "weather-clear-symbolic"),
            ToggleOption::icon("force-dark", "weather-clear-night-symbolic"),
        ],
        send.clone(),
        |id, instance, index| UiCommand::SetStyle(id, instance, StyleProperty::ColorScheme(COLOR_SCHEMES[index as usize])),
    );
    populators.toggle(&color_scheme, |view| {
        view.style_config
            .and_then(|config| config.color_scheme)
            .map(|scheme| COLOR_SCHEMES.iter().position(|entry| *entry == scheme).unwrap_or(0) as u32)
            .unwrap_or(0)
    });
    let theme_name = entry(&fl!(loader, "row-theme-name"), send.clone(), |id, instance, text| {
        UiCommand::SetStyle(id, instance, StyleProperty::ThemeName(ThemeName::new(text)))
    });
    populators.push({
        let row = theme_name.clone();
        move |view| {
            row.set_text(
                view.style_config
                    .and_then(|config| config.theme_name.as_ref().map(|name| name.as_str()))
                    .unwrap_or(""),
            );
        }
    });
    // Installed GTK4 themes as one optional toggle group - themes are
    // discovered by scanning the dirs `gtk-theme-name` resolves
    // through. No active button means the current name came from the
    // entry above (or is unset).
    let themes = installed_gtk_themes();
    let theme_expander = ExpanderRow::builder()
        .title(fl!(loader, "row-themes-installed"))
        .show_enable_switch(false)
        .build();
    let theme_buttons: Rc<Vec<ToggleButton>> = Rc::new(themes.iter().map(|name| ToggleButton::with_label(name)).collect());
    for (index, button) in theme_buttons.iter().enumerate() {
        if index > 0 {
            button.set_group(theme_buttons.first());
        }
        let send = send.clone();
        let updating = updating.clone();
        let all = theme_buttons.clone();
        let name = themes[index].clone();
        button.connect_toggled(move |button| {
            if button.is_active() {
                send(&|id, instance| UiCommand::SetStyle(id, instance, StyleProperty::ThemeName(ThemeName::new(name.clone()))));
                return;
            }
            // Deactivation only clears the name if no sibling ended
            // up active - a switch deactivates before it activates,
            // and a populate pass must not emit at all.
            let suppressed = updating.get();
            let send = send.clone();
            let all = all.clone();
            idle_add_local_once(move || {
                if !suppressed && !all.iter().any(|sibling| sibling.is_active()) {
                    send(&|id, instance| UiCommand::SetStyle(id, instance, StyleProperty::ThemeName(ThemeName::default())));
                }
            });
        });
    }
    if !themes.is_empty() {
        let theme_flow = FlowBox::builder()
            .selection_mode(SelectionMode::None)
            .column_spacing(6)
            .row_spacing(6)
            .margin_top(4)
            .margin_bottom(8)
            .margin_start(12)
            .margin_end(12)
            .build();
        for button in theme_buttons.iter() {
            theme_flow.insert(button, -1);
        }
        theme_expander.add_row(&theme_flow);
        group.add(&theme_expander);
        populators.push({
            let names = themes.clone();
            let buttons = theme_buttons.clone();
            move |view| {
                let current = view.style_config.and_then(|config| config.theme_name.as_ref().map(|name| name.as_str()));
                for (button, name) in buttons.iter().zip(names.iter()) {
                    button.set_active(current == Some(name.as_str()));
                }
            }
        });
    }
    let named_colors = NamedColorsEditor::new(&fl!(loader, "row-named-colors"), send.clone());
    populators.push({
        let editor = named_colors.clone();
        move |view| {
            editor.set_map(
                view.style_config
                    .and_then(|config| config.named_colors.as_ref())
                    .map(|colors| BTreeMap::<String, String>::from(colors.clone()))
                    .unwrap_or_default(),
            );
            editor.set_known_names(view.style_report.known_color_names.iter().map(|name| name.as_str().to_string()).collect());
        }
    });
    for row in [
        color_scheme.row().upcast_ref::<PreferencesRow>(),
        theme_name.upcast_ref(),
        named_colors.widget.upcast_ref(),
    ] {
        group.add(row);
    }
    for (widget, name) in [
        (color_scheme.row().upcast_ref::<PreferencesRow>(), theme_property::COLOR_SCHEME.as_str()),
        (theme_name.upcast_ref(), theme_property::THEME_NAME.as_str()),
        (theme_expander.upcast_ref(), theme_property::THEME_NAME.as_str()),
        (named_colors.widget.upcast_ref(), theme_property::NAMED_COLORS.as_str()),
    ] {
        populators.supported(widget, name, ContractReport::Style);
    }
    populators.group_visibility(&group, SmearorInterface::Style);
    group
}

/// Names of installed GTK4 themes - dirs under the standard theme
/// search path containing a `gtk-4.0/gtk.css`, which is what
/// `gtk-theme-name` (the property the child sets) resolves through.
fn installed_gtk_themes() -> Vec<String> {
    let mut roots = vec![gtk4::glib::home_dir().join(".themes"), gtk4::glib::user_data_dir().join("themes")];
    roots.extend(gtk4::glib::system_data_dirs().iter().map(|dir| dir.join("themes")));
    let mut names = BTreeSet::new();
    for root in roots {
        let Ok(entries) = std::fs::read_dir(root) else { continue };
        for entry in entries.flatten() {
            if entry.path().join("gtk-4.0").join("gtk.css").is_file()
                && let Ok(name) = entry.file_name().into_string()
            {
                names.insert(name);
            }
        }
    }
    names.into_iter().collect()
}
