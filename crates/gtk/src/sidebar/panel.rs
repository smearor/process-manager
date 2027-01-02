//! `Sidebar` - the panel widget plus its populate entry point, and
//! the constructor wiring the info/action groups and the four
//! contract groups onto the shared [`BuildContext`].

use adw::PreferencesPage;
use adw::prelude::*;
use async_channel::Sender;
use gtk4::PolicyType;
use gtk4::ScrolledWindow;
use process_manager_model::InstanceId;
use process_manager_model::ProcessId;
use process_manager_model::ProcessInfo;
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

use crate::command::UiCommand;
use crate::format;
use crate::row::ProcessRow;
use crate::sidebar::context::BuildContext;
use crate::sidebar::context::PopulateHold;
use crate::sidebar::context::sender;
use crate::sidebar::contract_view::ContractView;
use crate::sidebar::groups::actions::ActionsGroup;
use crate::sidebar::groups::environment::EnvironmentGroup;
use crate::sidebar::groups::info::InfoGroup;
use crate::sidebar::groups::presentation;
use crate::sidebar::groups::profiles::ProfilesGroup;
use crate::sidebar::groups::rotation;
use crate::sidebar::groups::style;
use crate::sidebar::groups::surface;
use crate::sidebar::instance_section::InstanceSection;
use crate::sidebar::populate::Populators;

/// The sidebar's widget plus its populate entry point.
pub struct Sidebar {
    /// The panel widget - install as `OverlaySplitView`'s sidebar.
    pub widget: ScrolledWindow,
    /// Currently targeted process (set on selection change).
    selected: Rc<Cell<Option<ProcessId>>>,
    /// Suppresses send-back while `apply` writes widget state.
    updating: Rc<Cell<bool>>,
    /// Per-row `ProcessInfo -> widget` appliers, run on every fetch.
    populators: Populators,
    /// The process-action group - insensitive without a selection;
    /// its restart button additionally gates on `external`.
    actions: ActionsGroup,
    /// The info rows at the sidebar's top, filled by `set_process`.
    info: InfoGroup,
    /// The environment-variable rows, filled by `set_process`.
    environment: EnvironmentGroup,
    /// The contract-profile group - `set_process` feeds it the
    /// selected label, `set_profiles` its fetched list.
    profiles: ProfilesGroup,
    /// Populates are skipped while this is in the future for that
    /// process - setters bump it so a fetch mid-animation cannot
    /// revert the user's just-entered value to the animating
    /// intermediate state. Keyed on `(ProcessId, endpoint)` because a
    /// snapshot rebuild's transient deselect/reselect of the same
    /// process re-fires `set_process` + `FetchContract`, which may
    /// still race the daemon's forward; a different process's or a
    /// different endpoint's fetch is never held.
    populate_hold: PopulateHold,
    /// The page the groups are added to - kept for the instance
    /// sections' add/remove diffing.
    page: PreferencesPage,
    /// The command channel - retained so instance sections built on
    /// `apply` can wire their own `sender`.
    commands: Sender<UiCommand>,
    /// One section per discovered named instance - `apply` diffs it
    /// against `info.instances`; `set_process` clears it wholesale.
    sections: RefCell<HashMap<InstanceId, InstanceSection>>,
}

impl Sidebar {
    /// Builds the contract sidebar; `commands` carries the setter
    /// traffic to the client runtime.
    pub fn new(commands: Sender<UiCommand>) -> Self {
        let selected = Rc::new(Cell::new(None::<ProcessId>));
        let updating = Rc::new(Cell::new(false));
        let populate_hold = Rc::new(RefCell::new(None::<(ProcessId, Option<InstanceId>, Instant)>));
        let populators = Populators::new();

        let page = PreferencesPage::new();
        let send = sender(&commands, &selected, &updating, &populate_hold, None);
        let context = BuildContext {
            send,
            instance: None,
            updating,
            populators,
        };

        // Process info - the selected row's data, for orientation before
        // acting on it.
        let info = InfoGroup::build();
        page.add(&info.group);

        // The configured environment - listed below the info rows,
        // hidden while the selected process declares no extras.
        let environment = EnvironmentGroup::build();
        page.add(&environment.group);

        // Process actions - the former header-bar controls, scoped to the
        // selected process through the same `send` guard as the contract
        // rows.
        let actions = ActionsGroup::build(&context);
        page.add(&actions.group);

        // Contract profiles - above the contract groups; the expander
        // lists the selected label's stored profiles plus save/apply/
        // delete.
        let profiles = ProfilesGroup::build(&context, &commands);
        page.add(&profiles.group);

        // io.smearor.Rotation1
        page.add(&rotation::build(&context));
        // io.smearor.Style1
        page.add(&style::build(&context));
        // io.smearor.Surface1
        page.add(&surface::build(&context));
        // io.smearor.Presentation1
        page.add(&presentation::build(&context));

        let widget = ScrolledWindow::builder()
            .child(&page)
            .hscrollbar_policy(PolicyType::Never)
            .width_request(360)
            .propagate_natural_width(false)
            .vexpand(true)
            .build();
        Self {
            widget,
            selected,
            updating: context.updating,
            populators: context.populators,
            actions,
            info,
            environment,
            profiles,
            populate_hold,
            page,
            commands,
            sections: RefCell::new(HashMap::new()),
        }
    }

