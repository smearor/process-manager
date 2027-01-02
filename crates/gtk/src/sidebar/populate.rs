//! The populate registry - every row registers a `ContractView -> ()`
//! closure at build time; `Sidebar::apply` runs them all under the
//! `updating` guard so widget writes never echo back as commands.
//! Each section's closures see their own slice: canonical groups get
//! `ContractView::canonical`, instance sections the join for their
//! segment.

use adw::PreferencesGroup;
use adw::PreferencesRow;
use adw::prelude::*;
use process_manager_model::SmearorInterface;
use std::cell::RefCell;
use std::rc::Rc;

use crate::sidebar::contract_report::ContractReport;
use crate::sidebar::contract_view::ContractView;
use crate::sidebar::rotation_backend::ReportRotationBackend;
use crate::sidebar::rows::slider::SliderRow;
use crate::sidebar::rows::toggle::ToggleRow;

/// One registered `ContractView -> widget` applier.
type Populator = Box<dyn Fn(&ContractView)>;

/// The per-section `ContractView -> widget` applier registry - rows
/// register closures at build time, `apply` runs them with that
/// section's view on every fetch.
#[derive(Default)]
pub(crate) struct Populators(RefCell<Vec<Populator>>);

impl Populators {
    /// An empty registry.
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Registers a raw populate closure - the composite rows
    /// (color/opacity pairs, live descriptions, switch banks) the
    /// typed helpers don't cover.
    pub(crate) fn push(&self, populate: impl Fn(&ContractView) + 'static) {
        self.0.borrow_mut().push(Box::new(populate));
    }

    /// Runs every registered closure with `view` - `apply`'s one
    /// entry point into the populate pass.
    pub(crate) fn apply(&self, view: &ContractView) {
        for populate in self.0.borrow().iter() {
            populate(view);
        }
    }

    /// Registers a `ToggleRow` populate closure - `read` returns the
    /// active option index.
    pub(crate) fn toggle(&self, row: &ToggleRow, read: impl Fn(&ContractView) -> u32 + 'static) {
        let buttons = row.buttons.clone();
        self.push(move |view| {
            if let Some(button) = buttons.get(read(view) as usize) {
                button.set_active(true);
            }
        });
    }

    /// Registers a `SliderRow` populate closure.
    pub(crate) fn slider(&self, row: &SliderRow, read: impl Fn(&ContractView) -> f64 + 'static) {
        let scale = row.scale.clone();
        self.push(move |view| scale.set_value(read(view)));
    }

    /// Feeds a `ReportRotationBackend` from the populate pass - the
    /// only change signal report-backed controls have; `apply`
    /// mirrors the view and fires the controls' armed `watch`
    /// callbacks.
    pub(crate) fn backend(&self, backend: &Rc<ReportRotationBackend>) {
        let backend = backend.clone();
        self.push(move |view| backend.apply(view));
    }

    /// Registers a `SupportedProperties` visibility populator on a
    /// row - the row hides once a report excludes its D-Bus property
    /// name.
    pub(crate) fn supported(&self, widget: &PreferencesRow, name: &'static str, report: ContractReport) {
        let widget = widget.clone();
        self.push(move |view| {
            widget.set_visible(property_supported(view.supported_names(report), name));
        });
    }

    /// Registers the interface-level gate on a contract group: the
    /// group stays hidden until a `capabilities` snapshot proves the
    /// endpoint serves the interface - canonical groups read the
    /// flat capability list, instance sections their instance's own
    /// (most endpoints serve none, so groups start hidden rather
    /// than flashing and collapsing).
    pub(crate) fn group_visibility(&self, group: &PreferencesGroup, interface: SmearorInterface) {
        group.set_visible(false);
        let group = group.clone();
        self.push(move |view| {
            group.set_visible(view.capabilities.contains(&interface));
        });
    }

    /// Registers the value-domain filter on a toggle group - every
    /// button hides when a `Supported*` report excludes its value,
    /// and a fully filtered row hides like an unsupported property
    /// does.
    pub(crate) fn domain<T: PartialEq + Copy + 'static>(
        &self,
        row: &ToggleRow,
        options: &'static [T],
        property: &'static str,
        values: for<'a> fn(&'a ContractView<'_>) -> &'a [T],
    ) {
        let widget = row.widget.clone();
        let buttons = row.buttons.clone();
        self.push(move |view| {
            let supported = values(view);
            let mut any_visible = false;
            for (button, option) in buttons.iter().zip(options.iter()) {
                let visible = supported.is_empty() || supported.contains(option);
                button.set_visible(visible);
                any_visible |= visible;
            }
            widget.set_visible(any_visible && property_supported(view.supported_names(ContractReport::Presentation), property));
        });
    }
}

/// `SupportedProperties` gating: an empty list means no report has
/// landed yet, so the row stays visible until a report names a set
/// the property is absent from.
pub(crate) fn property_supported(supported: &[String], name: &str) -> bool {
    supported.is_empty() || supported.iter().any(|entry| entry == name)
}
