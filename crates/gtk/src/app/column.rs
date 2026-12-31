//! `ProcessColumn` - one variant per `ColumnView` column bundling
//! fluent key, cell rendering, numeric styling and sort comparator,
//! so `build` iterates `ALL` once instead of repeating the
//! `sortable(text_column(...), compare)` shape per column.

use adw::prelude::*;
use gtk4::ColumnViewColumn;
use gtk4::CustomSorter;
use gtk4::Label;
use gtk4::ListItem;
use gtk4::SignalListItemFactory;
use gtk4::glib::BoxedAnyObject;
use gtk4::glib::ControlFlow;
use smearor_commons_i18n::fl;
use std::cmp::Ordering;
use std::rc::Rc;

use crate::format;
use crate::i18n::language_loader;
use crate::row::ProcessRow;

/// A process-list column - fluent key, cell rendering, numeric
/// styling and sort comparator bundled per variant.
#[derive(Clone, Copy)]
pub(crate) enum ProcessColumn {
    /// `col-id` - the daemon's process id, numeric.
    Id,
    /// `col-pid` - the OS pid, numeric.
    Pid,
    /// `col-label` - the user-facing label.
    Label,
    /// `col-program` - the spawned program.
    Program,
    /// `col-state` - the lifecycle state, tinted by severity.
    State,
    /// `col-uptime` - the age since spawn, numeric.
    Uptime,
    /// `col-restarts` - the restart count, numeric.
    Restarts,
    /// `col-cpu` - CPU utilization in percent of one core, numeric.
    Cpu,
    /// `col-memory` - the resident set size, numeric.
    Memory,
}

impl ProcessColumn {
    /// Every column in display order.
    pub(crate) const ALL: [Self; 9] = [
        Self::Id,
        Self::Pid,
        Self::Label,
        Self::Program,
        Self::State,
        Self::Uptime,
        Self::Restarts,
        Self::Cpu,
        Self::Memory,
    ];

    /// The fluent key of the column's header title.
    fn fl_key(self) -> &'static str {
        match self {
            Self::Id => "col-id",
            Self::Pid => "col-pid",
            Self::Label => "col-label",
            Self::Program => "col-program",
            Self::State => "col-state",
            Self::Uptime => "col-uptime",
            Self::Restarts => "col-restarts",
            Self::Cpu => "col-cpu",
            Self::Memory => "col-memory",
        }
    }

    /// The column's cell text for `row`; `State` renders its wire
    /// name inside the tinted factory instead.
    fn render(self, row: &ProcessRow) -> String {
        match self {
            Self::Id => row.id.to_string(),
            Self::Pid => row.pid.to_string(),
            Self::Label if row.external => format!("{} ({})", row.label, fl!(language_loader(), "label-external")),
            Self::Label => row.label.clone(),
            Self::Program => row.program.clone(),
            Self::State => row.state.clone(),
            Self::Uptime => format::uptime(row.spawned_at),
            Self::Restarts => row.restarts.to_string(),
            Self::Cpu => format::percent(row.cpu_percent),
            Self::Memory => format::bytes(row.pss_bytes),
        }
    }

    /// Whether the cells get the tabular-figures/dimmed treatment.
    fn numeric(self) -> bool {
        matches!(self, Self::Id | Self::Pid | Self::Uptime | Self::Restarts | Self::Cpu | Self::Memory)
    }

    /// The sort comparator - comparing the model fields keeps
    /// numerics sorting numerically (the rendered text would sort
    /// lexicographically).
    fn compare(self, a: &ProcessRow, b: &ProcessRow) -> Ordering {
        match self {
            Self::Id => a.id.cmp(&b.id),
            Self::Pid => a.pid.cmp(&b.pid),
            Self::Label => a.label.cmp(&b.label),
            Self::Program => a.program.cmp(&b.program),
            Self::State => a.state.cmp(&b.state),
            Self::Uptime => a.spawned_at.cmp(&b.spawned_at),
            Self::Restarts => a.restarts.cmp(&b.restarts),
            Self::Cpu => a.cpu_percent.partial_cmp(&b.cpu_percent).unwrap_or(Ordering::Equal),
            Self::Memory => a.pss_bytes.cmp(&b.pss_bytes),
        }
    }

    /// The built `ColumnViewColumn` - `State` uses the tinted
    /// factory, every other column a plain text cell; `sortable`
    /// wraps both.
    pub(crate) fn build(self) -> ColumnViewColumn {
        let loader = language_loader();
        let column = match self {
            Self::State => state_column(&fl!(loader, self.fl_key())),
            _ => text_column(&fl!(loader, self.fl_key()), move |row| self.render(row), self.numeric()),
        };
        sortable(column, move |a, b| self.compare(a, b))
    }
}