    /// Remembers which process the next setter commands target, fills
    /// the info group and gates the action rows on there being one.
    /// The populate hold stays untouched: it is keyed on the
    /// `ProcessId`, so a snapshot rebuild's transient deselect/reselect
    /// of the same process cannot reopen the post-set fetch window it
    /// guards, and a different process's fetch skips it anyway.
    /// Sections are dropped only when the process actually changes -
    /// the metrics tick re-fires `set_process` for the same process to
    /// refresh the info rows, and would otherwise wipe them every tick.
    pub fn set_process(&self, process: Option<&ProcessRow>) {
        let next = process.map(|row| ProcessId::from(row.id));
        if next != self.selected.get() {
            self.clear_sections();
        }
        self.selected.set(next);
        self.actions.group.set_sensitive(process.is_some());
        // Externals have no spawn config - nothing to respawn from.
        self.actions.restart.set_sensitive(process.is_some_and(|row| !row.external));
        self.info.group.set_sensitive(process.is_some());
        let texts: [String; 12] = process.map_or_else(Default::default, |row| {
            [
                row.id.to_string(),
                row.pid.to_string(),
                row.label.clone(),
                row.command.clone(),
                row.program.clone(),
                row.working_dir.clone().unwrap_or_default(),
                row.bus_name.clone().unwrap_or_default(),
                row.state.clone(),
                format::uptime(row.spawned_at),
                row.restarts.to_string(),
                format::percent(row.cpu_percent),
                format::bytes(row.pss_bytes),
            ]
        });
        for (value, text) in self.info.values.iter().zip(texts) {
            value.set_text(&text);
        }
        self.environment.set_map(process.map(|row| row.env.clone()));
        self.profiles.set_label(process.map(|row| process_manager_model::Label::new(&row.label)));
    }

    /// Fills the profiles dropdown from a `UiMsg::Profiles` reply -
    /// dropped when the echoed application no longer matches the
    /// selected label (stale fetch after a reselection).
    pub fn set_profiles(&self, application: &str, profiles: &[process_manager_model::ContractProfile]) {
        if self.profiles.application().as_deref() == Some(application) {
            self.profiles.set_profiles(profiles);
        }
    }

    /// The currently targeted process, if any.
    pub fn process(&self) -> Option<ProcessId> {
        self.selected.get()
    }

    /// Pushes a fetched `ProcessInfo` into every row; `None` resets
    /// to defaults (the id vanished between selection and fetch).
    /// Replies for a stale selection are dropped, and replies landing
    /// inside `populate_hold` skip only that endpoint's populate - the
    /// child animates to the value the user just set, so a fetch now
    /// would read the animated mid-state and visibly revert the field.
    pub fn apply(&self, id: ProcessId, info: Option<&ProcessInfo>) {
        if self.selected.get() != Some(id) {
            return;
        }
        self.updating.set(true);
        if let Some(info) = info {
            // The hold suppresses only the endpoint it was opened on -
            // a canonical hold must not block instance populates.
            if !self.section_held(id, None) {
                self.populators.apply(&ContractView::canonical(info));
            }
            self.apply_instances(id, info);
        } else {
            self.clear_sections();
        }
        self.updating.set(false);
    }

