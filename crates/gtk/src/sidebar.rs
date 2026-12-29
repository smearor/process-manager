//! `sidebar` - the contract panel on the right of the process list:
//! one `adw::PreferencesGroup` per `io.smearor.*1` sub-interface
//! (Rotation / Style / Surface), each row showing the process's
//! current contract state and pushing setter commands on change.
//!
//! Rows read from `ProcessInfo.config.*` (the desired-state the
//! daemon's contract getters serve) plus `ProcessInfo.rotation` for
//! the live orientation. Edits flow out as [`UiCommand`]s; a guard
//! flag keeps the populate pass from echoing values back.

use std::cell::Cell;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::Duration;
use std::time::Instant;

use adw::prelude::*;
use async_channel::Sender;
use i18n_embed_fl::fl;
use process_manager_client::presentation_model::ExclusiveZone;
use process_manager_client::presentation_model::PresentationProperty;
use process_manager_client::presentation_model::property as presentation_property;
use process_manager_client::rotation_model::AnimationKind;
use process_manager_client::rotation_model::FillStrategy;
use process_manager_client::rotation_model::RotationProperty;
use process_manager_client::rotation_model::property as rotation_property;
use process_manager_client::theme_model::ColorScheme;
use process_manager_client::theme_model::NamedColors;
use process_manager_client::theme_model::StyleProperty;
use process_manager_client::theme_model::property as theme_property;
use process_manager_client::translucency_model::AnimationEasing;
use process_manager_client::translucency_model::SurfaceProperty;
use process_manager_client::translucency_model::property as surface_property;
use process_manager_model::ProcessId;
use process_manager_model::ProcessInfo;
use process_manager_model::Signal;
use process_manager_model::SmearorInterface;
use smearor_commons_geometry::Factor;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_layer::AnchorEdge;
use smearor_commons_layer::Anchors;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::KeyboardInteractivity;
use smearor_commons_layer::Margins;
use smearor_commons_layer::SmearorLayer;
use smearor_commons_timing::Milliseconds;

use crate::command::UiCommand;
use crate::format;
use crate::i18n::language_loader;
use crate::row::ProcessRow;

/// `FillStrategy` combo order - indices map 1:1 to the model.
const FILL_STRATEGIES: &[FillStrategy] = &[FillStrategy::Fit, FillStrategy::Cover, FillStrategy::Clamp];
/// `AnimationKind` combo order.
const ANIMATION_KINDS: &[AnimationKind] = &[AnimationKind::Rotation, AnimationKind::RotationZoom];
/// `ColorScheme` combo order.
const COLOR_SCHEMES: &[ColorScheme] = &[
    ColorScheme::Default,
    ColorScheme::PreferLight,
    ColorScheme::PreferDark,
    ColorScheme::ForceLight,
    ColorScheme::ForceDark,
];
/// `DisplayMode` combo order (Presentation1 `Mode`).
const DISPLAY_MODES: &[DisplayMode] = &[DisplayMode::Windowed, DisplayMode::Fullscreen, DisplayMode::Layer];
/// `KeyboardInteractivity` combo order (Presentation1).
const KEYBOARD_INTERACTIVITIES: &[KeyboardInteractivity] = &[KeyboardInteractivity::None, KeyboardInteractivity::Exclusive, KeyboardInteractivity::OnDemand];
/// `AnchorEdge` order - one child row per edge in the anchors/margins
/// expanders.
const ANCHOR_EDGES: &[AnchorEdge] = AnchorEdge::ALL.as_slice();
/// `SmearorLayer` combo order (Presentation1 `Layer`).
const SMEAROR_LAYERS: &[SmearorLayer] = &[SmearorLayer::Background, SmearorLayer::Bottom, SmearorLayer::Top, SmearorLayer::Overlay];
/// `AnimationEasing` combo order.
const ANIMATION_EASINGS: &[AnimationEasing] = &[
    AnimationEasing::Linear,
    AnimationEasing::EaseIn,
    AnimationEasing::EaseOut,
    AnimationEasing::EaseInOut,
    AnimationEasing::EaseOutCubic,
    AnimationEasing::EaseOutSine,
];
/// Signals offered by the action group's choice: the horizontal
/// group carries short labels, the tooltip keeps the full name.
const SIGNALS: &[(Signal, &str, &str)] = &[
    (Signal::Sigterm, "TERM", "SIGTERM"),
    (Signal::Sigint, "INT", "SIGINT"),
    (Signal::Sighup, "HUP", "SIGHUP"),
    (Signal::Sigkill, "KILL", "SIGKILL"),
    (Signal::Sigusr1, "USR1", "SIGUSR_1"),
    (Signal::Sigusr2, "USR2", "SIGUSR_2"),
];

/// The contract command factory: rows call `send(|id| ...)` with a
/// closure building the [`UiCommand`] for the selected process.
type Send = Rc<dyn Fn(&dyn Fn(ProcessId) -> UiCommand)>;

/// The per-row `ProcessInfo -> widget` applier list, run on every
/// `apply`.
type Populators = RefCell<Vec<Box<dyn Fn(&ProcessInfo)>>>;

/// How long `apply` skips populates after a setter went out - covers
/// the immediate post-set snapshot fetch that would otherwise read
/// the animating mid-state and revert the edit.
const POPULATE_HOLD: Duration = Duration::from_millis(1200);
/// When the deferred re-fetch asks the child for its settled state -
/// past the capped 5000ms animation duration.
const SETTLE_REFETCH: Duration = Duration::from_millis(5500);

/// The sidebar's widget plus its populate entry point.
pub struct Sidebar {
    /// The panel widget - install as `OverlaySplitView`'s sidebar.
    pub widget: gtk4::ScrolledWindow,
    /// Currently targeted process (set on selection change).
    selected: Rc<Cell<Option<ProcessId>>>,
    /// Suppresses send-back while `apply` writes widget state.
    updating: Rc<Cell<bool>>,
    /// Per-row `ProcessInfo -> widget` appliers, run on every fetch.
    populators: Populators,
    /// The process-action group - insensitive without a selection.
    actions: adw::PreferencesGroup,
    /// The info rows at the sidebar's top, filled by `set_process`.
    info: InfoGroup,
    /// Populates are skipped while this is in the future - setters
    /// bump it so a fetch mid-animation cannot revert the user's
    /// just-entered value to the animating intermediate state.
    populate_hold: Rc<Cell<Option<Instant>>>,
}

impl Sidebar {
    /// Remembers which process the next setter commands target, fills
    /// the info group and gates the action rows on there being one.
    /// A selection change also clears the populate hold - another
    /// process's fetch must not be suppressed by this one's edit.
    pub fn set_process(&self, process: Option<&ProcessRow>) {
        self.populate_hold.set(None);
        self.selected.set(process.map(|row| ProcessId::from(row.id)));
        self.actions.set_sensitive(process.is_some());
        self.info.group.set_sensitive(process.is_some());
        let texts: [String; 7] = process.map_or_else(Default::default, |row| {
            [
                row.id.to_string(),
                row.pid.to_string(),
                row.label.clone(),
                row.program.clone(),
                row.state.clone(),
                format::uptime(row.spawned_at),
                row.restarts.to_string(),
            ]
        });
        for (value, text) in self.info.values.iter().zip(texts) {
            value.set_text(&text);
        }
    }

    /// The currently targeted process, if any.
    pub fn process(&self) -> Option<ProcessId> {
        self.selected.get()
    }

    /// Pushes a fetched `ProcessInfo` into every row; `None` resets
    /// to defaults (the id vanished between selection and fetch).
    /// Replies for a stale selection are dropped, and replies landing
    /// inside `populate_hold` are skipped - the child animates to the
    /// value the user just set, so a fetch now would read the animated
    /// mid-state and visibly revert the field.
    pub fn apply(&self, id: ProcessId, info: Option<&ProcessInfo>) {
        if self.selected.get() != Some(id) {
            return;
        }
        if self.populate_hold.get().is_some_and(|until| Instant::now() < until) {
            return;
        }
        self.updating.set(true);
        if let Some(info) = info {
            for populate in self.populators.borrow().iter() {
                populate(info);
            }
        }
        self.updating.set(false);
    }
}

