# Zest editor components, data grids and docking

[Zest](../README.md) · [Documentation](index.md) · **English** · [Русский](ru/extras.md) · [简体中文](zh-CN/extras.md) · [Español](es/extras.md) · [日本語](ja/extras.md) · [Português (Brasil)](pt-BR/extras.md)

**On this page** · [Share an action between buttons, shortcuts and search](#share-an-action-between-buttons-shortcuts-and-search) · [Undo and redo](#undo-and-redo) · [Virtual tables and trees](#virtual-tables-and-trees) · [Split panes and docking](#split-panes-and-docking) · [Editable grids and dates](#editable-grids-and-dates) · [Inspecting data and editing code](#inspecting-data-and-editing-code) · [Rich text, notifications and drag and drop](#rich-text-notifications-and-drag-and-drop)

Enable `extras` on the `zest` facade. It includes `widgets` and works in
headless tests. Enable `desktop` as well for native windows. Keep each
controller in the same application struct that owns the data it presents.

## Share an action between buttons, shortcuts and search

A command stores a typed action, label, optional shortcut, keywords and focus
role. The registry rejects duplicate actions and shortcuts with overlapping
scopes. `set_enabled` affects the shortcut, button, menus and palette together.

> **Copying Rust examples.** Lines starting with `# ` (a hash and a space) support rustdoc tests. For use in an existing function, copy the visible logic and keep your own error handling. Leave Rust attributes such as `#[derive(...)]` intact.

```rust
use zest::{extras::{Command, CommandPalette, CommandRegistry}, prelude::*};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action { ToggleGrid, Reset }
let mut registry = CommandRegistry::new([
    Command::new(Action::ToggleGrid, "Toggle grid")
        .keywords("guides сетка").shortcut(Shortcut::command('G')),
    Command::new(Action::Reset, "Reset view")
        .shortcut(Shortcut::function(4))
        .when_focused(SemanticRole::InteractiveCanvas),
])?;
registry.set_enabled(&Action::Reset, false);
let mut palette = CommandPalette::default();
let mut grid = false;
let mut ctx = Context::new();
let mut show = |ui: &mut Ui<'_>| {
    if ui.take_shortcut(Shortcut::command('K')) {
        palette.open(ui);
    }
    let button = registry.button(ui, &Action::ToggleGrid).unwrap();
    let menu = ui.context_menu(&button, registry.commands().iter()
        .map(|command| command.menu_item(Some(&button.id)))).copied();
    let shortcut = registry.take_shortcut(ui).copied();
    let chosen = palette.show(ui, &registry).copied();
    for action in [button.clicked().then_some(Action::ToggleGrid), menu, shortcut, chosen]
        .into_iter().flatten()
    {
        match action {
            Action::ToggleGrid => grid = !grid,
            Action::Reset => {}
        }
    }
};
let viewport = Size::new(680.0, 520.0);
ctx.frame(viewport, &mut show)?;
ctx.handle_event(Event::Shortcut(Shortcut::command('G')));
ctx.frame(viewport, show)?;
assert!(grid);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Pass the original owner's ID to `Command::menu_item` so that a focus-scoped
command stays available while focus is inside the menu. See the
[viewport menu in Material Lab](../demos/workbench/src/app.rs).

The palette remembers focus from before the search field took it. Disabled or
removed targets lose their scoped commands. Use Up/Down or Page Up/Page Down
to select, Enter to run and Escape to close. A click outside also dismisses
the palette. Keep `show` in the view each frame.

## Undo and redo

Use `History::execute` for a prepared edit. An interactive drag can publish
updates immediately and call `record` once on release. Both transaction
methods must preserve their inputs on error. A failed step stays available
on its original stack. Recording an edit discards the previous redo branch.

```rust
use zest::extras::{History, Transaction};

struct SetZoom { from: u8, to: u8 }
impl Transaction<u8> for SetZoom {
    type Error = &'static str;
    fn apply(&mut self, zoom: &mut u8) -> Result<(), Self::Error> {
        if *zoom != self.from { return Err("zoom changed"); }
        *zoom = self.to;
        Ok(())
    }
    fn revert(&mut self, zoom: &mut u8) -> Result<(), Self::Error> {
        if *zoom != self.to { return Err("zoom changed"); }
        *zoom = self.from;
        Ok(())
    }
}

let mut zoom = 100;
let mut history = History::new(64);
history.execute(&mut zoom, SetZoom { from: 100, to: 125 }).unwrap();
assert!(history.undo(&mut zoom).unwrap());
assert_eq!(zoom, 100);
assert!(history.redo(&mut zoom).unwrap());
assert_eq!(zoom, 125);
```

## Virtual tables and trees

A table receives an index-to-key function and builds cells only for the
mounted rows. Supply keys whose string forms remain unique after sorting.
The header is fixed. A sort request names a column and direction so the
application can reorder its index or fetch a new page. Selection stays
attached to the key. Child controls inside a cell can handle their own input.
The [dashboard](../examples/dashboard.rs) switches between a plot and a
table of up to 108,000 readings. Select a point, open **Samples** and use
End to jump to the final reading. **Chart** highlights the same source row.
The table looks up a key once per mounted row when rendering. Keyboard
navigation and focus restoration can also query the destination key.

```rust
use zest::{extras::{Column, SortDirection, Table}, prelude::*};

let mut ctx = Context::new();
let mut ids = vec![23, 8, 17];
let mut rows = ListLayout::fixed(ids.len(), 42.0).unwrap();
let mut table = Table::new("Materials", [
    Column::new("Number").width(100.0).sortable(),
    Column::new("Name").weight(2.0),
]);
table.select(Some(8));
ctx.frame(Size::new(440.0, 280.0), |ui| {
    let result = table.show(ui, "materials", 220.0, &mut rows, |i| ids[i],
        |ui, id, column| {
            ui.label(if column == 0 { id.to_string() } else { format!("Sample {id}") });
        });
    if let Some(sort) = result.sort_changed {
        ids.sort_unstable();
        if sort.direction == SortDirection::Descending { ids.reverse(); }
        ui.request_repaint();
    }
})?;
assert_eq!(table.selected(), Some(&8));
# Ok::<(), UiError>(())
```

Trees use preorder, with roots at depth zero. A missing parent or a duplicate
key fails validation. `replace` checks the new structure before publishing it.
`reveal` expands ancestors, selects the requested key and scrolls to it. Its
second argument controls whether to move keyboard focus.

```rust
use zest::{extras::{Tree, TreeItem}, prelude::*};

let mut files = Tree::new("Files", [
    TreeItem::new(10, 0, "Shaders"),
    TreeItem::new(11, 1, "preview.wesl"),
    TreeItem::new(12, 1, "surface.wesl"),
])?;
assert_eq!(files.visible_count(), 1);
assert!(files.reveal(&12, true));
let mut ctx = Context::new();
ctx.frame(Size::new(350.0, 280.0), |ui| {
    files.show(ui, "files", 220.0);
})?;
assert_eq!(files.selected(), Some(&12));
assert_eq!(files.visible_count(), 3);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Split panes and docking

`SplitPane::new(Axis::Row, 0.3)` makes a left/right divider with 30% for the
first side. `Axis::Column` makes a top/bottom divider. The callback to `show`
receives `Side` and the actual logical size. Set `min_lengths` to protect the
content. The divider takes up to eight logical pixels. If the remaining
space cannot fit both minima, the sides share it in proportion to their
minima. Shrinking the window to zero and expanding it again preserves
the preferred fraction. Drag or use the arrow keys to resize. Home and
End move to the limits and a double-click resets the fraction.

A `Dock` manages these splits and tab groups inside a window. Use one unique,
stable ID per tab. Its string form is also its label. The callback runs only
for the active tab of each pane, so store persistent editor data outside it.

```rust
use zest::{extras::{Dock, Edge}, prelude::*};

let mut dock = Dock::new(["Preview", "Source"])?;
let main = dock.first_pane();
let inspector = dock.split(main, Edge::Right, 0.32, ["Inspector"])?;
let mut ctx = Context::new();
ctx.root = Panel::column().fill();
ctx.frame(Size::new(860.0, 520.0), |ui| {
    dock.show(ui, "workspace", ui.viewport(), |ui, tab, size| {
        ui.heading(*tab);
        ui.caption(format!("{:.0} × {:.0}", size.width, size.height));
    });
})?;
assert_eq!(dock.active(inspector), Some(&"Inspector"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Drag to the tab strip to insert, to the center to join, or to an edge to
split a pane. Escape cancels. Use `select`, `move_tab`, `split_tab` or `close`
for programmatic changes. Removing the last tab of a pane collapses its empty
branch. One tab must remain in the workspace.

See [Material Lab](../demos/workbench/src/app.rs) for these pieces working
together with a live GPU preview, a data model and a keyboard command palette.

### Saving a workspace

Persist the dock separately from application data. Choose durable tab
identifiers that implement Serde serialization and deserialization. A layout
stores the split tree, sizes, pane IDs, tab order and active selections.

```rust
use zest::extras::{Dock, Edge};

let mut dock = Dock::new(["Map", "History"])?;
let inspector = dock.split(dock.first_pane(), Edge::Right, 0.30, ["Inspector"])?;
let saved = dock.save_layout()?;
let restored = Dock::<String>::load_layout(&saved)?;
assert_eq!(restored.active(inspector).map(String::as_str), Some("Inspector"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Load into a temporary value before replacing a running workspace.
`load_layout` checks the version, tree, ratios, identifiers and active indices.
A new session begins without an unfinished drag.

For tabs shared across native windows, create a `DockWindows<T>` and insert
one dock per window with a unique `u64` key. Share it between window closures
and call `show(ui, key, ui.viewport(), render)` in each. The native host
supplies the physical client origin and scale. A drop respects each pane's
rotation, scaling and clips, including across displays with different DPI.

The transfer wakes both views.
Moving a window's final tab closes the empty window. Remove closed windows
with `remove(key)`. A compositor that hides global positions limits dragging
to the local window. See the [two-window example](demos.md#two-window-docking) and
[multi-window tests](../crates/zest-extras/tests/windows.rs).

## Editable grids and dates

`DataGrid` owns string cells. Editing, sorting, filtering and moving a
column preserve source indices. Enter saves a cell, Escape cancels and
leaving a cell commits the edit. `visible_rows` returns source indices in
display order. The table builds only visible rows.

```rust
use zest::{extras::{Column, DataGrid, Date, DatePicker, Plot}, prelude::*};

let mut grid = DataGrid::new("Orders", [Column::new("Stock").sortable(), Column::new("Run")]);
grid.push(["Linen", "120"]);
grid.push(["Hemp", "80"]);
let mut picker = DatePicker::new(Date::from_ymd_opt(2026, 12, 1).unwrap()).range();
let mut plot = Plot::new(vec![120., 80.]).bars();
let mut ctx = Context::new();
ctx.frame(FrameInput::new(720., 850.), |ui| {
    grid.show(ui, "orders", 220.);
    if picker.show(ui, "ship") && let Some((start, end)) = picker.selection() {
        ui.label(format!("{start} to {end}"));
    }
    plot.show(ui, "Copies", 120.);
})?;
# Ok::<(), UiError>(())
```

Omit `.range()` for a single day.

## Dense plots

`Plot::new` accepts evenly spaced samples and draws a line by default.
Use `.bars()` to draw bars from zero. Click or drag to inspect a reading.
Arrow keys step through the original finite values. Home and End select the
first and last ones. Non-finite samples break the line. Read the zero-based
source index and value from `plot.selection()`.

```rust
use zest::extras::Plot;

let mut plot = Plot::new([5., f64::NAN, 7., 3.]);
assert!(plot.set_selection(Some(2)));
assert_eq!(plot.selection(), Some((2, 7.)));
assert_eq!(plot.values().len(), 4);
plot.set_values([2., 1.]);
assert_eq!(plot.selection(), None);
```

Keep the plot in application state. Replacing the data via `set_values`
rebuilds the index in linear time, except when passed the same `Arc<[f64]>`.
If the selected index still has a finite value, it stays selected.

On a dense plot, groups of adjacent readings share a small horizontal
interval. A line retains each group's first, lowest, highest and last samples
in chronological order. Gaps separate line segments even within one group.
Bars retain the largest excursions above and below zero. The vertical scale
uses the complete series. Resizing, changing DPI and clipping reuse the same
index. See the [latency dashboard](../examples/dashboard.rs) for 108,000
samples and a button that highlights the original peak.

## Inspecting data and editing code

The `widgets` feature includes `Inspect` and `CodeEditor`. Derived controls
use field names as stable keys. Use `#[inspect(name = "...")]` to change
a label or `#[inspect(skip)]` for fields outside the inspector.
Built-in implementations cover booleans, numbers, colors, strings and
text buffers. String fields preserve the selection and undo history while
displayed. Nested structs can implement or derive the same trait.

```rust
use zest::prelude::*;

#[derive(Inspect)]
struct Material {
    color: Color,
    #[inspect(name = "Surface roughness")]
    roughness: f32,
    enabled: bool,
}

fn properties(ui: &mut Ui<'_>, material: &mut Material, source: &mut TextBuffer) {
    if ui.inspect(material) {
        ui.request_repaint();
    }
    ui.add(CodeEditor::new(source).height(280.).completions(["Color", "Material"]));
}
```

The editor renders line numbers and Rust syntax highlighting. Prefix
completions come from keywords, names in the document and caller-provided
symbols. It uses the regular text buffer for editing and undo.

## Rich text, notifications and drag and drop

```rust
use std::time::Duration;
use zest::{extras::{DragDrop, RichText, Toast}, prelude::*};

fn view(ui: &mut Ui<'_>, drag: &mut DragDrop<u32, u32>, toast: &mut Toast) {
    let source = ui.button("Invoice 42");
    drag.source(&source, || 42);
    let target = ui.button("Archive");
    drag.target(ui, &target, 1);
    if let Some((folder, item)) = drag.finish(ui) {
        toast.push(format!("Moved {item} to folder {folder}"), Duration::from_secs(3));
    }
    let help = RichText::new()
        .styled("Tip ", Font::new(14., 600), ui.theme().colors.accent)
        .text("Drag an invoice or ").link("open help", "help");
    if help.show(ui, "tip") == Some("help") {
        toast.push("Drop on Archive to move an invoice", Duration::from_secs(4));
    }
    toast.show(ui, "notifications");
}
```

Retain the drag state and toast queue between frames. Register targets and
sources in either order, then call `finish` once. Escape cancels a drag.
Rich links return their destination to your application for handling.
Toasts stay in the window. Use [desktop services](widgets.md#window-chrome-and-desktop-services)
to request a system notification.

The optional `dialogs` feature re-exports `zest::extras::FileDialog` and
`AsyncFileDialog` on Windows, macOS and Linux. For example, call
`FileDialog::new().pick_folder()` after a button click. Cancellation returns
`None`. The [Studio example](../demos/gallery/examples/studio.rs) uses
file filters and explicit open and save actions.
