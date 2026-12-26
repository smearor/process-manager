//! Smearor contract hosting for the application's own window - the
//! same technique `smearor-news-flash-gtk` uses, so the manager app
//! itself answers `io.smearor.Rotation1`, `io.smearor.Surface1` and
//! `io.smearor.Style1` on its `GtkApplication` bus connection and can
//! be rotated, surfaced and themed like any managed child.
//!
//! Widget stack (outermost first): `RotationWidget` turns the whole
//! UI, `SmearorTranslucency` underlays a background tint and drives
//! opacity, `SmearorPopoverLayer` paints popovers inside the rotated
//! tree, `SmearorOverlay` hosts in-window dialogs (the color picker).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use gtk4::{glib, Widget};
use gtk4::glib::ControlFlow;
use smearor_dialog::SmearorOverlay;
use smearor_rotation_dbus::EnvironmentOverrides;
use smearor_rotation_dbus::RotationService as DbusRotationService;
use smearor_rotation_popover::SmearorPopoverLayer;
use smearor_theme::ThemeControl;
use smearor_theme_dbus::EnvironmentOverrides as ThemeEnvironmentOverrides;
use smearor_theme_dbus::StyleService;
use smearor_translucency::SmearorTranslucency;
use smearor_translucency_dbus::EnvironmentOverrides as SurfaceEnvironmentOverrides;
use smearor_translucency_dbus::SurfaceService;
use smearor_wrot_rotation::RotationControlHandler;
use smearor_wrot_rotation::RotationWidget;
use smearor_wrot_rotation::SmearorRotation;

/// Owns the [`RotationWidget`] wrapping the window content and the
/// keep-alive guards of the three `io.smearor.*1` D-Bus
/// registrations. Dropping unregisters all objects.
#[derive(Debug)]
pub struct ContractService {
    /// The rotation widget wrapping the window content.
    widget: RotationWidget,
    /// Keep-alive guard for the `io.smearor.Rotation1` registration.
    _rotation: Option<DbusRotationService>,
    /// Keep-alive guard for the `io.smearor.Surface1` registration.
    _surface: Option<SurfaceService>,
    /// Keep-alive guard for the `io.smearor.Style1` registration.
    _style: Option<StyleService>,
}

impl ContractService {
    /// Replaces the window's content with the contract widget stack
    /// and registers the smearor D-Bus interfaces on the
    /// application's bus connection. Spawn-time configuration may
    /// arrive through `IO_SMEAROR_*` variables (when this app itself
    /// runs under the process manager); applied after the widget
    /// defaults so injected values win. `None` when the window has no
    /// content to wrap.
    pub fn install(window: &adw::ApplicationWindow) -> Option<Self> {
        let content = window.content()?;
        window.set_content(None::<&gtk4::Widget>);

        let widget = RotationWidget::new(SmearorRotation::default())
            .with_measure_rotated_bounds_enabled(false)
            .with_fill_enabled(true);
        EnvironmentOverrides::from_env().apply(&widget);
        let dialog_overlay = smearor_dialog::SmearorOverlay::new();
        dialog_overlay.set_child(Some(&content));
        let popover_layer = SmearorPopoverLayer::new();
        popover_layer.set_content(Some(dialog_overlay.upcast_ref::<gtk4::Widget>()));
        let translucency = SmearorTranslucency::new();
        SurfaceEnvironmentOverrides::from_env().apply(&translucency);
        translucency.set_child(Some(popover_layer.upcast_ref::<gtk4::Widget>()));
        widget.set_child(Some(&translucency));
        window.set_content(Some(&widget));

        let connection = window.application().and_then(|application| application.dbus_connection());
        let rotation_service = connection.as_ref().and_then(|connection| DbusRotationService::register(connection, &widget));
        let surface_service = connection.as_ref().and_then(|connection| SurfaceService::register(connection, &translucency));
        let theme = ThemeControl::new();
        theme.install(&WidgetExt::display(window));
        ThemeEnvironmentOverrides::from_env().apply(&theme);
        let style_service = connection.as_ref().and_then(|connection| StyleService::register(connection, &theme));
        Self::watch_toplevels(&widget);
        Some(Self {
            widget,
            _rotation: rotation_service,
            _surface: surface_service,
            _style: style_service,
        })
    }

