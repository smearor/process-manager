//! The populate registry - every row pushes a `ProcessInfo -> ()`
//! closure here at build time; `Sidebar::apply` runs them all under
//! the `updating` guard so widget writes never echo back as
//! commands.

use adw::PreferencesGroup;
use adw::PreferencesRow;
use adw::prelude::*;
use process_manager_model::ProcessInfo;
use process_manager_model::SmearorInterface;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::SmearorLayer;
use std::cell::RefCell;
use std::rc::Rc;

use crate::sidebar::contract_report::ContractReport;
use crate::sidebar::contract_report::supported_names;
use crate::sidebar::rotation_backend::ReportRotationBackend;
use crate::sidebar::rows::slider::SliderRow;
use crate::sidebar::rows::toggle::ToggleRow;

/// The per-row `ProcessInfo -> widget` applier list, run on every
/// `apply`.
pub(crate) type Populators = RefCell<Vec<Box<dyn Fn(&ProcessInfo)>>>;

/// Registers a `ToggleRow` populate closure - `read` returns the
/// active option index.
pub(crate) fn populate_toggle(populators: &Populators, row: &ToggleRow, read: impl Fn(&ProcessInfo) -> u32 + 'static) {
    let buttons = row.buttons.clone();
    populators.borrow_mut().push(Box::new(move |info| {
        if let Some(button) = buttons.get(read(info) as usize) {
            button.set_active(true);
        }
    }));
}

/// Registers a `SliderRow` populate closure.
pub(crate) fn populate_slider(populators: &Populators, row: &SliderRow, read: impl Fn(&ProcessInfo) -> f64 + 'static) {
    let scale = row.scale.clone();
    populators.borrow_mut().push(Box::new(move |info| scale.set_value(read(info))));
}

/// Feeds a `ReportRotationBackend` from the populate pass - the only
/// change signal report-backed controls have; `apply` mirrors the
/// snapshot and fires the controls' armed `watch` callbacks.
pub(crate) fn populate_backend(populators: &Populators, backend: &Rc<ReportRotationBackend>) {
    let backend = backend.clone();
    populators.borrow_mut().push(Box::new(move |info| backend.apply(info)));
}

/// `SupportedProperties` gating: an empty list means no report has
/// landed yet, so the row stays visible until a report names a set
/// the property is absent from.
pub(crate) fn property_supported(supported: &[String], name: &str) -> bool {
    supported.is_empty() || supported.iter().any(|entry| entry == name)
}

/// Registers a `SupportedProperties` visibility populator on a row -
/// the row hides once a report excludes its D-Bus property name.
pub(crate) fn populate_supported(populators: &Populators, widget: &PreferencesRow, name: &'static str, report: ContractReport) {
    let widget = widget.clone();
    populators.borrow_mut().push(Box::new(move |info| {
        widget.set_visible(property_supported(supported_names(info, report), name));
    }));
}

/// `PresentationReport::supported_modes` for `populate_domain`.
pub(crate) fn supported_modes(info: &ProcessInfo) -> &[DisplayMode] {
    &info.presentation_report.supported_modes
}

/// `PresentationReport::supported_layers` for `populate_domain`.
pub(crate) fn supported_layers(info: &ProcessInfo) -> &[SmearorLayer] {
    &info.presentation_report.supported_layers
}

/// Registers the interface-level gate on a contract group: the group
/// stays hidden until a `capabilities` snapshot proves the child
/// serves the interface (most processes serve none, so groups start
/// hidden rather than flashing and collapsing).
pub(crate) fn populate_group_visibility(populators: &Populators, group: &PreferencesGroup, interface: SmearorInterface) {
    group.set_visible(false);
    let group = group.clone();
    populators.borrow_mut().push(Box::new(move |info| {
        group.set_visible(info.capabilities.contains(&interface));
    }));
}

/// Registers the value-domain filter on a toggle group - every
/// button hides when a `Supported*` report excludes its value, and a
/// fully filtered row hides like an unsupported property does.
pub(crate) fn populate_domain<T: PartialEq + Copy + 'static>(
    populators: &Populators,
    row: &ToggleRow,
    options: &'static [T],
    property: &'static str,
    values: for<'a> fn(&'a ProcessInfo) -> &'a [T],
) {
    let widget = row.widget.clone();
    let buttons = row.buttons.clone();
    populators.borrow_mut().push(Box::new(move |info| {
        let supported = values(info);
        let mut any_visible = false;
        for (button, option) in buttons.iter().zip(options.iter()) {
            let visible = supported.is_empty() || supported.contains(option);
            button.set_visible(visible);
            any_visible |= visible;
        }
        widget.set_visible(any_visible && property_supported(supported_names(info, ContractReport::Presentation), property));
    }));
}
