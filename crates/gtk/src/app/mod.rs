//! `app` - the main window: an Adwaita shell (`ToolbarView`,
//! `HeaderBar`, `WindowTitle`, `ToastOverlay`) around a `ColumnView`
//! on a `gio::ListStore` of `BoxedAnyObject` rows, the contract
//! `sidebar` panel in a `Revealer`, and the `UiMsg` pump translating
//! runtime messages into widget updates.

mod column;
mod widgets;
mod window;

pub use window::build;
