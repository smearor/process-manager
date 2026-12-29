//! `group-presentation` - the `io.smearor.Presentation1` contract
//! rows: display mode, layer-shell options (layer, exclusive zone,
//! anchors, margins, keyboard interactivity) and workspaces, gated
//! on the child serving the interface. The read-only live state
//! (`IsLayer`/`Namespace`) shows as the group's subtitle and gates
//! the layer-only rows.

use adw::ExpanderRow;
use adw::PreferencesGroup;
use adw::SpinRow;
use adw::SwitchRow;
use adw::prelude::*;
use gtk4::Adjustment;
use process_manager_client::presentation_model::ExclusiveZone;
use process_manager_client::presentation_model::PresentationProperty;
use process_manager_client::presentation_model::property as presentation_property;
use process_manager_model::SmearorInterface;
use smearor_commons_geometry::Pixels;
use smearor_commons_i18n::fl;
use smearor_commons_layer::AnchorEdge;
use smearor_commons_layer::Anchors;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::KeyboardInteractivity;
use smearor_commons_layer::Margins;
use smearor_commons_layer::SmearorLayer;
use std::collections::BTreeMap;

use crate::command::UiCommand;
use crate::i18n::language_loader;
use crate::sidebar::context::BuildContext;
use crate::sidebar::contract_report::ContractReport;
use crate::sidebar::populate::populate_domain;
use crate::sidebar::populate::populate_group_visibility;
use crate::sidebar::populate::populate_supported;
use crate::sidebar::populate::populate_toggle;
use crate::sidebar::populate::supported_layers;
use crate::sidebar::populate::supported_modes;
use crate::sidebar::rows::toggle::ToggleRow;

/// `DisplayMode` combo order (Presentation1 `Mode`).
const DISPLAY_MODES: &[DisplayMode] = &[DisplayMode::Windowed, DisplayMode::Fullscreen, DisplayMode::Layer];
/// `KeyboardInteractivity` combo order (Presentation1).
const KEYBOARD_INTERACTIVITIES: &[KeyboardInteractivity] = &[KeyboardInteractivity::None, KeyboardInteractivity::Exclusive, KeyboardInteractivity::OnDemand];
/// `AnchorEdge` order - one child row per edge in the anchors/margins
/// expanders.
const ANCHOR_EDGES: &[AnchorEdge] = AnchorEdge::ALL.as_slice();
/// `SmearorLayer` combo order (Presentation1 `Layer`).
const SMEAROR_LAYERS: &[SmearorLayer] = &[SmearorLayer::Background, SmearorLayer::Bottom, SmearorLayer::Top, SmearorLayer::Overlay];