    /// Diffs `info.instances` against the live sections: builds the
    /// section for a newly discovered instance (header + the four
    /// contract groups, appended in discovery order), drops the
    /// widgets of a vanished one, and populates each live section's
    /// rows through its own `ContractView::instance` join - held
    /// sections keep their rows but skip the populate.
    fn apply_instances(&self, id: ProcessId, info: &ProcessInfo) {
        let mut sections = self.sections.borrow_mut();
        let stale: Vec<InstanceId> = sections
            .keys()
            .filter(|key| !info.instances.iter().any(|live| &live.id == *key))
            .cloned()
            .collect();
        for key in stale {
            if let Some(section) = sections.remove(&key) {
                section.remove_from(&self.page);
            }
        }
        for live in &info.instances {
            if !sections.contains_key(&live.id) {
                let section = InstanceSection::build(&self.commands, &self.selected, &self.updating, &self.populate_hold, live);
                section.add_to(&self.page);
                sections.insert(live.id.clone(), section);
            }
            if self.section_held(id, Some(&live.id)) {
                continue;
            }
            if let Some(view) = ContractView::instance(info, &live.id) {
                sections[&live.id].context.populators.apply(&view);
            }
        }
    }

    /// Drops every instance section's widgets - on process change
    /// and when the fetched info carries no `instances` at all.
    fn clear_sections(&self) {
        for (_, section) in self.sections.borrow_mut().drain() {
            section.remove_from(&self.page);
        }
    }

    /// Whether the populate hold currently suppresses `endpoint` -
    /// per-section instead of the single global check of the
    /// pre-instance shape.
    fn section_held(&self, id: ProcessId, endpoint: Option<&InstanceId>) -> bool {
        self.populate_hold
            .borrow()
            .as_ref()
            .is_some_and(|(held, held_endpoint, until)| *held == id && held_endpoint.as_ref() == endpoint && Instant::now() < *until)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::language_loader;
    use crate::sidebar::populate::property_supported;
    use adw::ActionRow;
    use adw::PreferencesGroup;
    use gtk4::Button;
    use gtk4::ToggleButton;
    use gtk4::Widget;
    use gtk4::gdk::RGBA;
    use process_manager_client::rotation_model::RotationProperty;
    use process_manager_client::theme_model::StyleReport;
    use process_manager_client::translucency_model::SurfaceConfig;
    use process_manager_client::translucency_model::SurfaceProperty;
    use process_manager_client::translucency_model::SurfaceReport;
    use process_manager_model::ContractInstance;
    use process_manager_model::InstanceConfig;
    use process_manager_model::Label;
    use process_manager_model::ProcessConfig;
    use process_manager_model::ProcessState;
    use process_manager_model::Signal;
    use process_manager_model::SmearorInterface;
    use process_manager_model::SpawnSequence;
    use smearor_commons_geometry::Rotation;
    use smearor_commons_i18n::fl;
    use smearor_commons_layer::DisplayMode;
    use smearor_commons_timing::Milliseconds;
    use smearor_dialog::SmearorColorDialogButton;
    use smearor_presentation_model::PresentationReport;
    use smearor_rotation_model::RotationConfig;
    use smearor_rotation_model::RotationReport;
    use std::collections::BTreeMap;
    use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
    use std::sync::Arc;
    use std::sync::OnceLock;
    use std::sync::mpsc::Sender;
    use std::sync::mpsc::channel;

    /// A minimal `ProcessRow` for `set_process` calls.
    fn row(id: u64) -> ProcessRow {
        ProcessRow {
            id,
            pid: 42,
            label: "test".to_string(),
            command: "/usr/bin/app".to_string(),
            program: "app".to_string(),
            working_dir: None,
            env: BTreeMap::new(),
            state: "RUNNING".to_string(),
            spawned_at: None,
            restarts: 0,
            cpu_percent: None,
            pss_bytes: None,
            external: false,
            bus_name: None,
        }
    }

    /// Runs `body` on the shared GTK test thread. `gtk::init` panics
    /// when a second thread initializes, so every widget test sends
    /// its body here; the worker initializes `adw` once. Panics
    /// propagate back so failures still report.
    fn gtk_test(body: impl FnOnce() + Send + 'static) {
        fn worker() -> &'static Sender<Box<dyn FnOnce() + Send>> {
            static TX: OnceLock<Sender<Box<dyn FnOnce() + Send>>> = OnceLock::new();
            TX.get_or_init(|| {
                let (tx, rx) = channel::<Box<dyn FnOnce() + Send>>();
                std::thread::spawn(move || {
                    while let Ok(job) = rx.recv() {
                        job();
                    }
                });
                tx
            })
        }

        let (tx, rx) = channel();
        worker()
            .send(Box::new(move || {
                let _ = tx.send(catch_unwind(AssertUnwindSafe(body)));
            }))
            .expect("gtk worker died");
        match rx.recv() {
            Ok(Ok(())) => {}
            Ok(Err(panic)) => resume_unwind(panic),
            Err(_) => panic!("gtk worker died"),
        }
    }

