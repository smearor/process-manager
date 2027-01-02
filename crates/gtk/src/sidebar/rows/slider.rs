//! `SliderRow` - a contract row rendered as a `gtk4::Scale` inside
//! an `ActionRow`, replacing the number spinners. Values snap to
//! `step` when they are sent and changes are debounced so a drag
//! emits one setter command.

use adw::ActionRow;
use adw::prelude::*;
use gtk4::Adjustment;
use gtk4::Align;
use gtk4::PositionType;
use gtk4::Scale;
use gtk4::glib::Propagation;
use process_manager_model::InstanceId;
use process_manager_model::ProcessId;
use std::cell::Cell;
use std::cmp::Ordering;
use std::rc::Rc;

use crate::command::UiCommand;
use crate::sidebar::context::Send;

/// A contract row rendered as a `gtk4::Scale` inside an `ActionRow` -
/// replaces the number spinners. Values snap to `step` when they are
/// sent and changes are debounced so a drag emits one setter command.
#[derive(Clone)]
pub(crate) struct SliderRow {
    /// The `ActionRow` added to its `PreferencesGroup`.
    pub widget: ActionRow,
    /// The scale widget showing and editing the value.
    pub scale: Scale,
    /// Range lower bound, used to snap outgoing values to `step`.
    pub min: f64,
    /// The contract step outgoing values are rounded to.
    pub step: f64,
}

impl SliderRow {
    /// `gtk4::Scale` row - range + step + labeled marks; `digits` rounds
    /// the shown value. Drags snap to the `step` grid, and within
    /// `step*1.5` of a mark the mark wins - e.g. the rotation slider's
    /// quarter turns at 0/90/180/270.
    pub(crate) fn new(title: &str, min: f64, max: f64, step: f64, digits: i32, marks: &[(f64, Option<&str>)]) -> Self {
        let adjustment = Adjustment::new(0.0, min, max, step, step * 10.0, 0.0);
        let scale = Scale::builder()
            .adjustment(&adjustment)
            .draw_value(true)
            .digits(digits)
            .value_pos(PositionType::Right)
            .width_request(170)
            .valign(Align::Center)
            .build();
        for (value, label) in marks {
            scale.add_mark(*value, PositionType::Bottom, *label);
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
                    .min_by(|a, b| (value - a).abs().partial_cmp(&(value - b).abs()).unwrap_or(Ordering::Equal))
                    .unwrap_or(stepped);
                if (target - value).abs() > 1e-9 {
                    scale.set_value(target);
                    Propagation::Stop
                } else {
                    Propagation::Proceed
                }
            });
        }
        let widget = ActionRow::builder().title(title).build();
        widget.add_suffix(&scale);
        Self { widget, scale, min, step }
    }

    /// The widget to add to a `PreferencesGroup`.
    pub(crate) fn row(&self) -> &ActionRow {
        &self.widget
    }

    /// Wires the row to `send(|id, instance| command(id, instance, snapped))`; the
    /// `updating` check happens at signal time so a populate pass never
    /// schedules a send-back.
    pub(crate) fn connect(&self, updating: &Rc<Cell<bool>>, send: Send, command: impl Fn(ProcessId, Option<InstanceId>, f64) -> UiCommand + 'static) {
        let scale = self.scale.clone();
        let min = self.min;
        let step = self.step;
        let fire = debounce(400, move || {
            let value = snap(scale.value(), min, step);
            send(&|id, instance| command(id, instance, value));
        });
        let updating = updating.clone();
        self.scale.connect_value_changed(move |_| {
            if !updating.get() {
                fire();
            }
        });
    }
}

/// Rounds `value` to the nearest `step` above `min` - the contract
/// granularity a drag should emit.
fn snap(value: f64, min: f64, step: f64) -> f64 {
    let snapped = ((value - min) / step).round() * step + min;
    if step < 1.0 { (snapped * 100.0).round() / 100.0 } else { snapped }
}

/// Runs `fire` at most once per `milliseconds` window - slider drags
/// emit the final snapped value, not a mutation per pixel.
pub(crate) fn debounce(milliseconds: u32, fire: impl Fn() + 'static) -> Rc<dyn Fn()> {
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
