//! `ColorRow` - a contract row rendered as a
//! `SmearorColorDialogButton` inside an `ActionRow`, plus the
//! color+opacity pair wiring the `Set*Background` commands use.

use crate::command::UiCommand;
use crate::i18n::language_loader;
use crate::sidebar::context::Send;
use crate::sidebar::rows::slider::SliderRow;
use crate::sidebar::rows::slider::debounce;
use adw::ActionRow;
use adw::prelude::*;
use gtk4::Button;
use gtk4::gdk::RGBA;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_i18n::fl;
use smearor_dialog::SmearorColorDialogButton;
use std::cell::Cell;
use std::rc::Rc;

/// A contract row rendered as a `SmearorColorDialogButton` inside an
/// `ActionRow` - the same in-window color picker technique
/// `smearor-news-flash-gtk` uses (`SmearorDialog` on the nearest
/// `SmearorOverlay`, falling back to the native `GtkColorDialog`).
#[derive(Clone)]
pub(crate) struct ColorRow {
    /// The `ActionRow` added to its `PreferencesGroup`.
    pub widget: ActionRow,
    /// The swatch button opening the picker.
    pub button: SmearorColorDialogButton,
    /// The button clearing the color back to the contract's unset
    /// state (`""` on the wire).
    pub clear: Button,
    /// Whether a color is currently set - `false` renders as a
    /// transparent swatch and serializes to `""`.
    pub has_color: Rc<Cell<bool>>,
}

impl ColorRow {
    /// The widget to add to a `PreferencesGroup`.
    pub(crate) fn row(&self) -> &ActionRow {
        &self.widget
    }

    /// `ActionRow` + `SmearorColorDialogButton` + clear button - opens the
    /// in-window color picker hosted by the `SmearorOverlay` in `app.rs`;
    /// the clear button drops the color back to the contract's unset `""`.
    pub(crate) fn new(title: &str) -> Self {
        let loader = language_loader();
        let button = SmearorColorDialogButton::new();
        button.set_valign(gtk4::Align::Center);
        let clear = Button::builder()
            .icon_name("edit-clear-symbolic")
            .valign(gtk4::Align::Center)
            .tooltip_text(fl!(loader, "color-clear"))
            .sensitive(false)
            .build();
        clear.add_css_class("flat");
        let widget = ActionRow::builder().title(title).build();
        widget.add_suffix(&clear);
        widget.add_suffix(&button);
        Self {
            widget,
            button,
            clear,
            has_color: Rc::new(Cell::new(false)),
        }
    }

    /// Shows a contract `Color`; `None` or a fully transparent one
    /// counts as unset.
    pub(crate) fn set_color(&self, color: Option<Color<f64>>) {
        let color = color.unwrap_or_else(|| Color::<f64>::BLACK.transparent());
        self.has_color.set(color.a > 0.0);
        self.clear.set_sensitive(color.a > 0.0);
        self.button.set_rgba(RGBA::from(color));
    }

    /// The current color as `#rrggbb`, or `""` when unset - the
    /// contract's "no color" wire value. The alpha lives in the
    /// separate opacity property of `Set*Background`.
    pub(crate) fn hex(&self) -> String {
        if !self.has_color.get() {
            return String::new();
        }
        rgba_hex(&self.button.rgba())
    }

    /// The `SetBackground`/`SetChildBackground` pairs: either member's
    /// change ships both current widget values (the contract sets them
    /// together); `child` picks the command variant. The picker emits one
    /// `rgba` change per Select-click; the `opacity` slider is debounced.
    /// The clear button resets the swatch to transparent, which the
    /// `rgba` notify turns into the unset `""` wire value.
    pub(crate) fn connect_background(&self, opacity: &SliderRow, updating: &Rc<Cell<bool>>, send: Send, child: bool) {
        let color = self.clone();
        let scale = opacity.scale.clone();
        let fire: Rc<dyn Fn()> = {
            let color = color.clone();
            let scale = scale.clone();
            Rc::new(move || {
                let color = color.hex();
                let opacity = Alpha::new(scale.value());
                send(&|id, instance| {
                    if child {
                        UiCommand::SetSurfaceChildBackground {
                            id,
                            instance,
                            color: color.clone(),
                            opacity,
                        }
                    } else {
                        UiCommand::SetSurfaceBackground {
                            id,
                            instance,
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
            move |_| button.set_rgba(RGBA::new(0.0, 0.0, 0.0, 0.0))
        });
        let fire_debounced = debounce(400, move || fire());
        let updating = updating.clone();
        scale.connect_value_changed(move |_| {
            if !updating.get() {
                fire_debounced();
            }
        });
    }
}

/// `#rrggbb` serialization shared by the color rows and the named
/// colors editor - alpha lives in the separate opacity property, so
/// the wire form is always the opaque `#rrggbb`.
pub(crate) fn rgba_hex(rgba: &RGBA) -> String {
    Color::<f64>::from(*rgba).opaque().to_string()
}