    /// Depth-first search collecting every widget of type `T`.
    fn find_all<T: IsA<Widget>>(widget: &Widget) -> Vec<T> {
        let mut found = Vec::new();
        let mut child = widget.first_child();
        while let Some(widget) = child {
            if let Ok(hit) = widget.clone().downcast::<T>() {
                found.push(hit);
            }
            found.extend(find_all::<T>(&widget));
            child = widget.next_sibling();
        }
        found
    }

    /// Depth-first search for the first `ToggleButton` showing `text`.
    /// The actions group's signal toggles come first in the tree, so
    /// position alone no longer identifies a contract toggle.
    fn find_toggle(widget: &Widget, text: &str) -> Option<ToggleButton> {
        let mut child = widget.first_child();
        while let Some(widget) = child {
            if let Some(button) = widget.downcast_ref::<ToggleButton>()
                && button.label().is_some_and(|label| label == text)
            {
                return Some(button.clone());
            }
            if let Some(found) = find_toggle(&widget, text) {
                return Some(found);
            }
            child = widget.next_sibling();
        }
        None
    }

    /// Depth-first search for the `ActionRow` carrying `title`.
    fn find_row(widget: &Widget, title: &str) -> Option<ActionRow> {
        let mut child = widget.first_child();
        while let Some(widget) = child {
            if let Some(row) = widget.downcast_ref::<ActionRow>()
                && row.title() == title
            {
                return Some(row.clone());
            }
            if let Some(found) = find_row(&widget, title) {
                return Some(found);
            }
            child = widget.next_sibling();
        }
        None
    }

    /// A minimal `ProcessInfo` for `apply` calls - `fill`/`rotation`
    /// set so populate assertions have values to read.
    fn info() -> ProcessInfo {
        ProcessInfo {
            id: ProcessId::new(3),
            pid: 42,
            program_name: "app".to_string(),
            label: Label::new("test"),
            terminate_on_exit: true,
            config: Arc::new(
                ProcessConfig::builder()
                    .command("app")
                    .rotation(Some(RotationConfig {
                        rotation: Some(Rotation::from_degrees(180.0)),
                        fill: Some(true),
                        animation_speed_ms: Some(Milliseconds::new(800)),
                        ..Default::default()
                    }))
                    .build(),
            ),
            rotation: None,
            state: ProcessState::Running,
            spawn_sequence: SpawnSequence::new(0),
            spawned_at: None,
            restart_count: 0,
            // All four interfaces - the group-level gate stays open so
            // the tests below exercise row- and domain-level gating.
            capabilities: vec![
                SmearorInterface::Rotation,
                SmearorInterface::Style,
                SmearorInterface::Surface,
                SmearorInterface::Presentation,
            ],
            rotation_report: RotationReport::default(),
            presentation_report: PresentationReport::default(),
            style_report: StyleReport::default(),
            surface_report: SurfaceReport::default(),
            external: false,
            bus_name: None,
            instances: Vec::new(),
        }
    }

    /// A ToggleRow button press emits its setter command for the
    /// selected process; with nothing selected nothing goes out.
    #[test]
    fn toggle_emits_setter_for_selected_process() {
        gtk_test(|| {
            if !gtk4::is_initialized() && adw::init().is_err() {
                return;
            }
            let (tx, rx) = async_channel::unbounded();
            let sidebar = Sidebar::new(tx);
            // Fill's two options - the first Aus/Ein pair in the tree.
            let off = find_toggle(&sidebar.widget.clone().upcast(), "Aus").unwrap();
            let on = find_toggle(&sidebar.widget.clone().upcast(), "Ein").unwrap();

            on.set_active(true);
            assert!(rx.try_recv().is_err());

            sidebar.set_process(Some(&row(3)));
            drain_profile_fetch(&rx);
            off.set_active(true);
            let Ok(UiCommand::SetRotation(id, instance, property)) = rx.try_recv() else {
                panic!("expected a SetRotation command");
            };
            assert_eq!(id, ProcessId::from(3));
            assert_eq!(instance, None);
            assert!(matches!(property, RotationProperty::Fill(false)));

            // The populate pass must not echo widget writes back.
            let info = ProcessInfo {
                id: ProcessId::new(3),
                pid: 42,
                program_name: "app".to_string(),
                label: Label::new("test"),
                terminate_on_exit: true,
                config: Arc::new(
                    ProcessConfig::builder()
                        .command("app")
                        .rotation(Some(RotationConfig {
                            fill: Some(true),
                            ..Default::default()
                        }))
                        .build(),
                ),
                rotation: None,
                state: ProcessState::Running,
                spawn_sequence: SpawnSequence::new(0),
                spawned_at: None,
                restart_count: 0,
                capabilities: Vec::new(),
                rotation_report: RotationReport::default(),
                presentation_report: PresentationReport::default(),
                style_report: StyleReport::default(),
                surface_report: SurfaceReport::default(),
                external: false,
                bus_name: None,
                instances: Vec::new(),
            };
            // The setter's hold survives a same-process reselect (the
            // snapshot rebuild's transient deselect/reselect must not
            // land a fetch that still races the daemon's forward) -
            // the populate is skipped.
            sidebar.set_process(Some(&row(3)));
            sidebar.apply(ProcessId::from(3), Some(&info));
            assert!(rx.try_recv().is_err());
            assert!(!on.is_active());

            // A different process's fetch is never held back.
            sidebar.set_process(Some(&row(4)));
            sidebar.apply(ProcessId::from(4), Some(&info));
            assert!(on.is_active());
        });
    }

