//! `group-rotation` - the `io.smearor.Rotation1` contract rows:
//! rotation angle, fill strategy, animation tuning and input-region
//! handling, gated on the child serving the interface.

use adw::ActionRow;
use adw::PreferencesGroup;
use adw::PreferencesRow;
use adw::prelude::*;
use gtk4::Align;
use process_manager_client::rotation_model::AnimationKind;
use process_manager_client::rotation_model::FillStrategy;
use process_manager_client::rotation_model::RotationProperty;
use process_manager_client::rotation_model::property as rotation_property;
use process_manager_model::SmearorInterface;
use smearor_commons_geometry::Factor;
use smearor_commons_geometry::QuarterTurn;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_i18n::fl;
use smearor_commons_timing::Milliseconds;
use smearor_rotation_controls::RotationDial;
use smearor_rotation_controls::TurnPick;
use std::rc::Rc;

use crate::command::UiCommand;
use crate::i18n::language_loader;
use crate::sidebar::context::BuildContext;
use crate::sidebar::contract_report::ContractReport;
use crate::sidebar::rotation_backend::ReportRotationBackend;
use crate::sidebar::rows::slider::SliderRow;
use crate::sidebar::rows::toggle::ToggleRow;

/// `FillStrategy` combo order - indices map 1:1 to the model.
const FILL_STRATEGIES: &[FillStrategy] = &[FillStrategy::Fit, FillStrategy::Cover, FillStrategy::Clamp];
/// `AnimationKind` combo order.
const ANIMATION_KINDS: &[AnimationKind] = &[AnimationKind::Rotation, AnimationKind::RotationZoom];