/// Builds the `io.smearor.Presentation1` contract group.
pub(crate) fn build(context: &BuildContext) -> PreferencesGroup {
    let loader = language_loader();
    let send = context.send.clone();
    let populators = &context.populators;
    let group = adw::PreferencesGroup::builder().title(fl!(loader, "group-presentation")).build();
    let mode = ToggleRow::group(&fl!(loader, "row-presentation-mode"), &["windowed", "fullscreen", "layer"], send.clone(), |id, index| {
        UiCommand::SetPresentation(id, PresentationProperty::Mode(DISPLAY_MODES[index as usize]))
    });
    populate_toggle(populators, &mode, |info| {
        info.config
            .presentation
            .as_ref()
            .and_then(|config| config.mode)
            .map(|mode| DISPLAY_MODES.iter().position(|entry| *entry == mode).unwrap_or(0) as u32)
            .unwrap_or(0)
    });
    let layer = ToggleRow::group(
        &fl!(loader, "row-presentation-layer"),
        &["background", "bottom", "top", "overlay"],
        send.clone(),
        |id, index| UiCommand::SetPresentation(id, PresentationProperty::Layer(SMEAROR_LAYERS[index as usize])),
    );
    populate_toggle(populators, &layer, |info| {
        info.config
            .presentation
            .as_ref()
            .and_then(|config| config.layer)
            .map(|layer| SMEAROR_LAYERS.iter().position(|entry| *entry == layer).unwrap_or(0) as u32)
            .unwrap_or(0)
    });
    let exclusive_zone = ToggleRow::boolean(&fl!(loader, "row-exclusive-zone"), send.clone(), |id, value| {
        UiCommand::SetPresentation(id, PresentationProperty::ExclusiveZone(if value { ExclusiveZone::None } else { ExclusiveZone::DontCare }))
    });
    populate_toggle(populators, &exclusive_zone, |info| {
        info.config
            .presentation
            .as_ref()
            .and_then(|config| config.exclusive_zone)
            .map(|zone| zone.as_i32() >= 0)
            .unwrap_or(false) as u32
    });
    let edge_titles: Vec<String> = ANCHOR_EDGES
        .iter()
        .map(|edge| match edge {
            AnchorEdge::Top => fl!(loader, "edge-top"),
            AnchorEdge::Bottom => fl!(loader, "edge-bottom"),
            AnchorEdge::Left => fl!(loader, "edge-left"),
            AnchorEdge::Right => fl!(loader, "edge-right"),
        })
        .collect();
    // `Anchors` - one `SwitchRow` per edge inside an expander; every
    // change sends the whole set (`Set` is replace, not merge).
    let anchors_expander = ExpanderRow::builder()
        .title(fl!(loader, "row-presentation-anchors"))
        .show_enable_switch(false)
        .build();
    let anchor_switches: Vec<SwitchRow> = ANCHOR_EDGES
        .iter()
        .zip(&edge_titles)
        .map(|(_, title)| {
            let row = SwitchRow::builder().title(title).build();
            anchors_expander.add_row(&row);
            row
        })
        .collect();
    for switch in &anchor_switches {
        switch.connect_active_notify({
            let switches = anchor_switches.clone();
            let send = send.clone();
            move |_| {
                let anchors: Anchors = ANCHOR_EDGES
                    .iter()
                    .zip(&switches)
                    .filter(|(_, row)| row.is_active())
                    .map(|(edge, _)| *edge)
                    .collect();
                send(&|id| UiCommand::SetPresentation(id, PresentationProperty::Anchors(anchors.clone())));
            }
        });
    }
    {
        let switches = anchor_switches.clone();
        populators.borrow_mut().push(Box::new(move |info| {
            for (edge, switch) in ANCHOR_EDGES.iter().zip(&switches) {
                let active = info
                    .config
                    .presentation
                    .as_ref()
                    .and_then(|config| config.anchors.as_ref())
                    .is_some_and(|anchors| anchors.contains(*edge));
                switch.set_active(active);
            }
        }));
    }
    // `Margins` - one `SpinRow` per edge; zero-margin edges stay out
    // of the map (`set_margin` gets 0 for absent edges anyway).
    let margins_expander = adw::ExpanderRow::builder()
        .title(fl!(loader, "row-presentation-margins"))
        .show_enable_switch(false)
        .build();
    let margin_spins: Vec<SpinRow> = ANCHOR_EDGES
        .iter()
        .zip(&edge_titles)
        .map(|(_, title)| {
            let adjustment = Adjustment::new(0.0, -512.0, 1024.0, 1.0, 16.0, 0.0);
            let row = SpinRow::new(Some(&adjustment), 4.0, 0);
            row.set_title(title);
            margins_expander.add_row(&row);
            row
        })
        .collect();
    for spin in &margin_spins {
        spin.connect_notify_local(Some("value"), {
            let spins = margin_spins.clone();
            let send = send.clone();
            move |_, _| {
                let margins: Margins = ANCHOR_EDGES
                    .iter()
                    .zip(&spins)
                    .filter(|(_, row)| row.value() != 0.0)
                    .map(|(edge, row)| (*edge, Pixels(row.value() as i32)))
                    .collect::<BTreeMap<_, _>>()
                    .into();
                send(&|id| UiCommand::SetPresentation(id, PresentationProperty::Margins(margins.clone())));
            }
        });
    }
    {
        let spins = margin_spins.clone();
        populators.borrow_mut().push(Box::new(move |info| {
            for (edge, spin) in ANCHOR_EDGES.iter().zip(&spins) {
                let pixels = info
                    .config
                    .presentation
                    .as_ref()
                    .and_then(|config| config.margins.as_ref())
                    .map(|margins| margins.margin(*edge).0)
                    .unwrap_or(0);
                spin.set_value(pixels as f64);
            }
        }));
    }
    let keyboard = ToggleRow::group(&fl!(loader, "row-presentation-keyboard"), &["none", "exclusive", "on-demand"], send.clone(), |id, index| {
        UiCommand::SetPresentation(id, PresentationProperty::KeyboardInteractivity(KEYBOARD_INTERACTIVITIES[index as usize]))
    });
    populate_toggle(populators, &keyboard, |info| {
        info.config
            .presentation
            .as_ref()
            .and_then(|config| config.keyboard_interactivity)
            .map(|mode| KEYBOARD_INTERACTIVITIES.iter().position(|entry| *entry == mode).unwrap_or(0) as u32)
            .unwrap_or(0)
    });
    let workspaces = ToggleRow::boolean(&fl!(loader, "row-presentation-workspaces"), send.clone(), |id, value| {
        UiCommand::SetPresentation(id, PresentationProperty::OnAllWorkspaces(value))
    });
    workspaces.row().set_subtitle(&fl!(loader, "presentation-workspaces-desired"));
    populate_toggle(populators, &workspaces, |info| {
        info.config.presentation.as_ref().and_then(|config| config.on_all_workspaces).unwrap_or(false) as u32
    });
    // The read-only live state (`IsLayer`/`Namespace`) shows as the
    // group's subtitle and gates the layer-only rows: on a toplevel
    // surface `Layer`/`ExclusiveZone` only apply after a `layer` mode
    // pick took effect.
    populators.borrow_mut().push(Box::new({
        let group = group.clone();
        let layer = layer.clone();
        let exclusive = exclusive_zone.clone();
        let anchors = anchors_expander.clone();
        let margins = margins_expander.clone();
        let keyboard = keyboard.clone();
        let workspaces = workspaces.clone();
        move |info| {
            let presentation = info.config.presentation.as_ref();
            let is_layer = info.presentation_report.is_layer.unwrap_or(false);
            let wants_layer = presentation.and_then(|config| config.mode) == Some(DisplayMode::Layer);
            let namespace = info.presentation_report.namespace.as_deref().unwrap_or("-");
            group.set_description(Some(&if is_layer {
                format!("{} {}", fl!(language_loader(), "presentation-live-layer"), namespace)
            } else {
                fl!(language_loader(), "presentation-live-toplevel")
            }));
            let layer_active = is_layer || wants_layer;
            layer.row().set_sensitive(layer_active);
            exclusive.row().set_sensitive(layer_active);
            anchors.set_sensitive(layer_active);
            margins.set_sensitive(layer_active);
            keyboard.row().set_sensitive(layer_active);
            workspaces.row().set_sensitive(layer_active);
        }
    }));
    for row in [
        mode.row().upcast_ref::<adw::PreferencesRow>(),
        layer.row().upcast_ref(),
        exclusive_zone.row().upcast_ref(),
        anchors_expander.upcast_ref(),
        margins_expander.upcast_ref(),
        keyboard.row().upcast_ref(),
        workspaces.row().upcast_ref(),
    ] {
        group.add(row);
    }
    populate_domain(populators, &mode, DISPLAY_MODES, presentation_property::MODE.as_str(), supported_modes);
    populate_domain(populators, &layer, SMEAROR_LAYERS, presentation_property::LAYER.as_str(), supported_layers);
    for (widget, name) in [
        (exclusive_zone.row().upcast_ref::<adw::PreferencesRow>(), presentation_property::EXCLUSIVE_ZONE.as_str()),
        (anchors_expander.upcast_ref(), presentation_property::ANCHORS.as_str()),
        (margins_expander.upcast_ref(), presentation_property::MARGINS.as_str()),
        (keyboard.row().upcast_ref(), presentation_property::KEYBOARD_INTERACTIVITY.as_str()),
        (workspaces.row().upcast_ref(), presentation_property::ON_ALL_WORKSPACES.as_str()),
    ] {
        populate_supported(populators, widget, name, ContractReport::Presentation);
    }
    populate_group_visibility(populators, &group, SmearorInterface::Presentation);
    group
}
