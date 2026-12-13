# Editor components

Enable `extras` on the `zest` facade. It includes `widgets` and works in
headless tests. Enable `desktop` as well for native windows. Keep each
controller in the same application struct that owns the data it presents.

## Share an action between buttons, shortcuts and search

A command stores a typed action, label, optional shortcut, keywords and focus
role. The registry rejects duplicate actions and shortcuts with overlapping
scopes. `set_enabled` affects the shortcut, button, menus and palette together.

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
content. Drag or use arrow keys to resize, double-click to reset.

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
