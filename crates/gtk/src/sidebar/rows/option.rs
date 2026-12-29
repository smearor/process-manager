//! `ToggleOption` - one option of a [`ToggleRow`], either plain
//! text, a themed icon or a drawn easing-curve glyph.

use adw::prelude::*;
use gtk4::DrawingArea;
use gtk4::Image;
use gtk4::Widget;

/// One `ToggleRow` option - `child` (icon or drawn glyph) replaces
/// the plain label rendering, with `label` staying as the tooltip.
pub(crate) struct ToggleOption<'a> {
    /// The option name - button text or the child's tooltip.
    pub label: &'a str,
    /// Optional custom content instead of the label.
    pub child: Option<Widget>,
}

impl<'a> ToggleOption<'a> {
    /// A plain text option.
    pub(crate) fn text(label: &'a str) -> Self {
        Self { label, child: None }
    }

    /// An option rendered as a themed icon.
    pub(crate) fn icon(label: &'a str, icon_name: &'a str) -> Self {
        Self {
            label,
            child: Some(Image::from_icon_name(icon_name).upcast()),
        }
    }

    /// An option rendered as a small plot of the easing curve - the
    /// `AnimationEasing` glyphs have no icons in the theme.
    pub(crate) fn curve(label: &'a str, easing: impl Fn(f64) -> f64 + 'static) -> Self {
        Self {
            label,
            child: Some(curve_icon(easing).upcast()),
        }
    }
}

/// A 20px plot of an easing curve `x -> eased y`, stroked in the
/// widget's foreground color.
fn curve_icon(easing: impl Fn(f64) -> f64 + 'static) -> DrawingArea {
    const PAD: f64 = 2.0;
    let area = DrawingArea::builder().content_width(20).content_height(20).build();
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