    /// A populated `ProcessInfo` lands in the rows (the
    /// `FetchContract -> ContractState -> apply` populate path).
    #[test]
    fn apply_populates_rows() {
        gtk_test(|| {
            if !gtk4::is_initialized() && adw::init().is_err() {
                return;
            }
            let (tx, _rx) = async_channel::unbounded();
            let sidebar = Sidebar::new(tx);
            let loader = language_loader();
            let off = find_toggle(&sidebar.widget.clone().upcast(), "Aus").unwrap();
            let on = find_toggle(&sidebar.widget.clone().upcast(), "Ein").unwrap();
            let quarter_turn = find_row(&sidebar.widget.clone().upcast(), &fl!(loader, "row-quarter-turn")).unwrap();
            let info = ProcessInfo {
                id: ProcessId::new(3),
                pid: 42,
                program_name: "app".to_string(),
                label: Label::new("test"),
                terminate_on_exit: true,
                config: Arc::new(
                    process_manager_model::ProcessConfig::builder()
                        .command("app")
                        .rotation(Some(RotationConfig {
                            rotation: Some(Rotation::from_degrees(180.0)),
                            fill: Some(true),
                            animation_speed_ms: Some(Milliseconds::new(800)),
                            ..Default::default()
                        }))
                        .build(),
                ),
                rotation: None,
                state: ProcessState::Running,
                spawn_sequence: SpawnSequence::new(0),
                spawned_at: None,
                restart_count: 0,
                capabilities: Vec::new(),
                rotation_report: RotationReport::default(),
                presentation_report: PresentationReport::default(),
                style_report: StyleReport::default(),
                surface_report: SurfaceReport::default(),
                external: false,
                bus_name: None,
                instances: Vec::new(),
            };

            sidebar.set_process(Some(&row(3)));
            sidebar.apply(ProcessId::from(3), Some(&info));

            assert!(on.is_active());
            assert!(!off.is_active());
            // The quarter-turn pick marks the populated 180° -
            // `QuarterTurn::ALL` orders Deg0/Deg90/Deg180/Deg270.
            let buttons: Vec<gtk4::ToggleButton> = find_all(&quarter_turn.upcast());
            assert_eq!(buttons.len(), 4);
            assert!(buttons[2].is_active());
        });
    }

    /// An empty `SupportedProperties` means "no report yet" - only a
    /// landed report may exclude a name.
    #[test]
    fn property_supported_hides_only_after_a_report() {
        assert!(property_supported(&[], "Fill"));
        assert!(property_supported(&["Fill".to_string()], "Fill"));
        assert!(!property_supported(&["Fill".to_string()], "Rotation"));
    }

    /// Pops the `FetchProfiles` a `set_process` selection queues -
    /// the profiles group refetches the label's profile list.
    fn drain_profile_fetch(rx: &async_channel::Receiver<UiCommand>) {
        let Ok(UiCommand::FetchProfiles(_)) = rx.try_recv() else {
            panic!("expected a FetchProfiles command");
        };
    }

    /// A `SupportedProperties` report hides the rows it excludes;
    /// until one lands every row stays visible.
    #[test]
    fn supported_properties_report_gates_row_visibility() {
        gtk_test(|| {
            if !gtk4::is_initialized() && adw::init().is_err() {
                return;
            }
            let (tx, _rx) = async_channel::unbounded();
            let sidebar = Sidebar::new(tx);
            sidebar.set_process(Some(&row(3)));
            let loader = language_loader();
            let background = find_row(&sidebar.widget.clone().upcast(), &fl!(loader, "row-background-color")).unwrap();
            let click_through = find_row(&sidebar.widget.clone().upcast(), &fl!(loader, "row-click-through")).unwrap();
            let mut info = info();
            sidebar.apply(ProcessId::from(3), Some(&info));
            assert!(background.is_visible());
            assert!(click_through.is_visible());

            info.surface_report.supported_properties = vec!["ClickThrough".to_string()];
            sidebar.apply(ProcessId::from(3), Some(&info));
            assert!(click_through.is_visible());
            assert!(!background.is_visible());
        });
    }