/// Gives `column` a model sorter - comparing the `ProcessRow`s inside
/// the store's `BoxedAnyObject`s directly keeps numeric columns
/// sorting numerically (the label's rendered text would sort
/// lexicographically).
fn sortable(column: ColumnViewColumn, compare: impl Fn(&ProcessRow, &ProcessRow) -> Ordering + 'static) -> ColumnViewColumn {
    column.set_sorter(Some(&CustomSorter::new(move |a, b| {
        let left = a.downcast_ref::<BoxedAnyObject>().map(|object| object.borrow::<ProcessRow>());
        let right = b.downcast_ref::<BoxedAnyObject>().map(|object| object.borrow::<ProcessRow>());
        match (left, right) {
            (Some(left), Some(right)) => match compare(&left, &right) {
                Ordering::Less => gtk4::Ordering::Smaller,
                Ordering::Equal => gtk4::Ordering::Equal,
                Ordering::Greater => gtk4::Ordering::Larger,
            },
            _ => gtk4::Ordering::Equal,
        }
    })));
    column
}

/// A text [`ColumnViewColumn`] bound via [`SignalListItemFactory`] to
/// `render(row)` - `numeric` adds the Adwaita tabular-figures class.
fn text_column(title: &str, render: impl Fn(&ProcessRow) -> String + 'static, numeric: bool) -> ColumnViewColumn {
    let render = Rc::new(render);
    let factory = SignalListItemFactory::new();
    factory.connect_setup({
        let render = render.clone();
        move |_, item| {
            if let Some(item) = item.downcast_ref::<ListItem>() {
                let label = Label::new(None);
                label.add_css_class("pm-cell");
                label.set_xalign(0.0);
                if numeric {
                    label.add_css_class("numeric");
                    label.add_css_class("dim-label");
                }
                item.set_child(Some(&label));
                // Boxed rows mutate in place and `items_changed` does
                // not rebind an unchanged `GtkListItem:item`, so
                // volatile cells (uptime, CPU, memory) re-render
                // every frame from the currently bound object.
                let item = item.downgrade();
                let render = render.clone();
                label.add_tick_callback(move |label, _| {
                    let Some(item) = item.upgrade() else { return ControlFlow::Break };
                    let Some(object) = item.item().and_downcast::<BoxedAnyObject>() else {
                        return ControlFlow::Continue;
                    };
                    label.set_text(&render(&object.borrow::<ProcessRow>()));
                    ControlFlow::Continue
                });
            }
        }
    });
    factory.connect_bind(move |_, item| {
        let Some(item) = item.downcast_ref::<ListItem>() else { return };
        let Some(object) = item.item().and_downcast::<BoxedAnyObject>() else { return };
        let row = object.borrow::<ProcessRow>();
        if let Some(label) = item.child().and_downcast::<Label>() {
            label.set_text(&render(&row));
        }
    });
    ColumnViewColumn::builder().title(title).factory(&factory).expand(true).build()
}

/// The state column renders the wire name tinted by lifecycle
/// severity (Adwaita accent classes).
fn state_column(title: &str) -> ColumnViewColumn {
    let factory = SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        if let Some(item) = item.downcast_ref::<ListItem>() {
            let label = Label::new(None);
            label.add_css_class("pm-cell");
            item.set_child(Some(&label));
        }
    });
    factory.connect_bind(|_, item| {
        let Some(item) = item.downcast_ref::<ListItem>() else { return };
        let Some(object) = item.item().and_downcast::<BoxedAnyObject>() else { return };
        let row = object.borrow::<ProcessRow>();
        let Some(label) = item.child().and_downcast::<Label>() else { return };
        for class in ["success", "warning", "error", "accent", "dim-label"] {
            label.remove_css_class(class);
        }
        label.add_css_class(match row.state.as_str() {
            "RUNNING" => "success",
            "STARTING" | "RESTARTING" | "WAITING" | "STOPPING" => "warning",
            "CRASHED" | "KILLED" => "error",
            _ => "dim-label",
        });
        label.set_text(&row.state);
    });
    ColumnViewColumn::builder().title(title).factory(&factory).expand(true).build()
}