/// Builds the contract sidebar; `commands` carries the setter
/// traffic to the client runtime.
pub fn build(commands: Sender<UiCommand>) -> Sidebar {
    let loader = language_loader();
    let selected = Rc::new(Cell::new(None::<ProcessId>));
    let updating = Rc::new(Cell::new(false));
    let populate_hold = Rc::new(Cell::new(None::<Instant>));
    let populators = RefCell::new(Vec::<Box<dyn Fn(&ProcessInfo)>>::new());

    let page = adw::PreferencesPage::new();
    let send = sender(&commands, &selected, &updating, &populate_hold);

    // Process info - the selected row's data, for orientation before
    // acting on it.
    let info_group = adw::PreferencesGroup::builder().title(fl!(loader, "group-process")).build();
    let mut info_values = Vec::new();
    for title in [
        fl!(loader, "col-id"),
        fl!(loader, "col-pid"),
        fl!(loader, "col-label"),
        fl!(loader, "col-program"),
        fl!(loader, "col-state"),
        fl!(loader, "col-uptime"),
        fl!(loader, "col-restarts"),
    ] {
        let value = gtk4::Label::builder().selectable(true).ellipsize(gtk4::pango::EllipsizeMode::End).build();
        let row = adw::ActionRow::builder().title(title).build();
        row.add_suffix(&value);
        info_group.add(&row);
        info_values.push(value);
    }
    info_group.set_sensitive(false);
    page.add(&info_group);

    // Process actions - the former header-bar controls, scoped to the
    // selected process through the same `send` guard as the contract
    // rows.
    let actions_group = adw::PreferencesGroup::builder().title(fl!(loader, "group-actions")).build();
    let restart = gtk4::Button::builder()
        .child(
            &adw::ButtonContent::builder()
                .icon_name("emblem-synchronizing-symbolic")
                .label(fl!(loader, "action-restart"))
                .build(),
        )
        .valign(gtk4::Align::Center)
        .build();
    let stop = gtk4::Button::builder()
        .child(
            &adw::ButtonContent::builder()
                .icon_name("process-stop-symbolic")
                .label(fl!(loader, "action-stop"))
                .build(),
        )
        .valign(gtk4::Align::Center)
        .build();
    stop.add_css_class("destructive-action");
    {
        let send = send.clone();
        restart.connect_clicked(move |_| send(&|id| UiCommand::Restart(id)));
    }
    {
        let send = send.clone();
        stop.connect_clicked(move |_| send(&|id| UiCommand::Stop(id)));
    }
    let process_row = adw::ActionRow::builder().title(fl!(loader, "row-process")).build();
    process_row.add_suffix(&restart);
    process_row.add_suffix(&stop);
    actions_group.add(&process_row);

    // The signal choice only parametrizes the send button - unlike the
    // contract toggles it must not fire on selection.
    let signal_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    signal_box.add_css_class("linked");
    signal_box.set_valign(gtk4::Align::Center);
    let mut signal_buttons = Vec::new();
    for (_, name, tooltip) in SIGNALS {
        let button = gtk4::ToggleButton::with_label(name);
        button.set_tooltip_text(Some(tooltip));
        if let Some(first) = signal_buttons.first() {
            button.set_group(Some(first));
        }
        signal_buttons.push(button);
    }
    if let Some(first) = signal_buttons.first() {
        first.set_active(true);
    }
    for button in &signal_buttons {
        signal_box.append(button);
    }
    let signal_send = gtk4::Button::builder()
        .icon_name("mail-send-symbolic")
        .valign(gtk4::Align::Center)
        .tooltip_text(fl!(loader, "action-send-signal"))
        .build();
    {
        let send = send.clone();
        signal_send.connect_clicked(move |_| {
            let index = signal_buttons.iter().position(|button| button.is_active()).unwrap_or(0);
            send(&|id| UiCommand::SendSignal(id, SIGNALS[index].0));
        });
    }
    let signal_row = adw::ActionRow::builder().title(fl!(loader, "action-signal")).build();
    signal_row.add_suffix(&signal_box);
    signal_row.add_suffix(&signal_send);
    actions_group.add(&signal_row);
    actions_group.set_sensitive(false);
    page.add(&actions_group);

    // io.smearor.Rotation1
    let rotation_group = adw::PreferencesGroup::builder().title(fl!(loader, "group-rotation")).build();

    let rotation_degrees = slider(
        &fl!(loader, "row-rotation"),
        0.0,
        360.0,
        15.0,
        0,
        &[
            (0.0, Some("0")),
            (90.0, Some("90")),
            (180.0, Some("180")),
            (270.0, Some("270")),
            (360.0, Some("360")),
        ],
    );
    connect_slider(&rotation_degrees, &updating, send.clone(), |id, value| {
        UiCommand::SetRotation(id, RotationProperty::Rotation(value))
    });
    populate_slider(&populators, &rotation_degrees, |info| {
        info.rotation
            .map(|rotation| rotation.degrees())
            .or_else(|| {
                info.config
                    .rotation
                    .as_ref()
                    .and_then(|config| config.rotation)
                    .map(|rotation| rotation.degrees())
            })
            .unwrap_or(0.0)
    });
    let fill = toggle(&fl!(loader, "row-fill"), send.clone(), |id, value| UiCommand::SetRotation(id, RotationProperty::Fill(value)));
    populate_toggle(&populators, &fill, |info| {
        info.config.rotation.as_ref().and_then(|config| config.fill).unwrap_or(false) as u32
    });
    let fill_strategy = toggle_group(&fl!(loader, "row-fill-strategy"), &["fit", "cover", "clamp"], send.clone(), |id, index| {
        UiCommand::SetRotation(id, RotationProperty::FillStrategy(FILL_STRATEGIES[index as usize]))
    });
    populate_toggle(&populators, &fill_strategy, |info| {
        info.config
            .rotation
            .as_ref()
            .and_then(|config| config.fill_strategy)
            .map(|strategy| FILL_STRATEGIES.iter().position(|entry| *entry == strategy).unwrap_or(0) as u32)
            .unwrap_or(0)
    });
    let natural_child_size = toggle(&fl!(loader, "row-natural-child-size"), send.clone(), |id, value| {
        UiCommand::SetRotation(id, RotationProperty::NaturalChildSize(value))
    });
    populate_toggle(&populators, &natural_child_size, |info| {
        info.config.rotation.as_ref().and_then(|config| config.natural_child_size).unwrap_or(false) as u32
    });
    let measure_rotated_bounds = toggle(&fl!(loader, "row-measure-rotated-bounds"), send.clone(), |id, value| {
        UiCommand::SetRotation(id, RotationProperty::MeasureRotatedBounds(value))
    });
    populate_toggle(&populators, &measure_rotated_bounds, |info| {
        info.config.rotation.as_ref().and_then(|config| config.measure_rotated_bounds).unwrap_or(false) as u32
    });
    let gesture_rotation = toggle(&fl!(loader, "row-gesture-rotation"), send.clone(), |id, value| {
        UiCommand::SetRotation(id, RotationProperty::GestureRotation(value))
    });
    populate_toggle(&populators, &gesture_rotation, |info| {
        info.config.rotation.as_ref().and_then(|config| config.gesture_rotation).unwrap_or(false) as u32
    });
    let animations = toggle(&fl!(loader, "row-animations"), send.clone(), |id, value| {
        UiCommand::SetRotation(id, RotationProperty::Animations(value))
    });
    populate_toggle(&populators, &animations, |info| {
        info.config.rotation.as_ref().and_then(|config| config.animations).unwrap_or(false) as u32
    });
    let animation_speed = slider(
        &fl!(loader, "row-animation-speed"),
        0.0,
        5000.0,
        50.0,
        0,
        &[
            (0.0, Some("0")),
            (1000.0, Some("1s")),
            (2000.0, Some("2s")),
            (3000.0, Some("3s")),
            (4000.0, Some("4s")),
            (5000.0, Some("5s")),
        ],
    );
    connect_slider(&animation_speed, &updating, send.clone(), |id, value| {
        UiCommand::SetRotation(id, RotationProperty::AnimationSpeedMs(Milliseconds::new(value as u64)))
    });
    populate_slider(&populators, &animation_speed, |info| {
        info.config
            .rotation
            .as_ref()
            .and_then(|config| config.animation_speed_ms)
            .map(|ms| ms.as_u64() as f64)
            .unwrap_or(0.0)
    });
    let animation_overshoot = slider(
        &fl!(loader, "row-animation-overshoot"),
        0.0,
        5.0,
        0.05,
        2,
        &[
            (0.0, Some("0")),
            (1.0, Some("1")),
            (2.0, Some("2")),
            (3.0, Some("3")),
            (4.0, Some("4")),
            (5.0, Some("5")),
        ],
    );
    connect_slider(&animation_overshoot, &updating, send.clone(), |id, value| {
        UiCommand::SetRotation(id, RotationProperty::AnimationOvershoot(Factor::new(value)))
    });
    populate_slider(&populators, &animation_overshoot, |info| {
        info.config
            .rotation
            .as_ref()
            .and_then(|config| config.animation_overshoot)
            .map(|factor| factor.as_f64())
            .unwrap_or(0.0)
    });
    let animation_zoom = slider(
        &fl!(loader, "row-animation-zoom"),
        0.0,
        1.0,
        0.05,
        2,
        &[(0.0, Some("0")), (0.25, None), (0.5, Some("0.5")), (0.75, None), (1.0, Some("1"))],
    );
    connect_slider(&animation_zoom, &updating, send.clone(), |id, value| {
        UiCommand::SetRotation(id, RotationProperty::AnimationZoom(ScaleFactor::new(value)))
    });
    populate_slider(&populators, &animation_zoom, |info| {
        info.config
            .rotation
            .as_ref()
            .and_then(|config| config.animation_zoom)
            .map(|factor| factor.as_f64())
            .unwrap_or(0.0)
    });
    let animation_kind = toggle_group(&fl!(loader, "row-animation-kind"), &["rotation", "rotation-zoom"], send.clone(), |id, index| {
        UiCommand::SetRotation(id, RotationProperty::AnimationKind(ANIMATION_KINDS[index as usize]))
    });
    populate_toggle(&populators, &animation_kind, |info| {
        info.config
            .rotation
            .as_ref()
            .and_then(|config| config.animation_kind)
            .map(|kind| ANIMATION_KINDS.iter().position(|entry| *entry == kind).unwrap_or(0) as u32)
            .unwrap_or(0)
    });
    let input_region = toggle(&fl!(loader, "row-input-region"), send.clone(), |id, value| {
        UiCommand::SetRotation(id, RotationProperty::InputRegion(value))
    });
    populate_toggle(&populators, &input_region, |info| {
        info.config.rotation.as_ref().and_then(|config| config.input_region).unwrap_or(false) as u32
    });
    for row in [
        rotation_degrees.row().upcast_ref::<adw::PreferencesRow>(),
        fill.row().upcast_ref(),
        fill_strategy.row().upcast_ref(),
        natural_child_size.row().upcast_ref(),
        measure_rotated_bounds.row().upcast_ref(),
        gesture_rotation.row().upcast_ref(),
        animations.row().upcast_ref(),
        animation_speed.row().upcast_ref(),
        animation_overshoot.row().upcast_ref(),
        animation_zoom.row().upcast_ref(),
        animation_kind.row().upcast_ref(),
        input_region.row().upcast_ref(),
    ] {
        rotation_group.add(row);
    }
    for (widget, name) in [
        (rotation_degrees.row().upcast_ref::<adw::PreferencesRow>(), rotation_property::ROTATION.as_str()),
        (fill.row().upcast_ref(), rotation_property::FILL.as_str()),
        (fill_strategy.row().upcast_ref(), rotation_property::FILL_STRATEGY.as_str()),
        (natural_child_size.row().upcast_ref(), rotation_property::NATURAL_CHILD_SIZE.as_str()),
        (measure_rotated_bounds.row().upcast_ref(), rotation_property::MEASURE_ROTATED_BOUNDS.as_str()),
        (gesture_rotation.row().upcast_ref(), rotation_property::GESTURE_ROTATION.as_str()),
        (animations.row().upcast_ref(), rotation_property::ANIMATIONS.as_str()),
        (animation_speed.row().upcast_ref(), rotation_property::ANIMATION_SPEED_MS.as_str()),
        (animation_overshoot.row().upcast_ref(), rotation_property::ANIMATION_OVERSHOOT.as_str()),
        (animation_zoom.row().upcast_ref(), rotation_property::ANIMATION_ZOOM.as_str()),
        (animation_kind.row().upcast_ref(), rotation_property::ANIMATION_KIND.as_str()),
        (input_region.row().upcast_ref(), rotation_property::INPUT_REGION.as_str()),
    ] {
        populate_supported(&populators, widget, name, ContractReport::Rotation);
    }
    populate_group_visibility(&populators, &rotation_group, SmearorInterface::Rotation);
    page.add(&rotation_group);

    // io.smearor.Style1
    let style_group = adw::PreferencesGroup::builder().title(fl!(loader, "group-style")).build();
    let color_scheme = toggle_group_visual(
        &fl!(loader, "row-color-scheme"),
        &[
            ToggleOption::icon("default", "computer-symbolic"),
            ToggleOption::icon("prefer-light", "display-brightness-symbolic"),
            ToggleOption::icon("prefer-dark", "night-light-symbolic"),
            ToggleOption::icon("force-light", "weather-clear-symbolic"),
            ToggleOption::icon("force-dark", "weather-clear-night-symbolic"),
        ],
        send.clone(),
        |id, index| UiCommand::SetStyle(id, StyleProperty::ColorScheme(COLOR_SCHEMES[index as usize])),
    );
    populate_toggle(&populators, &color_scheme, |info| {
        info.config
            .style
            .as_ref()
            .and_then(|config| config.color_scheme)
            .map(|scheme| COLOR_SCHEMES.iter().position(|entry| *entry == scheme).unwrap_or(0) as u32)
            .unwrap_or(0)
    });
    let theme_name = entry(&fl!(loader, "row-theme-name"), send.clone(), |id, text| {
        UiCommand::SetStyle(id, StyleProperty::ThemeName(text))
    });
    populators.borrow_mut().push(Box::new({
        let row = theme_name.clone();
        move |info| {
            row.set_text(info.config.style.as_ref().and_then(|config| config.theme_name.as_deref()).unwrap_or(""));
        }
    }));
    // Installed GTK4 themes as one optional toggle group - themes are
    // discovered by scanning the dirs `gtk-theme-name` resolves
    // through. No active button means the current name came from the
    // entry above (or is unset).
    let themes = installed_gtk_themes();
    let theme_expander = adw::ExpanderRow::builder()
        .title(fl!(loader, "row-themes-installed"))
        .show_enable_switch(false)
        .build();
    let theme_buttons: Rc<Vec<gtk4::ToggleButton>> = Rc::new(themes.iter().map(|name| gtk4::ToggleButton::with_label(name)).collect());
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
                send(&|id| UiCommand::SetStyle(id, StyleProperty::ThemeName(name.clone())));
                return;
            }
            // Deactivation only clears the name if no sibling ended
            // up active - a switch deactivates before it activates,
            // and a populate pass must not emit at all.
            let suppressed = updating.get();
            let send = send.clone();
            let all = all.clone();
            gtk4::glib::idle_add_local_once(move || {
                if !suppressed && !all.iter().any(|sibling| sibling.is_active()) {
                    send(&|id| UiCommand::SetStyle(id, StyleProperty::ThemeName(String::new())));
                }
            });
        });
    }
    if !themes.is_empty() {
        let theme_flow = gtk4::FlowBox::builder()
            .selection_mode(gtk4::SelectionMode::None)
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
        style_group.add(&theme_expander);
        populators.borrow_mut().push(Box::new({
            let names = themes.clone();
            let buttons = theme_buttons.clone();
            move |info| {
                let current = info.config.style.as_ref().and_then(|config| config.theme_name.as_deref());
                for (button, name) in buttons.iter().zip(names.iter()) {
                    button.set_active(current == Some(name.as_str()));
                }
            }
        }));
    }
    let named_colors = named_colors_editor(&fl!(loader, "row-named-colors"), send.clone());
    populators.borrow_mut().push(Box::new({
        let editor = named_colors.clone();
        move |info| {
            editor.set_map(
                info.config
                    .style
                    .as_ref()
                    .and_then(|config| config.named_colors.as_ref())
                    .map(|colors| BTreeMap::<String, String>::from(colors.clone()))
                    .unwrap_or_default(),
            );
            editor.set_known_names(info.style_report.known_color_names.iter().map(|name| name.as_str().to_string()).collect());
        }
    }));
    for row in [
        color_scheme.row().upcast_ref::<adw::PreferencesRow>(),
        theme_name.upcast_ref(),
        named_colors.widget.upcast_ref(),
    ] {
        style_group.add(row);
    }
    for (widget, name) in [
        (color_scheme.row().upcast_ref::<adw::PreferencesRow>(), theme_property::COLOR_SCHEME.as_str()),
        (theme_name.upcast_ref(), theme_property::THEME_NAME.as_str()),
        (theme_expander.upcast_ref(), theme_property::THEME_NAME.as_str()),
        (named_colors.widget.upcast_ref(), theme_property::NAMED_COLORS.as_str()),
    ] {
        populate_supported(&populators, widget, name, ContractReport::Style);
    }
    populate_group_visibility(&populators, &style_group, SmearorInterface::Style);
    page.add(&style_group);

    // io.smearor.Surface1
    let surface_group = adw::PreferencesGroup::builder().title(fl!(loader, "group-surface")).build();
    let background_color = color_row(&fl!(loader, "row-background-color"));
    let background_opacity = slider(
        &fl!(loader, "row-background-opacity"),
        0.0,
        1.0,
        0.05,
        2,
        &[(0.0, Some("0%")), (0.25, None), (0.5, Some("50%")), (0.75, None), (1.0, Some("100%"))],
    );
    connect_background(&background_color, &background_opacity, &updating, send.clone(), false);
    let child_background_color = color_row(&fl!(loader, "row-child-background-color"));
    let child_background_opacity = slider(
        &fl!(loader, "row-child-background-opacity"),
        0.0,
        1.0,
        0.05,
        2,
        &[(0.0, Some("0%")), (0.25, None), (0.5, Some("50%")), (0.75, None), (1.0, Some("100%"))],
    );
    connect_background(&child_background_color, &child_background_opacity, &updating, send.clone(), true);
    populators.borrow_mut().push(Box::new({
        let color = background_color.clone();
        let scale = background_opacity.scale.clone();
        move |info| {
            color.set_hex(
                &info
                    .config
                    .surface
                    .as_ref()
                    .and_then(|config| config.background_color)
                    .map(|color| color.to_string())
                    .unwrap_or_default(),
            );
            scale.set_value(
                info.config
                    .surface
                    .as_ref()
                    .and_then(|config| config.background_opacity)
                    .map(|alpha| alpha.as_f64())
                    .unwrap_or(0.0),
            );
        }
    }));
    populators.borrow_mut().push(Box::new({
        let color = child_background_color.clone();
        let scale = child_background_opacity.scale.clone();
        move |info| {
            color.set_hex(
                &info
                    .config
                    .surface
                    .as_ref()
                    .and_then(|config| config.child_background_color)
                    .map(|color| color.to_string())
                    .unwrap_or_default(),
            );
            scale.set_value(
                info.config
                    .surface
                    .as_ref()
                    .and_then(|config| config.child_background_opacity)
                    .map(|alpha| alpha.as_f64())
                    .unwrap_or(0.0),
            );
        }
    }));
    let click_through = toggle(&fl!(loader, "row-click-through"), send.clone(), |id, value| {
        UiCommand::SetSurface(id, SurfaceProperty::ClickThrough(value))
    });
    populate_toggle(&populators, &click_through, |info| {
        info.config.surface.as_ref().and_then(|config| config.click_through).unwrap_or(false) as u32
    });
    let surface_animations = toggle(&fl!(loader, "row-surface-animations"), send.clone(), |id, value| {
        UiCommand::SetSurface(id, SurfaceProperty::Animations(value))
    });
    populate_toggle(&populators, &surface_animations, |info| {
        info.config.surface.as_ref().and_then(|config| config.animations).unwrap_or(false) as u32
    });
    let surface_speed = slider(
        &fl!(loader, "row-surface-animation-speed"),
        0.0,
        5000.0,
        50.0,
        0,
        &[
            (0.0, Some("0")),
            (1000.0, Some("1s")),
            (2000.0, Some("2s")),
            (3000.0, Some("3s")),
            (4000.0, Some("4s")),
            (5000.0, Some("5s")),
        ],
    );
    connect_slider(&surface_speed, &updating, send.clone(), |id, value| {
        UiCommand::SetSurface(id, SurfaceProperty::AnimationSpeedMs(Milliseconds::new(value as u64)))
    });
    populate_slider(&populators, &surface_speed, |info| {
        info.config
            .surface
            .as_ref()
            .and_then(|config| config.animation_speed_ms)
            .map(|ms| ms.as_u64() as f64)
            .unwrap_or(0.0)
    });
    let surface_easing = toggle_group_visual(
        &fl!(loader, "row-animation-easing"),
        &[
            ToggleOption::curve("linear", |x| x),
            ToggleOption::curve("ease-in", |x| x * x),
            ToggleOption::curve("ease-out", |x| 1.0 - (1.0 - x).powi(2)),
            ToggleOption::curve("ease-in-out", |x| if x < 0.5 { 2.0 * x * x } else { 1.0 - 2.0 * (1.0 - x).powi(2) }),
            ToggleOption::curve("ease-out-cubic", |x| 1.0 - (1.0 - x).powi(3)),
            ToggleOption::curve("ease-out-sine", |x| (x * std::f64::consts::FRAC_PI_2).sin()),
        ],
        send.clone(),
        |id, index| UiCommand::SetSurface(id, SurfaceProperty::AnimationEasing(ANIMATION_EASINGS[index as usize])),
    );
    populate_toggle(&populators, &surface_easing, |info| {
        info.config
            .surface
            .as_ref()
            .and_then(|config| config.animation_easing)
            .map(|easing| ANIMATION_EASINGS.iter().position(|entry| *entry == easing).unwrap_or(0) as u32)
            .unwrap_or(0)
    });
    for row in [
        background_color.row().upcast_ref::<adw::PreferencesRow>(),
        background_opacity.row().upcast_ref(),
        child_background_color.row().upcast_ref(),
        child_background_opacity.row().upcast_ref(),
        click_through.row().upcast_ref(),
        surface_animations.row().upcast_ref(),
        surface_speed.row().upcast_ref(),
        surface_easing.row().upcast_ref(),
    ] {
        surface_group.add(row);
    }
    for (widget, name) in [
        (background_color.row().upcast_ref::<adw::PreferencesRow>(), surface_property::BACKGROUND_COLOR.as_str()),
        (background_opacity.row().upcast_ref(), surface_property::BACKGROUND_OPACITY.as_str()),
        (child_background_color.row().upcast_ref(), surface_property::CHILD_BACKGROUND_COLOR.as_str()),
        (child_background_opacity.row().upcast_ref(), surface_property::CHILD_BACKGROUND_OPACITY.as_str()),
        (click_through.row().upcast_ref(), surface_property::CLICK_THROUGH.as_str()),
        (surface_animations.row().upcast_ref(), surface_property::ANIMATIONS.as_str()),
        (surface_speed.row().upcast_ref(), surface_property::ANIMATION_SPEED_MS.as_str()),
        (surface_easing.row().upcast_ref(), surface_property::ANIMATION_EASING.as_str()),
    ] {
        populate_supported(&populators, widget, name, ContractReport::Surface);
    }
    populate_group_visibility(&populators, &surface_group, SmearorInterface::Surface);
    // The read-only `ClickThroughRegion` shows as the group's
    // subtitle - the same live-state spot `presentation-live-*`
    // uses on the Presentation group. Cairo decomposes a shaped
    // region into hundreds of scanline slices, so the subtitle only
    // carries the rect count plus the bounding box; the raw list
    // sits on the tooltip.
    populators.borrow_mut().push(Box::new({
        let group = surface_group.clone();
        move |info| {
            let region = info.surface_report.click_through_region.as_ref().filter(|region| !region.is_empty());
            let description = region
                .map(|region| {
                    let rects = region.rects();
                    let min_x = rects.iter().map(|rect| rect.min.x).min().unwrap_or_default();
                    let min_y = rects.iter().map(|rect| rect.min.y).min().unwrap_or_default();
                    let max_x = rects.iter().map(|rect| rect.min.x + rect.size.x).max().unwrap_or_default();
                    let max_y = rects.iter().map(|rect| rect.min.y + rect.size.y).max().unwrap_or_default();
                    let width = max_x - min_x;
                    let height = max_y - min_y;
                    let count = rects.len() as i64;
                    format!(
                        "{}, {}",
                        fl!(language_loader(), "surface-live-region-rects", rects = count),
                        fl!(language_loader(), "surface-live-region-bounds", x = min_x, y = min_y, w = width, h = height)
                    )
                })
                .unwrap_or_else(|| "-".to_string());
            group.set_description(Some(&format!("{} {}", fl!(language_loader(), "surface-live-region"), description)));
            let tooltip = region.map(|region| {
                region
                    .rects()
                    .iter()
                    .map(|rect| format!("({},{}) {}x{}", rect.min.x, rect.min.y, rect.size.x, rect.size.y))
                    .collect::<Vec<_>>()
                    .join(", ")
            });
            group.set_tooltip_text(tooltip.as_deref());
        }
    }));
    page.add(&surface_group);

    // io.smearor.Presentation1
    let presentation_group = adw::PreferencesGroup::builder().title(fl!(loader, "group-presentation")).build();
    let mode = toggle_group(&fl!(loader, "row-presentation-mode"), &["windowed", "fullscreen", "layer"], send.clone(), |id, index| {
        UiCommand::SetPresentation(id, PresentationProperty::Mode(DISPLAY_MODES[index as usize]))
    });
    populate_toggle(&populators, &mode, |info| {
        info.config
            .presentation
            .as_ref()
            .and_then(|config| config.mode)
            .map(|mode| DISPLAY_MODES.iter().position(|entry| *entry == mode).unwrap_or(0) as u32)
            .unwrap_or(0)
    });
    let layer = toggle_group(
        &fl!(loader, "row-presentation-layer"),
        &["background", "bottom", "top", "overlay"],
        send.clone(),
        |id, index| UiCommand::SetPresentation(id, PresentationProperty::Layer(SMEAROR_LAYERS[index as usize])),
    );
    populate_toggle(&populators, &layer, |info| {
        info.config
            .presentation
            .as_ref()
            .and_then(|config| config.layer)
            .map(|layer| SMEAROR_LAYERS.iter().position(|entry| *entry == layer).unwrap_or(0) as u32)
            .unwrap_or(0)
    });
    let exclusive_zone = toggle(&fl!(loader, "row-exclusive-zone"), send.clone(), |id, value| {
        UiCommand::SetPresentation(id, PresentationProperty::ExclusiveZone(if value { ExclusiveZone::None } else { ExclusiveZone::DontCare }))
    });
    populate_toggle(&populators, &exclusive_zone, |info| {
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
    let anchors_expander = adw::ExpanderRow::builder()
        .title(fl!(loader, "row-presentation-anchors"))
        .show_enable_switch(false)
        .build();
    let anchor_switches: Vec<adw::SwitchRow> = ANCHOR_EDGES
        .iter()
        .zip(&edge_titles)
        .map(|(_, title)| {
            let row = adw::SwitchRow::builder().title(title).build();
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
    let margin_spins: Vec<adw::SpinRow> = ANCHOR_EDGES
        .iter()
        .zip(&edge_titles)
        .map(|(_, title)| {
            let adjustment = gtk4::Adjustment::new(0.0, -512.0, 1024.0, 1.0, 16.0, 0.0);
            let row = adw::SpinRow::new(Some(&adjustment), 4.0, 0);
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
    let keyboard = toggle_group(&fl!(loader, "row-presentation-keyboard"), &["none", "exclusive", "on-demand"], send.clone(), |id, index| {
        UiCommand::SetPresentation(id, PresentationProperty::KeyboardInteractivity(KEYBOARD_INTERACTIVITIES[index as usize]))
    });
    populate_toggle(&populators, &keyboard, |info| {
        info.config
            .presentation
            .as_ref()
            .and_then(|config| config.keyboard_interactivity)
            .map(|mode| KEYBOARD_INTERACTIVITIES.iter().position(|entry| *entry == mode).unwrap_or(0) as u32)
            .unwrap_or(0)
    });
    let workspaces = toggle(&fl!(loader, "row-presentation-workspaces"), send.clone(), |id, value| {
        UiCommand::SetPresentation(id, PresentationProperty::OnAllWorkspaces(value))
    });
    workspaces.row().set_subtitle(&fl!(loader, "presentation-workspaces-desired"));
    populate_toggle(&populators, &workspaces, |info| {
        info.config.presentation.as_ref().and_then(|config| config.on_all_workspaces).unwrap_or(false) as u32
    });
    // The read-only live state (`IsLayer`/`Namespace`) shows as the
    // group's subtitle and gates the layer-only rows: on a toplevel
    // surface `Layer`/`ExclusiveZone` only apply after a `layer` mode
    // pick took effect.
    populators.borrow_mut().push(Box::new({
        let group = presentation_group.clone();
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
        presentation_group.add(row);
    }
    populate_domain(&populators, &mode, DISPLAY_MODES, presentation_property::MODE.as_str(), supported_modes);
    populate_domain(&populators, &layer, SMEAROR_LAYERS, presentation_property::LAYER.as_str(), supported_layers);
    for (widget, name) in [
        (exclusive_zone.row().upcast_ref::<adw::PreferencesRow>(), presentation_property::EXCLUSIVE_ZONE.as_str()),
        (anchors_expander.upcast_ref(), presentation_property::ANCHORS.as_str()),
        (margins_expander.upcast_ref(), presentation_property::MARGINS.as_str()),
        (keyboard.row().upcast_ref(), presentation_property::KEYBOARD_INTERACTIVITY.as_str()),
        (workspaces.row().upcast_ref(), presentation_property::ON_ALL_WORKSPACES.as_str()),
    ] {
        populate_supported(&populators, widget, name, ContractReport::Presentation);
    }
    populate_group_visibility(&populators, &presentation_group, SmearorInterface::Presentation);
    page.add(&presentation_group);

    let widget = gtk4::ScrolledWindow::builder()
        .child(&page)
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .width_request(360)
        .propagate_natural_width(false)
        .vexpand(true)
        .build();
    Sidebar {
        widget,
        selected,
        updating,
        populators,
        actions: actions_group,
        info: InfoGroup {
            group: info_group,
            values: info_values,
        },
        populate_hold,
    }
}

/// `ProcessId`-carrying send closure shared by every row; silent
/// while `updating` (populate pass) or nothing is selected. Every
/// command also bumps the populate hold and queues a deferred
/// re-fetch, so a mid-animation fetch can't revert the edit and the
/// settled target value still lands once the animation ends.
fn sender(commands: &Sender<UiCommand>, selected: &Rc<Cell<Option<ProcessId>>>, updating: &Rc<Cell<bool>>, populate_hold: &Rc<Cell<Option<Instant>>>) -> Send {
    let commands = commands.clone();
    let selected = selected.clone();
    let updating = updating.clone();
    let populate_hold = populate_hold.clone();
    Rc::new(move |command| {
        if updating.get() {
            return;
        }
        if let Some(id) = selected.get() {
            let _ = commands.try_send(command(id));
            populate_hold.set(Some(Instant::now() + POPULATE_HOLD));
            let commands = commands.clone();
            gtk4::glib::timeout_add_local_once(SETTLE_REFETCH, move || {
                let _ = commands.try_send(UiCommand::FetchContract(id));
            });
        }
    })
}

/// The read-only process-info rows shown at the sidebar's top;
/// `values` mirrors the `col-*` column order (id, pid, label,
/// program, state, uptime, restarts).
struct InfoGroup {
    /// The preferences group - insensitive without a selection.
    group: adw::PreferencesGroup,
    /// The value labels in `col-*` order.
    values: Vec<gtk4::Label>,
}

/// A contract row rendered as a linked group of `gtk4::ToggleButton`s.
/// Every boolean and enum option uses this instead of a switch or
/// dropdown, so the current value is always visible at a glance.
#[derive(Clone)]
struct ToggleRow {
    /// The `ActionRow` added to its `PreferencesGroup`.
    widget: adw::ActionRow,
    /// The option buttons in index order; grouped so exactly one is
    /// active at a time.
    buttons: Vec<gtk4::ToggleButton>,
}

impl ToggleRow {
    /// The widget to add to a `PreferencesGroup`.
    fn row(&self) -> &adw::ActionRow {
        &self.widget
    }
}

/// A contract row rendered as a `gtk4::Scale` inside an `ActionRow` -
/// replaces the number spinners. Values snap to `step` when they are
/// sent and changes are debounced so a drag emits one setter command.
#[derive(Clone)]
struct SliderRow {
    /// The `ActionRow` added to its `PreferencesGroup`.
    widget: adw::ActionRow,
    /// The scale widget showing and editing the value.
    scale: gtk4::Scale,
    /// Range lower bound, used to snap outgoing values to `step`.
    min: f64,
    /// The contract step outgoing values are rounded to.
    step: f64,
}

impl SliderRow {
    /// The widget to add to a `PreferencesGroup`.
    fn row(&self) -> &adw::ActionRow {
        &self.widget
    }
}

/// A contract row rendered as a `SmearorColorDialogButton` inside an
/// `ActionRow` - the same in-window color picker technique
/// `smearor-news-flash-gtk` uses (`SmearorDialog` on the nearest
/// `SmearorOverlay`, falling back to the native `GtkColorDialog`).
#[derive(Clone)]
struct ColorRow {
    /// The `ActionRow` added to its `PreferencesGroup`.
    widget: adw::ActionRow,
    /// The swatch button opening the picker.
    button: smearor_dialog::SmearorColorDialogButton,
    /// The button clearing the color back to the contract's unset
    /// state (`""` on the wire).
    clear: gtk4::Button,
    /// Whether a color is currently set - `false` renders as a
    /// transparent swatch and serializes to `""`.
    has_color: Rc<Cell<bool>>,
}

impl ColorRow {
    /// The widget to add to a `PreferencesGroup`.
    fn row(&self) -> &adw::ActionRow {
        &self.widget
    }

    /// Shows a contract color string (`#rgb`/`#rrggbb`/`#rrggbbaa`);
    /// anything unparseable or fully transparent counts as unset.
    fn set_hex(&self, text: &str) {
        let rgba = gtk4::gdk::RGBA::parse(text).unwrap_or_else(|_| gtk4::gdk::RGBA::new(0.0, 0.0, 0.0, 0.0));
        self.has_color.set(rgba.alpha() > 0.0);
        self.clear.set_sensitive(rgba.alpha() > 0.0);
        self.button.set_rgba(rgba);
    }

    /// The current color as `#rrggbb`, or `""` when unset - the
    /// contract's "no color" wire value. The alpha lives in the
    /// separate opacity property of `Set*Background`.
    fn hex(&self) -> String {
        if !self.has_color.get() {
            return String::new();
        }
        rgba_hex(&self.button.rgba())
    }
}

/// `#rrggbb` serialization shared by the color rows and the named
/// colors editor - alpha lives in the separate opacity property.
fn rgba_hex(rgba: &gtk4::gdk::RGBA) -> String {
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", channel(rgba.red()), channel(rgba.green()), channel(rgba.blue()))
}

/// The named-colors editor: an `ExpanderRow` listing one `ActionRow`
/// per map entry (swatch + remove button) plus a trailing add row
/// (name entry + swatch + add button). Every mutation sends the whole
/// `name -> #rrggbb` map as `StyleProperty::NamedColors`.
#[derive(Clone)]
struct NamedColorsEditor {
    /// The `ExpanderRow` added to the style group.
    widget: adw::ExpanderRow,
    /// Current `name -> #rrggbb` contents - the wire value.
    colors: Rc<RefCell<BTreeMap<String, String>>>,
    /// The per-color rows currently inside the expander.
    color_rows: Rc<RefCell<Vec<adw::ActionRow>>>,
    /// The trailing add row - rebuilt last so it stays at the bottom.
    add_row: adw::ActionRow,
    /// The add row's name field - the free-text fallback shown while
    /// the child reported no `KnownColorNames` vocabulary.
    name_entry: gtk4::Entry,
    /// The add row's name picker - shown instead of `name_entry` once
    /// the child declares its named-color slots.
    name_dropdown: gtk4::DropDown,
    /// The vocabulary model behind `name_dropdown`.
    name_list: gtk4::StringList,
    /// The add row's pending color.
    add_swatch: smearor_dialog::SmearorColorDialogButton,
    /// The guarded command emitter shared with the other rows.
    send: Send,
}

impl NamedColorsEditor {
    /// Replaces the map from a populate pass and rebuilds the rows.
    fn set_map(&self, map: BTreeMap<String, String>) {
        *self.colors.borrow_mut() = map;
        self.rebuild();
    }

    /// Swaps the add row's name control: a reported `KnownColorNames`
    /// vocabulary turns the free-text entry into a drop-down of those
    /// names; an empty or absent report keeps free text so GTK apps
    /// without the report stay editable.
    fn set_known_names(&self, names: Vec<String>) {
        let strings: Vec<&str> = names.iter().map(String::as_str).collect();
        self.name_list.splice(0, self.name_list.n_items(), &strings);
        let known = !names.is_empty();
        self.name_dropdown.set_visible(known);
        self.name_entry.set_visible(!known);
    }

    /// Sends the current map through the `send` guard.
    fn fire(&self) {
        let map = self.colors.borrow().clone();
        (self.send)(&|id| UiCommand::SetStyle(id, StyleProperty::NamedColors(NamedColors::from(map.clone()))));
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
    fn named_color_row(&self, name: &str, color: &str) -> adw::ActionRow {
        let row = adw::ActionRow::builder().title(name).subtitle(color).build();
        let swatch = smearor_dialog::SmearorColorDialogButton::new();
        swatch.set_rgba(gtk4::gdk::RGBA::parse(color).unwrap_or_else(|_| gtk4::gdk::RGBA::new(0.0, 0.0, 0.0, 0.0)));
        let remove = gtk4::Button::builder()
            .icon_name("list-remove-symbolic")
            .valign(gtk4::Align::Center)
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

/// `ExpanderRow` editor for `StyleProperty::NamedColors` - replaces
/// the `name=color,...` text entry with one row per pair.
fn named_colors_editor(title: &str, send: Send) -> NamedColorsEditor {
    let loader = language_loader();
    let widget = adw::ExpanderRow::builder().title(title).show_enable_switch(false).build();
    let name_entry = gtk4::Entry::builder()
        .placeholder_text(fl!(loader, "named-color-name"))
        .width_request(110)
        .valign(gtk4::Align::Center)
        .build();
    let name_list = gtk4::StringList::new(&[]);
    let name_dropdown = gtk4::DropDown::builder()
        .model(&name_list)
        .width_request(140)
        .valign(gtk4::Align::Center)
        .visible(false)
        .build();
    let add_swatch = smearor_dialog::SmearorColorDialogButton::new();
    let add_button = gtk4::Button::builder()
        .icon_name("list-add-symbolic")
        .valign(gtk4::Align::Center)
        .tooltip_text(fl!(loader, "action-add"))
        .build();
    add_button.add_css_class("flat");
    let add_row = adw::ActionRow::builder().title(fl!(loader, "named-color-add")).build();
    add_row.add_suffix(&add_button);
    add_row.add_suffix(&add_swatch);
    add_row.add_suffix(&name_dropdown);
    add_row.add_suffix(&name_entry);
    let editor = NamedColorsEditor {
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

/// Names of installed GTK4 themes - dirs under the standard theme
/// search path containing a `gtk-4.0/gtk.css`, which is what
/// `gtk-theme-name` (the property the child sets) resolves through.
fn installed_gtk_themes() -> Vec<String> {
    let mut roots = vec![gtk4::glib::home_dir().join(".themes"), gtk4::glib::user_data_dir().join("themes")];
    roots.extend(gtk4::glib::system_data_dirs().iter().map(|dir| dir.join("themes")));
    let mut names = std::collections::BTreeSet::new();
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

/// One `ToggleRow` option - `child` (icon or drawn glyph) replaces
/// the plain label rendering, with `label` staying as the tooltip.
struct ToggleOption<'a> {
    /// The option name - button text or the child's tooltip.
    label: &'a str,
    /// Optional custom content instead of the label.
    child: Option<gtk4::Widget>,
}

impl<'a> ToggleOption<'a> {
    /// A plain text option.
    fn text(label: &'a str) -> Self {
        Self { label, child: None }
    }

    /// An option rendered as a themed icon.
    fn icon(label: &'a str, icon_name: &'a str) -> Self {
        Self {
            label,
            child: Some(gtk4::Image::from_icon_name(icon_name).upcast()),
        }
    }

    /// An option rendered as a small plot of the easing curve - the
    /// `AnimationEasing` glyphs have no icons in the theme.
    fn curve(label: &'a str, easing: impl Fn(f64) -> f64 + 'static) -> Self {
        Self {
            label,
            child: Some(curve_icon(easing).upcast()),
        }
    }
}

/// A 20px plot of an easing curve `x -> eased y`, stroked in the
/// widget's foreground color.
fn curve_icon(easing: impl Fn(f64) -> f64 + 'static) -> gtk4::DrawingArea {
    const PAD: f64 = 2.0;
    let area = gtk4::DrawingArea::builder().content_width(20).content_height(20).build();
    area.set_draw_func(move |widget, context, width, height| {
        let (width, height) = (width as f64, height as f64);
        context.set_line_width(1.3);
        let color = widget.color();
        context.set_source_rgba(color.red() as f64, color.green() as f64, color.blue() as f64, color.alpha() as f64);
        for step in 0..=32 {
            let x = step as f64 / 32.0;
            let y = easing(x).clamp(0.0, 1.0);
            let (px, py) = (PAD + x * (width - 2.0 * PAD), height - PAD - y * (height - 2.0 * PAD));
            if step == 0 {
                context.move_to(px, py);
            } else {
                context.line_to(px, py);
            }
        }
        let _ = context.stroke();
    });
    area
}

/// `ToggleRow` over `options` in `orientation`, wired to
/// `send(|id| command(id, index))`.
fn toggle_row_build(
    title: &str,
    orientation: gtk4::Orientation,
    options: &[ToggleOption],
    send: Send,
    command: impl Fn(ProcessId, u32) -> UiCommand + 'static,
) -> ToggleRow {
    let widget = adw::ActionRow::builder().title(title).build();
    let group_box = gtk4::Box::new(orientation, 0);
    group_box.add_css_class("linked");
    group_box.set_valign(gtk4::Align::Center);
    let command = Rc::new(command);
    let mut buttons = Vec::new();
    for (index, option) in options.iter().enumerate() {
        let button = match &option.child {
            Some(child) => {
                let button = gtk4::ToggleButton::new();
                button.set_child(Some(child));
                button.set_tooltip_text(Some(option.label));
                button
            }
            None => gtk4::ToggleButton::with_label(option.label),
        };
        if let Some(first) = buttons.first() {
            button.set_group(Some(first));
        }
        let send = send.clone();
        let command = command.clone();
        button.connect_toggled(move |button| {
            if button.is_active() {
                send(&|id| command(id, index as u32));
                return;
            }
            // A grouped ToggleButton can leave the group with no
            // active option when the user clicks the active one;
            // re-activate on idle once the sibling state settled.
            let button = button.clone();
            gtk4::glib::idle_add_local_once(move || {
                let mut child = button.parent().and_then(|parent| parent.first_child());
                let mut any_active = false;
                while let Some(sibling) = child {
                    if sibling.downcast_ref::<gtk4::ToggleButton>().is_some_and(|entry| entry.is_active()) {
                        any_active = true;
                        break;
                    }
                    child = sibling.next_sibling();
                }
                if !any_active {
                    button.set_active(true);
                }
            });
        });
        buttons.push(button);
    }
    for button in &buttons {
        group_box.append(button);
    }
    widget.add_suffix(&group_box);
    ToggleRow { widget, buttons }
}

/// `ToggleRow` over text `items` wired to `send(|id| command(id, index))`.
/// Groups with more than four options stack vertically so every
/// button keeps a readable width in the 360px sidebar.
fn toggle_group(title: &str, items: &[&str], send: Send, command: impl Fn(ProcessId, u32) -> UiCommand + 'static) -> ToggleRow {
    let orientation = if items.len() > 4 {
        gtk4::Orientation::Vertical
    } else {
        gtk4::Orientation::Horizontal
    };
    let options: Vec<ToggleOption> = items.iter().map(|label| ToggleOption::text(label)).collect();
    toggle_row_build(title, orientation, &options, send, command)
}

/// Icon/glyph-bearing `ToggleRow`, always horizontal.
fn toggle_group_visual(title: &str, options: &[ToggleOption], send: Send, command: impl Fn(ProcessId, u32) -> UiCommand + 'static) -> ToggleRow {
    toggle_row_build(title, gtk4::Orientation::Horizontal, options, send, command)
}

/// Boolean contract row - a two-option [`toggle_group`] labelled
/// `choice-off`/`choice-on`, wired to `command(id, enabled)`.
fn toggle(title: &str, send: Send, command: impl Fn(ProcessId, bool) -> UiCommand + 'static) -> ToggleRow {
    let loader = language_loader();
    let off = fl!(loader, "choice-off");
    let on = fl!(loader, "choice-on");
    toggle_group(title, &[off.as_str(), on.as_str()], send, move |id, index| command(id, index == 1))
}

/// `gtk4::Scale` row - range + step + labeled marks; `digits` rounds
/// the shown value. Drags snap to the `step` grid, and within
/// `step*1.5` of a mark the mark wins - e.g. the rotation slider's
/// quarter turns at 0/90/180/270.
fn slider(title: &str, min: f64, max: f64, step: f64, digits: i32, marks: &[(f64, Option<&str>)]) -> SliderRow {
    let adjustment = gtk4::Adjustment::new(0.0, min, max, step, step * 10.0, 0.0);
    let scale = gtk4::Scale::builder()
        .adjustment(&adjustment)
        .draw_value(true)
        .digits(digits)
        .value_pos(gtk4::PositionType::Right)
        .width_request(170)
        .valign(gtk4::Align::Center)
        .build();
    for (value, label) in marks {
        scale.add_mark(*value, gtk4::PositionType::Bottom, *label);
    }
    {
        let mark_values: Vec<f64> = marks.iter().map(|(value, _)| *value).collect();
        let radius = step * 1.5;
        scale.connect_change_value(move |scale, _action, value| {
            let stepped = min + ((value - min) / step).round() * step;
            let target = mark_values
                .iter()
                .copied()
                .filter(|mark| (value - mark).abs() <= radius)
                .min_by(|a, b| (value - a).abs().partial_cmp(&(value - b).abs()).unwrap_or(std::cmp::Ordering::Equal))
                .unwrap_or(stepped);
            if (target - value).abs() > 1e-9 {
                scale.set_value(target);
                gtk4::glib::Propagation::Stop
            } else {
                gtk4::glib::Propagation::Proceed
            }
        });
    }
    let widget = adw::ActionRow::builder().title(title).build();
    widget.add_suffix(&scale);
    SliderRow { widget, scale, min, step }
}

/// Rounds `value` to the nearest `step` above `min` - the contract
/// granularity a drag should emit.
fn snap(value: f64, min: f64, step: f64) -> f64 {
    let snapped = ((value - min) / step).round() * step + min;
    if step < 1.0 { (snapped * 100.0).round() / 100.0 } else { snapped }
}

/// Runs `fire` at most once per `milliseconds` window - slider drags
/// emit the final snapped value, not a mutation per pixel.
fn debounce(milliseconds: u32, fire: impl Fn() + 'static) -> Rc<dyn Fn()> {
    let fire: Rc<dyn Fn()> = Rc::new(fire);
    let generation = Rc::new(Cell::new(0_u64));
    Rc::new(move || {
        let tick = generation.get().wrapping_add(1);
        generation.set(tick);
        let generation = generation.clone();
        let fire = fire.clone();
        gtk4::glib::timeout_add_local_once(std::time::Duration::from_millis(u64::from(milliseconds)), move || {
            if generation.get() == tick {
                fire();
            }
        });
    })
}

/// Wires a [`slider`] row to `send(|id| command(id, snapped))`; the
/// `updating` check happens at signal time so a populate pass never
/// schedules a send-back.
fn connect_slider(slider: &SliderRow, updating: &Rc<Cell<bool>>, send: Send, command: impl Fn(ProcessId, f64) -> UiCommand + 'static) {
    let scale = slider.scale.clone();
    let min = slider.min;
    let step = slider.step;
    let fire = debounce(400, move || {
        let value = snap(scale.value(), min, step);
        send(&|id| command(id, value));
    });
    let updating = updating.clone();
    slider.scale.connect_value_changed(move |_| {
        if !updating.get() {
            fire();
        }
    });
}

/// `ActionRow` + `SmearorColorDialogButton` + clear button - opens the
/// in-window color picker hosted by the `SmearorOverlay` in `app.rs`;
/// the clear button drops the color back to the contract's unset `""`.
fn color_row(title: &str) -> ColorRow {
    let loader = language_loader();
    let button = smearor_dialog::SmearorColorDialogButton::new();
    button.set_valign(gtk4::Align::Center);
    let clear = gtk4::Button::builder()
        .icon_name("edit-clear-symbolic")
        .valign(gtk4::Align::Center)
        .tooltip_text(fl!(loader, "color-clear"))
        .sensitive(false)
        .build();
    clear.add_css_class("flat");
    let widget = adw::ActionRow::builder().title(title).build();
    widget.add_suffix(&clear);
    widget.add_suffix(&button);
    ColorRow {
        widget,
        button,
        clear,
        has_color: Rc::new(Cell::new(false)),
    }
}

/// `adw::EntryRow` - applies on the apply button (`show-apply-button`).
fn entry_row(title: &str) -> adw::EntryRow {
    adw::EntryRow::builder().title(title).show_apply_button(true).build()
}

/// Wires an [`entry_row`] to `send(|id| command(id, text))` on apply.
fn entry(title: &str, send: Send, command: impl Fn(ProcessId, String) -> UiCommand + 'static) -> adw::EntryRow {
    let row = entry_row(title);
    row.connect_apply(move |row| send(&|id| command(id, row.text().to_string())));
    row
}

/// The `SetBackground`/`SetChildBackground` pairs: either member's
/// change ships both current widget values (the contract sets them
/// together); `child` picks the command variant. The picker emits one
/// `rgba` change per Select-click; the opacity slider is debounced.
/// The clear button resets the swatch to transparent, which the
/// `rgba` notify turns into the unset `""` wire value.
fn connect_background(color: &ColorRow, opacity: &SliderRow, updating: &Rc<Cell<bool>>, send: Send, child: bool) {
    let color = color.clone();
    let scale = opacity.scale.clone();
    let fire: Rc<dyn Fn()> = {
        let color = color.clone();
        let scale = scale.clone();
        Rc::new(move || {
            let color = color.hex();
            let opacity = scale.value();
            send(&|id| {
                if child {
                    UiCommand::SetSurfaceChildBackground {
                        id,
                        color: color.clone(),
                        opacity,
                    }
                } else {
                    UiCommand::SetSurfaceBackground {
                        id,
                        color: color.clone(),
                        opacity,
                    }
                }
            });
        })
    };
    color.button.connect_notify_local(Some("rgba"), {
        let color = color.clone();
        let fire = fire.clone();
        let updating = updating.clone();
        move |button, _| {
            let has_color = button.rgba().alpha() > 0.0;
            color.has_color.set(has_color);
            color.clear.set_sensitive(has_color);
            if !updating.get() {
                fire();
            }
        }
    });
    color.clear.connect_clicked({
        let button = color.button.clone();
        move |_| button.set_rgba(gtk4::gdk::RGBA::new(0.0, 0.0, 0.0, 0.0))
    });
    let fire_debounced = debounce(400, move || fire());
    let updating = updating.clone();
    scale.connect_value_changed(move |_| {
        if !updating.get() {
            fire_debounced();
        }
    });
}

/// Registers a `ToggleRow` populate closure - `read` returns the
/// active option index.
fn populate_toggle(populators: &Populators, row: &ToggleRow, read: impl Fn(&ProcessInfo) -> u32 + 'static) {
    let buttons = row.buttons.clone();
    populators.borrow_mut().push(Box::new(move |info| {
        if let Some(button) = buttons.get(read(info) as usize) {
            button.set_active(true);
        }
    }));
}

/// Registers a `SliderRow` populate closure.
fn populate_slider(populators: &Populators, row: &SliderRow, read: impl Fn(&ProcessInfo) -> f64 + 'static) {
    let scale = row.scale.clone();
    populators.borrow_mut().push(Box::new(move |info| scale.set_value(read(info))));
}

/// Which `*Report::supported_properties` a row's visibility gates on.
#[derive(Clone, Copy)]
enum ContractReport {
    /// `io.smearor.Rotation1` rows.
    Rotation,
    /// `io.smearor.Style1` rows.
    Style,
    /// `io.smearor.Surface1` rows.
    Surface,
    /// `io.smearor.Presentation1` rows.
    Presentation,
}

/// The report's `supported_properties` list for a contract group -
/// the D-Bus property names the backend declared.
fn supported_names(info: &ProcessInfo, report: ContractReport) -> &[String] {
    match report {
        ContractReport::Rotation => &info.rotation_report.supported_properties,
        ContractReport::Style => &info.style_report.supported_properties,
        ContractReport::Surface => &info.surface_report.supported_properties,
        ContractReport::Presentation => &info.presentation_report.supported_properties,
    }
}

/// `SupportedProperties` gating: an empty list means no report has
/// landed yet, so the row stays visible until a report names a set
/// the property is absent from.
fn property_supported(supported: &[String], name: &str) -> bool {
    supported.is_empty() || supported.iter().any(|entry| entry == name)
}

/// Registers a `SupportedProperties` visibility populator on a row -
/// the row hides once a report excludes its D-Bus property name.
fn populate_supported(populators: &Populators, widget: &adw::PreferencesRow, name: &'static str, report: ContractReport) {
    let widget = widget.clone();
    populators.borrow_mut().push(Box::new(move |info| {
        widget.set_visible(property_supported(supported_names(info, report), name));
    }));
}

/// `PresentationReport::supported_modes` for `populate_domain`.
fn supported_modes(info: &ProcessInfo) -> &[DisplayMode] {
    &info.presentation_report.supported_modes
}

/// `PresentationReport::supported_layers` for `populate_domain`.
fn supported_layers(info: &ProcessInfo) -> &[SmearorLayer] {
    &info.presentation_report.supported_layers
}

/// Registers the interface-level gate on a contract group: the group
/// stays hidden until a `capabilities` snapshot proves the child
/// serves the interface (most processes serve none, so groups start
/// hidden rather than flashing and collapsing).
fn populate_group_visibility(populators: &Populators, group: &adw::PreferencesGroup, interface: SmearorInterface) {
    group.set_visible(false);
    let group = group.clone();
    populators.borrow_mut().push(Box::new(move |info| {
        group.set_visible(info.capabilities.contains(&interface));
    }));
}

/// Registers the value-domain filter on a toggle group - every
/// button hides when a `Supported*` report excludes its value, and a
/// fully filtered row hides like an unsupported property does.
fn populate_domain<T: PartialEq + Copy + 'static>(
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

#[cfg(test)]
mod tests {
    use super::*;
    use process_manager_client::translucency_model::SurfaceReport;

    /// A minimal `ProcessRow` for `set_process` calls.
    fn row(id: u64) -> ProcessRow {
        ProcessRow {
            id,
            pid: 42,
            label: "test".to_string(),
            program: "app".to_string(),
            state: "RUNNING".to_string(),
            spawned_at: None,
            restarts: 0,
        }
    }

    /// Runs `body` on the shared GTK test thread. `gtk::init` panics
    /// when a second thread initializes, so every widget test sends
    /// its body here; the worker initializes `adw` once. Panics
    /// propagate back so failures still report.
    fn gtk_test(body: impl FnOnce() + std::marker::Send + 'static) {
        use std::marker::Send;
        use std::sync::OnceLock;
        use std::sync::mpsc::Sender;
        use std::sync::mpsc::channel;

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
                let _ = tx.send(std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)));
            }))
            .expect("gtk worker died");
        match rx.recv() {
            Ok(Ok(())) => {}
            Ok(Err(panic)) => std::panic::resume_unwind(panic),
            Err(_) => panic!("gtk worker died"),
        }
    }

    /// Depth-first search for the first widget of type `T`.
    fn find<T: IsA<gtk4::Widget>>(widget: &gtk4::Widget) -> Option<T> {
        let mut child = widget.first_child();
        while let Some(widget) = child {
            if let Ok(found) = widget.clone().downcast::<T>() {
                return Some(found);
            }
            if let Some(found) = find::<T>(&widget) {
                return Some(found);
            }
            child = widget.next_sibling();
        }
        None
    }

    /// Depth-first search collecting every widget of type `T`.
    fn find_all<T: IsA<gtk4::Widget>>(widget: &gtk4::Widget) -> Vec<T> {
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
    fn find_toggle(widget: &gtk4::Widget, text: &str) -> Option<gtk4::ToggleButton> {
        let mut child = widget.first_child();
        while let Some(widget) = child {
            if let Some(button) = widget.downcast_ref::<gtk4::ToggleButton>()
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
    fn find_row(widget: &gtk4::Widget, title: &str) -> Option<adw::ActionRow> {
        let mut child = widget.first_child();
        while let Some(widget) = child {
            if let Some(row) = widget.downcast_ref::<adw::ActionRow>()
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
            label: process_manager_model::Label::new("test"),
            terminate_on_exit: true,
            config: std::sync::Arc::new(
                process_manager_model::ProcessConfig::builder()
                    .command("app")
                    .rotation(Some(smearor_rotation_model::RotationConfig {
                        rotation: Some(process_manager_model::Rotation::from_degrees(180.0)),
                        fill: Some(true),
                        animation_speed_ms: Some(Milliseconds::new(800)),
                        ..Default::default()
                    }))
                    .build(),
            ),
            rotation: None,
            state: process_manager_model::ProcessState::Running,
            spawn_sequence: process_manager_model::SpawnSequence::new(0),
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
            rotation_report: smearor_rotation_model::RotationReport::default(),
            presentation_report: smearor_presentation_model::PresentationReport::default(),
            style_report: process_manager_client::theme_model::StyleReport::default(),
            surface_report: SurfaceReport::default(),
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
            let sidebar = build(tx);
            // Fill's two options - the first Aus/Ein pair in the tree.
            let off = find_toggle(&sidebar.widget.clone().upcast(), "Aus").unwrap();
            let on = find_toggle(&sidebar.widget.clone().upcast(), "Ein").unwrap();

            on.set_active(true);
            assert!(rx.try_recv().is_err());

            sidebar.set_process(Some(&row(3)));
            off.set_active(true);
            let Ok(UiCommand::SetRotation(id, property)) = rx.try_recv() else {
                panic!("expected a SetRotation command");
            };
            assert_eq!(id, ProcessId::from(3));
            assert!(matches!(property, RotationProperty::Fill(false)));

            // The populate pass must not echo widget writes back.
            let info = ProcessInfo {
                id: ProcessId::new(3),
                pid: 42,
                program_name: "app".to_string(),
                label: process_manager_model::Label::new("test"),
                terminate_on_exit: true,
                config: std::sync::Arc::new(
                    process_manager_model::ProcessConfig::builder()
                        .command("app")
                        .rotation(Some(smearor_rotation_model::RotationConfig {
                            fill: Some(true),
                            ..Default::default()
                        }))
                        .build(),
                ),
                rotation: None,
                state: process_manager_model::ProcessState::Running,
                spawn_sequence: process_manager_model::SpawnSequence::new(0),
                spawned_at: None,
                restart_count: 0,
                capabilities: Vec::new(),
                rotation_report: smearor_rotation_model::RotationReport::default(),
                presentation_report: smearor_presentation_model::PresentationReport::default(),
                style_report: process_manager_client::theme_model::StyleReport::default(),
                surface_report: SurfaceReport::default(),
            };
            // Re-selecting clears `populate_hold` (a fresh selection means
            // fresh data is wanted), so apply lands below instead of
            // being skipped inside the setter's hold window.
            sidebar.set_process(Some(&row(3)));
            sidebar.apply(ProcessId::from(3), Some(&info));
            assert!(rx.try_recv().is_err());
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
            let sidebar = build(tx);
            let off = find_toggle(&sidebar.widget.clone().upcast(), "Aus").unwrap();
            let on = find_toggle(&sidebar.widget.clone().upcast(), "Ein").unwrap();
            let scale: gtk4::Scale = find(&sidebar.widget.clone().upcast()).unwrap();
            let info = ProcessInfo {
                id: ProcessId::new(3),
                pid: 42,
                program_name: "app".to_string(),
                label: process_manager_model::Label::new("test"),
                terminate_on_exit: true,
                config: std::sync::Arc::new(
                    process_manager_model::ProcessConfig::builder()
                        .command("app")
                        .rotation(Some(smearor_rotation_model::RotationConfig {
                            rotation: Some(process_manager_model::Rotation::from_degrees(180.0)),
                            fill: Some(true),
                            animation_speed_ms: Some(Milliseconds::new(800)),
                            ..Default::default()
                        }))
                        .build(),
                ),
                rotation: None,
                state: process_manager_model::ProcessState::Running,
                spawn_sequence: process_manager_model::SpawnSequence::new(0),
                spawned_at: None,
                restart_count: 0,
                capabilities: Vec::new(),
                rotation_report: smearor_rotation_model::RotationReport::default(),
                presentation_report: smearor_presentation_model::PresentationReport::default(),
                style_report: process_manager_client::theme_model::StyleReport::default(),
                surface_report: SurfaceReport::default(),
            };

            sidebar.set_process(Some(&row(3)));
            sidebar.apply(ProcessId::from(3), Some(&info));

            assert!(on.is_active());
            assert!(!off.is_active());
            assert_eq!(scale.value(), 180.0);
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

    /// A `SupportedProperties` report hides the rows it excludes;
    /// until one lands every row stays visible.
    #[test]
    fn supported_properties_report_gates_row_visibility() {
        gtk_test(|| {
            if !gtk4::is_initialized() && adw::init().is_err() {
                return;
            }
            let (tx, _rx) = async_channel::unbounded();
            let sidebar = build(tx);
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
            let sidebar = build(tx);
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
            let sidebar = build(tx);
            sidebar.set_process(Some(&row(3)));
            let loader = language_loader();
            let group_titled = |title: String| {
                find_all::<adw::PreferencesGroup>(&sidebar.widget.clone().upcast())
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
            let sidebar = build(tx);
            sidebar.set_process(Some(&row(3)));
            // The surface group's first swatch is `Hintergrundfarbe`;
            // its clear button is the sibling with `edit-clear-symbolic`
            // (the named-colors add row has its own swatch + add button).
            let swatch = find_all::<smearor_dialog::SmearorColorDialogButton>(&sidebar.widget.clone().upcast())
                .into_iter()
                .find(|candidate| {
                    candidate
                        .prev_sibling()
                        .and_then(|sibling| sibling.downcast::<gtk4::Button>().ok())
                        .is_some_and(|button| button.icon_name().as_deref() == Some("edit-clear-symbolic"))
                })
                .unwrap();
            let clear = swatch.prev_sibling().and_then(|widget| widget.downcast::<gtk4::Button>().ok()).unwrap();
            assert!(!clear.is_sensitive());

            swatch.set_rgba(gtk4::gdk::RGBA::new(1.0, 0.0, 0.0, 1.0));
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
            let sidebar = build(tx);
            let sigkill = find_toggle(&sidebar.widget.clone().upcast(), "KILL").unwrap();
            let send_button = sigkill
                .parent()
                .and_then(|group| group.next_sibling())
                .and_then(|widget| widget.downcast::<gtk4::Button>().ok())
                .unwrap();

            send_button.emit_clicked();
            assert!(rx.try_recv().is_err());

            sidebar.set_process(Some(&row(3)));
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