    /// `SupportedModes`/`SupportedLayers` filter the toggle group's
    /// buttons; the property-level gate still hides the whole row.
    #[test]
    fn supported_modes_filter_the_mode_buttons() {
        gtk_test(|| {
            if !gtk4::is_initialized() && adw::init().is_err() {
                return;
            }
            let (tx, _rx) = async_channel::unbounded();
            let sidebar = Sidebar::new(tx);
            sidebar.set_process(Some(&row(3)));
            let loader = language_loader();
            let mode_row = find_row(&sidebar.widget.clone().upcast(), &fl!(loader, "row-presentation-mode")).unwrap();
            let windowed = find_toggle(&sidebar.widget.clone().upcast(), "windowed").unwrap();
            let fullscreen = find_toggle(&sidebar.widget.clone().upcast(), "fullscreen").unwrap();

            let mut info = info();
            info.presentation_report.supported_modes = vec![DisplayMode::Fullscreen];
            sidebar.apply(ProcessId::from(3), Some(&info));
            assert!(fullscreen.is_visible());
            assert!(!windowed.is_visible());
            assert!(mode_row.is_visible());

            // The property-level exclusion wins over a populated domain.
            info.presentation_report.supported_properties = vec!["Layer".to_string()];
            sidebar.apply(ProcessId::from(3), Some(&info));
            assert!(!mode_row.is_visible());
        });
    }

    /// The region summary messages format count + bounds through the
    /// embedded fluent assets.
    #[test]
    fn surface_region_summary_formats_bounds() {
        let loader = language_loader();
        let rects = fl!(loader, "surface-live-region-rects", rects = 3i64);
        let bounds = fl!(loader, "surface-live-region-bounds", x = 1i32, y = 2i32, w = 10i32, h = 20i32);
        assert!(rects.contains("3"));
        for needle in ["1", "2", "10", "20"] {
            assert!(bounds.contains(needle), "missing {needle} in: {bounds}");
        }
        assert!(!bounds.contains('{'));
    }

    /// `info.capabilities` gates the four contract groups - only the
    /// interfaces the child actually serves stay visible.
    #[test]
    fn capabilities_gate_group_visibility() {
        gtk_test(|| {
            if !gtk4::is_initialized() && adw::init().is_err() {
                return;
            }
            let (tx, _rx) = async_channel::unbounded();
            let sidebar = Sidebar::new(tx);
            sidebar.set_process(Some(&row(3)));
            let loader = language_loader();
            let group_titled = |title: String| {
                find_all::<PreferencesGroup>(&sidebar.widget.clone().upcast())
                    .into_iter()
                    .find(|group| group.title() == title)
                    .unwrap()
            };

            // No discovered interfaces - every group stays hidden.
            let mut info = info();
            info.capabilities = Vec::new();
            sidebar.apply(ProcessId::from(3), Some(&info));
            assert!(!group_titled(fl!(loader, "group-rotation")).is_visible());
            assert!(!group_titled(fl!(loader, "group-surface")).is_visible());

            // A Surface1-only child shows just its group.
            info.capabilities = vec![SmearorInterface::Surface];
            sidebar.apply(ProcessId::from(3), Some(&info));
            assert!(group_titled(fl!(loader, "group-surface")).is_visible());
            assert!(!group_titled(fl!(loader, "group-rotation")).is_visible());
            assert!(!group_titled(fl!(loader, "group-style")).is_visible());
            assert!(!group_titled(fl!(loader, "group-presentation")).is_visible());
        });
    }