/// Builds the `io.smearor.Rotation1` contract group.
pub(crate) fn build(context: &BuildContext) -> PreferencesGroup {
    let loader = language_loader();
    let send = context.send.clone();
    let updating = context.updating.clone();
    let populators = &context.populators;
    let group = PreferencesGroup::builder().title(fl!(loader, "group-rotation")).build();

    // The rotation controls share one report-backed `RotationBackend`:
    // picks and dial write `SetRotation` through `send`, the populate
    // pass mirrors `ProcessInfo` into it and re-syncs the controls.
    let rotation_backend = Rc::new(ReportRotationBackend::new(send.clone()));
    populators.backend(&rotation_backend);

    let orientation = ActionRow::builder().title(fl!(loader, "row-orientation")).build();
    let orientation_pick = TurnPick::<QuarterTurn>::orientation_glyphs(rotation_backend.clone(), 40);
    orientation_pick.widget.set_valign(Align::Center);
    orientation.add_suffix(&orientation_pick.widget);

    let quarter_turn = ActionRow::builder().title(fl!(loader, "row-quarter-turn")).build();
    let quarter_turn_pick = TurnPick::<QuarterTurn>::side_glyphs(rotation_backend.clone(), 40);
    quarter_turn_pick.widget.set_valign(Align::Center);
    quarter_turn.add_suffix(&quarter_turn_pick.widget);

    let dial = ActionRow::builder().title(fl!(loader, "row-rotation")).build();
    let rotation_dial = RotationDial::new(rotation_backend);
    rotation_dial.widget.set_size_request(160, 160);
    rotation_dial.widget.set_valign(Align::Center);
    dial.add_suffix(&rotation_dial.widget);
    let fill = ToggleRow::boolean(&fl!(loader, "row-fill"), send.clone(), |id, instance, value| {
        UiCommand::SetRotation(id, instance, RotationProperty::Fill(value))
    });
    populators.toggle(&fill, |view| view.rotation_config.and_then(|config| config.fill).unwrap_or(false) as u32);
    let fill_strategy = ToggleRow::group(&fl!(loader, "row-fill-strategy"), &["fit", "cover", "clamp"], send.clone(), |id, instance, index| {
        UiCommand::SetRotation(id, instance, RotationProperty::FillStrategy(FILL_STRATEGIES[index as usize]))
    });
    populators.toggle(&fill_strategy, |view| {
        view.rotation_config
            .and_then(|config| config.fill_strategy)
            .map(|strategy| FILL_STRATEGIES.iter().position(|entry| *entry == strategy).unwrap_or(0) as u32)
            .unwrap_or(0)
    });
    let natural_child_size = ToggleRow::boolean(&fl!(loader, "row-natural-child-size"), send.clone(), |id, instance, value| {
        UiCommand::SetRotation(id, instance, RotationProperty::NaturalChildSize(value))
    });
    populators.toggle(&natural_child_size, |view| {
        view.rotation_config.and_then(|config| config.natural_child_size).unwrap_or(false) as u32
    });
    let measure_rotated_bounds = ToggleRow::boolean(&fl!(loader, "row-measure-rotated-bounds"), send.clone(), |id, instance, value| {
        UiCommand::SetRotation(id, instance, RotationProperty::MeasureRotatedBounds(value))
    });
    populators.toggle(&measure_rotated_bounds, |view| {
        view.rotation_config.and_then(|config| config.measure_rotated_bounds).unwrap_or(false) as u32
    });
    let gesture_rotation = ToggleRow::boolean(&fl!(loader, "row-gesture-rotation"), send.clone(), |id, instance, value| {
        UiCommand::SetRotation(id, instance, RotationProperty::GestureRotation(value))
    });
    populators.toggle(&gesture_rotation, |view| {
        view.rotation_config.and_then(|config| config.gesture_rotation).unwrap_or(false) as u32
    });
    let animations = ToggleRow::boolean(&fl!(loader, "row-animations"), send.clone(), |id, instance, value| {
        UiCommand::SetRotation(id, instance, RotationProperty::Animations(value))
    });
    populators.toggle(&animations, |view| view.rotation_config.and_then(|config| config.animations).unwrap_or(false) as u32);
    let animation_speed = SliderRow::new(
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
    animation_speed.connect(&updating, send.clone(), |id, instance, value| {
        UiCommand::SetRotation(id, instance, RotationProperty::AnimationSpeedMs(Milliseconds::new(value as u64)))
    });
    populators.slider(&animation_speed, |view| {
        view.rotation_config
            .and_then(|config| config.animation_speed_ms)
            .map(|ms| ms.as_u64() as f64)
            .unwrap_or(0.0)
    });
    let animation_overshoot = SliderRow::new(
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
    animation_overshoot.connect(&updating, send.clone(), |id, instance, value| {
        UiCommand::SetRotation(id, instance, RotationProperty::AnimationOvershoot(Factor::new(value)))
    });
    populators.slider(&animation_overshoot, |view| {
        view.rotation_config
            .and_then(|config| config.animation_overshoot)
            .map(|factor| factor.as_f64())
            .unwrap_or(0.0)
    });
    let animation_zoom = SliderRow::new(
        &fl!(loader, "row-animation-zoom"),
        0.0,
        1.0,
        0.05,
        2,
        &[(0.0, Some("0")), (0.25, None), (0.5, Some("0.5")), (0.75, None), (1.0, Some("1"))],
    );
    animation_zoom.connect(&updating, send.clone(), |id, instance, value| {
        UiCommand::SetRotation(id, instance, RotationProperty::AnimationZoom(ScaleFactor::new(value)))
    });
    populators.slider(&animation_zoom, |view| {
        view.rotation_config
            .and_then(|config| config.animation_zoom)
            .map(|factor| factor.as_f64())
            .unwrap_or(0.0)
    });
    let animation_kind = ToggleRow::group(&fl!(loader, "row-animation-kind"), &["rotation", "rotation-zoom"], send.clone(), |id, instance, index| {
        UiCommand::SetRotation(id, instance, RotationProperty::AnimationKind(ANIMATION_KINDS[index as usize]))
    });
    populators.toggle(&animation_kind, |view| {
        view.rotation_config
            .and_then(|config| config.animation_kind)
            .map(|kind| ANIMATION_KINDS.iter().position(|entry| *entry == kind).unwrap_or(0) as u32)
            .unwrap_or(0)
    });
    let input_region = ToggleRow::boolean(&fl!(loader, "row-input-region"), send.clone(), |id, instance, value| {
        UiCommand::SetRotation(id, instance, RotationProperty::InputRegion(value))
    });
    populators.toggle(&input_region, |view| view.rotation_config.and_then(|config| config.input_region).unwrap_or(false) as u32);
    for row in [
        orientation.upcast_ref::<PreferencesRow>(),
        quarter_turn.upcast_ref(),
        dial.upcast_ref(),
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
        group.add(row);
    }
    for (widget, name) in [
        (orientation.upcast_ref::<PreferencesRow>(), rotation_property::ROTATION.as_str()),
        (quarter_turn.upcast_ref(), rotation_property::ROTATION.as_str()),
        (dial.upcast_ref(), rotation_property::ROTATION.as_str()),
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
        populators.supported(widget, name, ContractReport::Rotation);
    }
    populators.group_visibility(&group, SmearorInterface::Rotation);
    group
}
