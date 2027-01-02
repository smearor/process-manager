//! `group-surface` - the `io.smearor.Surface1` contract rows:
//! background color/opacity pairs, click-through and the animation
//! easing, gated on the child serving the interface. The read-only
//! `ClickThroughRegion` shows as the group's subtitle.

use adw::PreferencesGroup;
use adw::PreferencesRow;
use adw::prelude::*;
use process_manager_client::translucency_model::AnimationEasing;
use process_manager_client::translucency_model::SurfaceProperty;
use process_manager_client::translucency_model::property as surface_property;
use process_manager_model::SmearorInterface;
use smearor_commons_i18n::fl;
use smearor_commons_timing::Milliseconds;

use crate::command::UiCommand;
use crate::i18n::language_loader;
use crate::sidebar::context::BuildContext;
use crate::sidebar::contract_report::ContractReport;
use crate::sidebar::rows::color::ColorRow;
use crate::sidebar::rows::option::ToggleOption;
use crate::sidebar::rows::slider::SliderRow;
use crate::sidebar::rows::toggle::ToggleRow;

/// `AnimationEasing` combo order.
const ANIMATION_EASINGS: &[AnimationEasing] = &[
    AnimationEasing::Linear,
    AnimationEasing::EaseIn,
    AnimationEasing::EaseOut,
    AnimationEasing::EaseInOut,
    AnimationEasing::EaseOutCubic,
    AnimationEasing::EaseOutSine,
];

/// Builds the `io.smearor.Surface1` contract group.
pub(crate) fn build(context: &BuildContext) -> PreferencesGroup {
    let loader = language_loader();
    let send = context.send.clone();
    let updating = context.updating.clone();
    let populators = &context.populators;
    let group = PreferencesGroup::builder().title(fl!(loader, "group-surface")).build();
    let background_color = ColorRow::new(&fl!(loader, "row-background-color"));
    let background_opacity = SliderRow::new(
        &fl!(loader, "row-background-opacity"),
        0.0,
        1.0,
        0.05,
        2,
        &[(0.0, Some("0%")), (0.25, None), (0.5, Some("50%")), (0.75, None), (1.0, Some("100%"))],
    );
    background_color.connect_background(&background_opacity, &updating, send.clone(), false);
    let child_background_color = ColorRow::new(&fl!(loader, "row-child-background-color"));
    let child_background_opacity = SliderRow::new(
        &fl!(loader, "row-child-background-opacity"),
        0.0,
        1.0,
        0.05,
        2,
        &[(0.0, Some("0%")), (0.25, None), (0.5, Some("50%")), (0.75, None), (1.0, Some("100%"))],
    );
    child_background_color.connect_background(&child_background_opacity, &updating, send.clone(), true);
    populators.push({
        let color = background_color.clone();
        let scale = background_opacity.scale.clone();
        move |view| {
            color.set_color(view.surface_config.and_then(|config| config.background_color));
            scale.set_value(
                view.surface_config
                    .and_then(|config| config.background_opacity)
                    .map(|alpha| alpha.as_f64())
                    .unwrap_or(0.0),
            );
        }
    });
    populators.push({
        let color = child_background_color.clone();
        let scale = child_background_opacity.scale.clone();
        move |view| {
            color.set_color(view.surface_config.and_then(|config| config.child_background_color));
            scale.set_value(
                view.surface_config
                    .and_then(|config| config.child_background_opacity)
                    .map(|alpha| alpha.as_f64())
                    .unwrap_or(0.0),
            );
        }
    });
    let click_through = ToggleRow::boolean(&fl!(loader, "row-click-through"), send.clone(), |id, instance, value| {
        UiCommand::SetSurface(id, instance, SurfaceProperty::ClickThrough(value))
    });
    populators.toggle(&click_through, |view| view.surface_config.and_then(|config| config.click_through).unwrap_or(false) as u32);
    let hidden = ToggleRow::boolean(&fl!(loader, "row-hidden"), send.clone(), |id, instance, value| {
        UiCommand::SetSurface(id, instance, SurfaceProperty::Hidden(value))
    });
    populators.toggle(&hidden, |view| view.surface_config.and_then(|config| config.hidden).unwrap_or(false) as u32);
    let surface_animations = ToggleRow::boolean(&fl!(loader, "row-surface-animations"), send.clone(), |id, instance, value| {
        UiCommand::SetSurface(id, instance, SurfaceProperty::Animations(value))
    });
    populators.toggle(&surface_animations, |view| view.surface_config.and_then(|config| config.animations).unwrap_or(false) as u32);
    let surface_speed = SliderRow::new(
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
    surface_speed.connect(&updating, send.clone(), |id, instance, value| {
        UiCommand::SetSurface(id, instance, SurfaceProperty::AnimationSpeedMs(Milliseconds::new(value as u64)))
    });
    populators.slider(&surface_speed, |view| {
        view.surface_config
            .and_then(|config| config.animation_speed_ms)
            .map(|ms| ms.as_u64() as f64)
            .unwrap_or(0.0)
    });
    let surface_easing = ToggleRow::group_visual(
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
        |id, instance, index| UiCommand::SetSurface(id, instance, SurfaceProperty::AnimationEasing(ANIMATION_EASINGS[index as usize])),
    );
    populators.toggle(&surface_easing, |view| {
        view.surface_config
            .and_then(|config| config.animation_easing)
            .map(|easing| ANIMATION_EASINGS.iter().position(|entry| *entry == easing).unwrap_or(0) as u32)
            .unwrap_or(0)
    });
    for row in [
        background_color.row().upcast_ref::<PreferencesRow>(),
        background_opacity.row().upcast_ref(),
        child_background_color.row().upcast_ref(),
        child_background_opacity.row().upcast_ref(),
        click_through.row().upcast_ref(),
        hidden.row().upcast_ref(),
        surface_animations.row().upcast_ref(),
        surface_speed.row().upcast_ref(),
        surface_easing.row().upcast_ref(),
    ] {
        group.add(row);
    }
    for (widget, name) in [
        (background_color.row().upcast_ref::<PreferencesRow>(), surface_property::BACKGROUND_COLOR.as_str()),
        (background_opacity.row().upcast_ref(), surface_property::BACKGROUND_OPACITY.as_str()),
        (child_background_color.row().upcast_ref(), surface_property::CHILD_BACKGROUND_COLOR.as_str()),
        (child_background_opacity.row().upcast_ref(), surface_property::CHILD_BACKGROUND_OPACITY.as_str()),
        (click_through.row().upcast_ref(), surface_property::CLICK_THROUGH.as_str()),
        (hidden.row().upcast_ref(), surface_property::HIDDEN.as_str()),
        (surface_animations.row().upcast_ref(), surface_property::ANIMATIONS.as_str()),
        (surface_speed.row().upcast_ref(), surface_property::ANIMATION_SPEED_MS.as_str()),
        (surface_easing.row().upcast_ref(), surface_property::ANIMATION_EASING.as_str()),
    ] {
        populators.supported(widget, name, ContractReport::Surface);
    }
    populators.group_visibility(&group, SmearorInterface::Surface);
    // The read-only `ClickThroughRegion` shows as the group's
    // subtitle - the same live-state spot `presentation-live-*`
    // uses on the Presentation group. Cairo decomposes a shaped
    // region into hundreds of scanline slices, so the subtitle only
    // carries the rect count plus the bounding box; the raw list
    // sits on the tooltip.
    populators.push({
        let group = group.clone();
        move |view| {
            let region = view.surface_report.click_through_region.as_ref().filter(|region| !region.is_empty());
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
    });
    group
}