    /// A picked color emits its `#rrggbb` wire value; the clear
    /// button drops it back to the contract's unset `""`.
    #[test]
    fn color_clear_emits_unset_wire_value() {
        gtk_test(|| {
            if !gtk4::is_initialized() && adw::init().is_err() {
                return;
            }
            let (tx, rx) = async_channel::unbounded();
            let sidebar = Sidebar::new(tx);
            sidebar.set_process(Some(&row(3)));
            drain_profile_fetch(&rx);
            // The surface group's first swatch is `Hintergrundfarbe`;
            // its clear button is the sibling with `edit-clear-symbolic`
            // (the named-colors add row has its own swatch + add button).
            let swatch = find_all::<SmearorColorDialogButton>(&sidebar.widget.clone().upcast())
                .into_iter()
                .find(|candidate| {
                    candidate
                        .prev_sibling()
                        .and_then(|sibling| sibling.downcast::<Button>().ok())
                        .is_some_and(|button| button.icon_name().as_deref() == Some("edit-clear-symbolic"))
                })
                .unwrap();
            let clear = swatch.prev_sibling().and_then(|widget| widget.downcast::<Button>().ok()).unwrap();
            assert!(!clear.is_sensitive());

            swatch.set_rgba(RGBA::new(1.0, 0.0, 0.0, 1.0));
            let Ok(UiCommand::SetSurfaceBackground { id, color, .. }) = rx.try_recv() else {
                panic!("expected a SetSurfaceBackground command");
            };
            assert_eq!(id, ProcessId::from(3));
            assert_eq!(color, "#ff0000");
            assert!(clear.is_sensitive());

            clear.emit_clicked();
            let Ok(UiCommand::SetSurfaceBackground { color, .. }) = rx.try_recv() else {
                panic!("expected a SetSurfaceBackground command");
            };
            assert_eq!(color, "");
            assert!(!clear.is_sensitive());
        });
    }

    /// A fetched `instances` entry builds its section; a follow-up
    /// fetch without it drops the widgets, and `set_process` clears
    /// the map wholesale.
    #[test]
    fn apply_diffs_instance_sections() {
        gtk_test(|| {
            if !gtk4::is_initialized() && adw::init().is_err() {
                return;
            }
            let (tx, _rx) = async_channel::unbounded();
            let sidebar = Sidebar::new(tx);
            sidebar.set_process(Some(&row(3)));

            let north = InstanceId::from_id("north").unwrap();
            let mut info = info();
            info.instances = vec![ContractInstance::new(north.clone())];
            sidebar.apply(ProcessId::from(3), Some(&info));
            assert!(sidebar.sections.borrow().contains_key(&north));

            // The vanished instance's groups leave the page.
            info.instances.clear();
            sidebar.apply(ProcessId::from(3), Some(&info));
            assert!(sidebar.sections.borrow().is_empty());

            // Rebuild, then a same-id re-set (the metrics tick's info
            // refresh) keeps the sections - the metrics regression.
            info.instances = vec![ContractInstance::new(north.clone())];
            sidebar.apply(ProcessId::from(3), Some(&info));
            sidebar.set_process(Some(&row(3)));
            assert_eq!(sidebar.sections.borrow().len(), 1);

            // A real reselection clears wholesale.
            sidebar.set_process(Some(&row(4)));
            assert!(sidebar.sections.borrow().is_empty());
        });
    }

    /// Two instances build two sections; each group still gates on
    /// its own endpoint's capabilities - the canonical groups hide
    /// on empty `info.capabilities`, `north` shows only Surface,
    /// `south` only Rotation.
    #[test]
    fn apply_gates_sections_on_instance_capabilities() {
        gtk_test(|| {
            if !gtk4::is_initialized() && adw::init().is_err() {
                return;
            }
            let (tx, _rx) = async_channel::unbounded();
            let sidebar = Sidebar::new(tx);
            sidebar.set_process(Some(&row(3)));

            let north = InstanceId::from_id("north").unwrap();
            let south = InstanceId::from_id("south").unwrap();
            let mut info = info();
            // Canonical serves nothing - its groups all hide.
            info.capabilities = Vec::new();
            info.instances = vec![
                ContractInstance {
                    capabilities: vec![SmearorInterface::Surface],
                    ..ContractInstance::new(north.clone())
                },
                ContractInstance {
                    capabilities: vec![SmearorInterface::Rotation],
                    ..ContractInstance::new(south.clone())
                },
            ];
            sidebar.apply(ProcessId::from(3), Some(&info));

            let sections = sidebar.sections.borrow();
            assert_eq!(sections.len(), 2);
            // Canonical first in DFS order: the four groups hide
            // (the de locale titles the canonical group "Oberflaeche").
            let surfaces = find_all::<PreferencesGroup>(&sidebar.widget.clone().upcast());
            let canonical_surface = surfaces.iter().find(|group| group.title() == "Oberflaeche").unwrap();
            assert!(!canonical_surface.is_visible());
            // groups[2] is the section's Surface group (rotation,
            // style, surface, presentation build order).
            let north_section = &sections[&north];
            assert!(north_section.groups[2].is_visible());
            assert!(!north_section.groups[0].is_visible());
            let south_section = &sections[&south];
            assert!(south_section.groups[0].is_visible());
            assert!(!south_section.groups[2].is_visible());
        });
    }