    /// Wraps a dialog's content in a [`RotationWidget`] mirroring the
    /// window's rotation - every `notify::rotation` (gestures,
    /// animations, D-Bus calls) is pushed to the dialog so both turn
    /// in sync; the dialog's own gestures stay disabled. `None` when
    /// the dialog has no content to wrap.
    pub fn wrap_dialog(&self, dialog: &adw::Dialog) -> Option<RotationWidget> {
        let child = dialog.child()?;
        dialog.set_child(None::<&Widget>);

        let widget = RotationWidget::new(SmearorRotation::free(self.widget.rotation().to_degrees()))
            .with_measure_rotated_bounds_enabled(false)
            .with_fill_enabled(true)
            .with_gesture_rotation_enabled(false);
        let overlay = SmearorOverlay::new();
        overlay.set_child(Some(&child));
        widget.set_child(Some(overlay.upcast_ref::<Widget>()));
        dialog.set_child(Some(&widget));

        if let Some(layout) = self.widget.layout_manager() {
            let main_widget = self.widget.clone();
            let dialog_widget = widget.downgrade();
            let handler_id = layout.connect_notify_local(Some("rotation"), move |_, _| {
                if let Some(dialog_widget) = dialog_widget.upgrade() {
                    dialog_widget.set_rotation(SmearorRotation::free(main_widget.rotation().to_degrees()));
                }
            });
            let handler_id = RefCell::new(Some(handler_id));
            dialog.connect_closed(move |_| {
                if let Some(handler_id) = handler_id.borrow_mut().take() {
                    layout.disconnect(handler_id);
                }
            });
        }
        Some(widget)
    }

    /// Polls `GtkWindow::list_toplevels()` so windows the app cannot
    /// reach statically - GTK-internal dialogs like `GtkColorDialog`'s
    /// fallback toplevel - still get a coupled [`RotationWidget`].
    /// Windows already listed at install time (the main window) are
    /// skipped.
    fn watch_toplevels(widget: &RotationWidget) {
        let main_widget = widget.clone();
        let seen: Rc<RefCell<Vec<glib::WeakRef<gtk4::Window>>>> = Rc::new(RefCell::new(
            gtk4::Window::list_toplevels()
                .into_iter()
                .filter_map(|toplevel| toplevel.downcast::<gtk4::Window>().ok())
                .map(|window| window.downgrade())
                .collect(),
        ));
        gtk4::glib::timeout_add_local(Duration::from_millis(250), move || {
            if main_widget.parent().is_none() {
                return ControlFlow::Break;
            }
            let mut seen = seen.borrow_mut();
            for toplevel in gtk4::Window::list_toplevels() {
                let Ok(window) = toplevel.downcast::<gtk4::Window>() else {
                    continue;
                };
                if seen.iter().any(|weak| weak.upgrade().as_ref() == Some(&window)) {
                    continue;
                }
                seen.push(window.downgrade());
                Self::wrap_window_once_ready(&main_widget, &window);
            }
            seen.retain(|weak| weak.upgrade().is_some());
            ControlFlow::Continue
        });
    }

    /// Wraps `window` immediately when it already has a child,
    /// otherwise once `notify::child` reports one - some windows get
    /// listed before their content is built.
    fn wrap_window_once_ready(main_widget: &RotationWidget, window: &gtk4::Window) {
        if Self::wrap_window_child(main_widget, window).is_some() {
            return;
        }
        let main_widget = main_widget.clone();
        let handler_id = Rc::new(RefCell::new(None));
        let disconnect_id = handler_id.clone();
        let id = window.connect_child_notify(move |window| {
            if Self::wrap_window_child(&main_widget, window).is_some()
                && let Some(id) = disconnect_id.borrow_mut().take()
            {
                window.disconnect(id);
            }
        });
        *handler_id.borrow_mut() = Some(id);
    }

    /// Wraps a plain `GtkWindow`'s child in a [`RotationWidget`]
    /// mirroring the window's rotation; the titlebar is folded into
    /// the wrapped content so the whole dialog turns as one.
    fn wrap_window_child(main_widget: &RotationWidget, window: &gtk4::Window) -> Option<RotationWidget> {
        let child = window.child()?;
        if child.is::<RotationWidget>() {
            return child.downcast().ok();
        }
        window.set_child(None::<&gtk4::Widget>);
        let titlebar = window.titlebar();
        window.set_titlebar(None::<&gtk4::Widget>);

        let widget = RotationWidget::new(SmearorRotation::free(main_widget.rotation().to_degrees()))
            .with_measure_rotated_bounds_enabled(false)
            .with_fill_enabled(true)
            .with_gesture_rotation_enabled(false);
        let container = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        if let Some(titlebar) = titlebar {
            container.append(&titlebar);
        }
        container.append(&child);
        let overlay = smearor_dialog::SmearorOverlay::new();
        overlay.set_child(Some(container.upcast_ref::<gtk4::Widget>()));
        widget.set_child(Some(overlay.upcast_ref::<gtk4::Widget>()));
        window.set_child(Some(&widget));

        if let Some(layout) = main_widget.layout_manager() {
            let main_widget = main_widget.clone();
            let window_widget = widget.downgrade();
            let handler_id = layout.connect_notify_local(Some("rotation"), move |_, _| {
                if let Some(window_widget) = window_widget.upgrade() {
                    window_widget.set_rotation(SmearorRotation::free(main_widget.rotation().to_degrees()));
                }
            });
            let handler_id = RefCell::new(Some(handler_id));
            window.connect_destroy(move |_| {
                if let Some(handler_id) = handler_id.borrow_mut().take() {
                    layout.disconnect(handler_id);
                }
            });
        }
        Some(widget)
    }
}