    /// A toggle in the `north` section stamps `Some(north)` into the
    /// command, and the hold it opens suppresses `north`'s populate
    /// only - `south`'s rows still take the next fetch.
    #[test]
    fn instance_send_stamps_and_holds_per_endpoint() {
        gtk_test(|| {
            if !gtk4::is_initialized() && adw::init().is_err() {
                return;
            }
            let (tx, rx) = async_channel::unbounded();
            let sidebar = Sidebar::new(tx);
            sidebar.set_process(Some(&row(3)));
            drain_profile_fetch(&rx);

            let north = InstanceId::from_id("north").unwrap();
            let south = InstanceId::from_id("south").unwrap();
            let mut info = info();
            info.capabilities = Vec::new();
            info.instances = vec![
                ContractInstance {
                    capabilities: vec![SmearorInterface::Surface],
                    ..ContractInstance::new(north.clone())
                },
                ContractInstance {
                    capabilities: vec![SmearorInterface::Surface],
                    ..ContractInstance::new(south.clone())
                },
            ];
            let mut config = ProcessConfig::builder().command("app").build();
            for id in [&north, &south] {
                config.instances.push(InstanceConfig {
                    surface: Some(SurfaceConfig {
                        hidden: Some(false),
                        ..Default::default()
                    }),
                    ..InstanceConfig::new(id.clone())
                });
            }
            info.config = std::sync::Arc::new(config);
            sidebar.apply(ProcessId::from(3), Some(&info));

            // groups[2] = Surface; the Hidden row's "Ein" toggle
            // (de locale: "Versteckt").
            let sections = sidebar.sections.borrow();
            let hidden_toggle = |id: &InstanceId| {
                let row = find_row(&sections[id].groups[2].clone().upcast(), "Versteckt").unwrap();
                find_toggle(&row.upcast(), "Ein").unwrap()
            };
            let north_on = hidden_toggle(&north);
            let south_on = hidden_toggle(&south);
            assert!(!north_on.is_active());
            assert!(!south_on.is_active());
            drop(sections);

            // The write stamps the instance and opens the hold.
            north_on.set_active(true);
            let Ok(UiCommand::SetSurface(id, instance, property)) = rx.try_recv() else {
                panic!("expected a SetSurface command");
            };
            assert_eq!(id, ProcessId::from(3));
            assert_eq!(instance, Some(north.clone()));
            assert!(matches!(property, SurfaceProperty::Hidden(true)));

            // A fetch reporting `hidden = false` on both endpoints
            // reverts `south` but not the held `north` - the user's
            // just-set value survives the race.
            let mut config = ProcessConfig::builder().command("app").build();
            for id in [&north, &south] {
                config.instances.push(InstanceConfig {
                    surface: Some(SurfaceConfig {
                        hidden: Some(false),
                        ..Default::default()
                    }),
                    ..InstanceConfig::new(id.clone())
                });
            }
            info.config = Arc::new(config);
            sidebar.apply(ProcessId::from(3), Some(&info));
            assert!(north_on.is_active());
            assert!(!south_on.is_active());
        });
    }

    /// The signal send button emits the active signal for the
    /// selected process; without a selection the group stays
    /// insensitive and nothing goes out.
    #[test]
    fn signal_send_emits_active_signal() {
        gtk_test(|| {
            if !gtk4::is_initialized() && adw::init().is_err() {
                return;
            }
            let (tx, rx) = async_channel::unbounded();
            let sidebar = Sidebar::new(tx);
            let sigkill = find_toggle(&sidebar.widget.clone().upcast(), "KILL").unwrap();
            let send_button = sigkill
                .parent()
                .and_then(|group| group.next_sibling())
                .and_then(|widget| widget.downcast::<Button>().ok())
                .unwrap();

            send_button.emit_clicked();
            assert!(rx.try_recv().is_err());

            sidebar.set_process(Some(&row(3)));
            drain_profile_fetch(&rx);
            sigkill.set_active(true);
            send_button.emit_clicked();
            let Ok(UiCommand::SendSignal(id, signal)) = rx.try_recv() else {
                panic!("expected a SendSignal command");
            };
            assert_eq!(id, ProcessId::from(3));
            assert_eq!(signal, Signal::Sigkill);
        });
    }
}
