# Zest widgets, input and wgpu integration

[Zest](../README.md) · [Documentation](index.md) · **English** · [Русский](ru/widgets.md) · [简体中文](zh-CN/widgets.md) · [Español](es/widgets.md) · [日本語](ja/widgets.md) · [Português (Brasil)](pt-BR/widgets.md)

**On this page** · [The frame contract](#the-frame-contract) · [Identity and input](#identity-and-input) · [Layout and custom widgets](#layout-and-custom-widgets) · [Editors, images and background work](#editors-images-and-background-work) · [Lists and headless testing](#lists-and-headless-testing) · [Embed in a wgpu application](#embed-in-a-wgpu-application) · [Grid and styled controls](#grid-and-styled-controls) · [Panels, images and effects](#panels-images-and-effects) · [Window chrome and desktop services](#window-chrome-and-desktop-services)

Enable `desktop` for a native window. Use `widgets` for CPU-only frames or
`widgets,gpu` to embed in an existing renderer. Add optional features such as
`images` and `shell` for the corresponding examples. See the
[Cargo feature table](reference.md#choose-a-feature-set).

## The frame contract

[Multiple windows](#multiple-windows)

The application owns the data. Each window has a persistent `Context` for
input, identities, layout, text caches and animations. A `Ui` exists for one
declaration. A `Frame` owns the layout snapshot, ordered paint commands and
visible CPU textures, so it can outlive the next declaration.

```no_run
use zest::prelude::*;

fn main() -> zest::desktop::Result {
    let mut name = TextBuffer::new("Zest");
    let mut greeting = String::new();
    run("Hello", move |ui| {
        ui.heading("Welcome");
        let submitted = ui.text_edit(&mut name, "Your name").submitted();
        let clicked = ui.primary_button("Say hello").clicked();
        if submitted || clicked {
            greeting = format!("Hello, {}!", name.text());
        }
        ui.label(&greeting);
    })
}
```

Use `run_with(WindowOptions::new("Title"), context, view)` to customize
the initial size, minimum size, backend and root panel. For a native window
icon, set `options.icon` to `Some(zest::desktop::WindowIcon::from_rgba(pixels,
width, height)?)` using tightly packed, straight RGBA8 pixels. Windows uses it
for the taskbar too. Platforms with application-wide icons use their bundle
or launcher metadata.

`ui.close()` requests a clean exit. `ui.minimize()` minimizes a desktop
window or backgrounds an
Android task. Embedded hosts can read both requests from `Frame`. These flags
apply to one frame and close takes priority. The desktop loop sleeps when idle.
Request a future frame with
`ui.request_repaint_after(duration)` for animations or timed feedback.

The view runs once per build. Declare each widget unconditionally when it should
exist. For instance, compute the button response before combining it with
another condition. A short-circuited `a || ui.button(...).clicked()` can omit
the button for a frame. Changes to application data affect subsequent UI in
the same closure. Built-in edits request a follow-up frame to refresh earlier
siblings. Call `ui.request_repaint()` when custom logic needs the same behavior.

### Multiple windows

Use `run_windows` once on the main thread. Each `DesktopWindow` has its own
context, GPU device and repaint schedule. Share application data explicitly.
For example, a button in one window can wake an otherwise idle second window.

> **Copying Rust examples.** Lines starting with `# ` (a hash and a space) support rustdoc tests. For use in an existing function, copy the visible logic and keep your own error handling. Leave Rust attributes such as `#[derive(...)]` intact.

```no_run
use std::cell::Cell;
use zest::prelude::*;

let count = Cell::new(0_u32);
let preview = Context::new();
let signal = preview.repaint_signal();
let edit = DesktopWindow::new(WindowOptions::new("Tools"), Context::new(), |ui| {
    if ui.button("Add item").clicked() {
        count.set(count.get() + 1);
        signal.request();
    }
});
let view = DesktopWindow::new(WindowOptions::new("Preview"), preview, |ui| {
    ui.label(format!("Items  {}", count.get()));
});
run_windows([edit, view])?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

Closing either window leaves the other running. A `RepaintSignal` holds a
weak reference. Its `request()` returns false once the context is gone.
`DesktopWindow::with_gpu` also gives the callback a `&mut FrameRenderer`.
The [material preview](../demos/workbench/src/gpu.rs) uses this hook to render
to a texture. Key cached GPU objects by `gpu.renderer().id()`. A new
`RendererId` means you need to rebuild pipelines and register textures
again, even if the same GPU adapter is still in use.

When wgpu reports a lost device, the window runner keeps the application and
widget state, replaces the renderer, then rebuilds the UI on the new device.
Input already handled by the frame is consumed once. The replacement must
present successfully before another recovery attempt. Errors returned by
application code, including validation failures without a device loss,
propagate to the caller.

## Identity and input

[Menus and shortcuts](#menus-and-shortcuts) · [Nested menus](#nested-menus) · [Pointer and touch](#pointer-and-touch) · [System bars and on-screen keyboards](#system-bars-and-on-screen-keyboards) · [File drops](#file-drops)

Static controls use the caller's source location and surrounding identity path.
Use `add_keyed` or `push_id` with stable business identifiers in loops and in
helpers invoked at multiple call sites. Labels may change without resetting
focus. Reusing an ID twice under one parent fails reconciliation. Removing a
node drops its retained interaction state. A `SemanticTarget` acquired before
removal cannot act on a later instance with the same key.

For a string identifier use `ui.add_keyed_ref(id, widget)`,
`ui.push_id_ref(id, |ui| ...)`, `ui.panel_with_ref(id, panel, |ui, id| ...)`
or `ui.region_ref(id, panel, role, props, |ui, response| ...)`. All four
borrow the key for the duration of the call and skip formatting a copy.
Their identities match the corresponding owned or numeric key with the
same spelling, so switching preserves focus and pending activation.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let entries = [(51, "Olive"), (72, "Lemon")];
let mut selected = 51;
let frame = ctx.frame(Size::new(420.0, 220.0), |ui| {
    for (id, name) in entries {
        let row = Button::new(name).selected(selected == id);
        if ui.add_keyed(id, row).clicked() {
            selected = id;
        }
    }
})?;
assert!(frame.stats.textures > 0);
# Ok::<(), zest::widgets::UiError>(())
```

- `clicked()` covers pointer release, keyboard activation and semantic activation.
  `activations()` preserves the sources when several actions arrive together.
- `changed()` describes a change to the bound value. `submitted()` reports
  Enter in a single-line editor. `input_rejected()` reports a size limit.
- `has_focus()`, `hovered()`, `pressed()` and `rect` reflect the last input
  geometry. For the newly computed rectangle use `frame.layout.bounds(&id)`.
- `ui.enabled(false, |ui| ...)` disables an entire branch. `ui.modal` creates
  a window-level dialog. Keep declaring it while open, then omit it to restore
  the prior focus. One high-level modal can be open in a window.
  Check `ui.pressed_outside()` inside the dialog to let a backdrop press
  dismiss it. A combo box inside it has its own nested focus scope.
- Keyboard traversal uses Tab and Shift+Tab. Sliders support arrows, Page Up,
  Page Down, Home and End. The platform layer handles plain text clipboard
  operations and IME candidate placement.

### Menus and shortcuts

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut preset = 1;
let mut saved = None;
let save = Shortcut::command('S');
let mut view = |ui: &mut Ui<'_>| {
    ui.combo_box("Quality", &mut preset, ["Draft", "Normal", "Print"]);
    let button = ui.primary_button("Save");
    ui.tooltip(&button, save.to_string());
    if ui.take_shortcut(save) || button.clicked() {
        saved = Some(preset);
    }
};
let viewport = Size::new(380.0, 240.0);
ctx.frame(viewport, &mut view)?;
assert!(ctx.handle_event(Event::Shortcut(save)));
ctx.frame(viewport, view)?;
assert_eq!(saved, Some(1));
# Ok::<(), UiError>(())
```

`ComboBox::new` accepts a selection index and labels. Set `.placeholder(...)`
for an unset index. Arrow keys navigate the open choices. Enter selects and
Escape dismisses. A tooltip appears on hover above the usual panel clips.

Use `menu_button` for actions and `context_menu` on an existing response.
Both return the chosen action once. Declare the menu with its owner on each
frame. A right-click targets the nearest registered ancestor. The menu key
or Shift+F10 starts at the focused control. Up and Down wrap, Home and End
move to the first and last available entries. Clicking outside consumes
the press and closes the menu.

```rust
use zest::{prelude::*, widgets::testing::{Harness, Query}};

let mut app = Harness::new(Context::new(), FrameInput::new(360., 260.), 0u32, |count, ui| {
    let actions = || [
        MenuItem::new("Add", 1),
        MenuItem::new("Reset", 0).enabled(*count != 0),
    ];
    let selected = ui.menu_button("Edit", actions());
    let counter = ui.button(format!("Count {count}"));
    let context = ui.context_menu(&counter, actions());
    match selected.or(context) {
        Some(0) => *count = 0,
        Some(step) => *count += step,
        None => {}
    }
})?;
app.find(Query::new().named("Count 0"))?.context_menu()?;
app.key(Key::Enter)?;
assert_eq!(app.state, 1);
# Ok::<(), zest::widgets::testing::TestError>(())
```

Changing labels, item order, hints or availability closes a menu and drops
pending selections. Use `MenuItem::key(document_id)` when labels can stay the
same after changing the target. `hint` displays a shortcut but does not bind
it. A closed context menu does not consume a lazy iterator of entries.

`Shortcut::command` uses physical letter and digit positions with Ctrl on
Windows/Linux and Command on macOS. A Cyrillic input layout keeps the same
shortcut keys. Use `.shift()` for Shift or `Shortcut::function(6)` for F6.
The active scope consumes a matching shortcut once. Editors keep their own
clipboard, selection and undo shortcuts. IME composition suppresses app chords.

### Nested menus

Pass a tree of `MenuItem` values to `ui.menu_bar` for a horizontal bar,
`ui.vertical_menu` for a persistent vertical list, or to `ui.menu_button`
or `ui.context_menu` for a popup. Only leaf items carry actions. A menu
returns `Some(action)` once, at its declaration site. Actions can borrow
application data and need no `Clone` implementation.

```rust
use zest::{prelude::*, widgets::testing::{Harness, Query}};

fn commands() -> [MenuItem<&'static str>; 2] {
    [
        MenuItem::submenu("File", [
            MenuItem::submenu("Export", [
                MenuItem::new("PNG", "png"),
                MenuItem::new("SVG", "svg"),
            ]),
            MenuItem::separator(),
            MenuItem::new("Save", "save").enabled(false),
        ]),
        MenuItem::new("Guides", "guides").checked(true),
    ]
}

let mut app = Harness::new(Context::new(), FrameInput::new(860., 480.), None, |chosen, ui| {
    let top = ui.menu_bar(commands());
    let side = ui.panel(Panel::column().width(180.), |ui| ui.vertical_menu(commands()));
    if let Some(action) = top.or(side) {
        *chosen = Some(action);
    }
})?;
let bar = app.find(Query::new().role(SemanticRole::MenuBar))?.target().id().clone();
app.find(Query::new().within(&bar).named("File"))?.focus()?;
for key in [Key::Down, Key::Right, Key::Down, Key::Enter] {
    app.key(key)?;
}
assert_eq!(app.state, Some("svg"));
# Ok::<(), zest::widgets::testing::TestError>(())
```

| Input | Result |
| --- | --- |
| F10 | Focus the first available heading on the bar. |
| Left / Right on the bar | Focus the previous or next heading. |
| Down / Up on a heading | Open the first or last available child. |
| Up / Down in a vertical list | Wrap through available commands. |
| Right on a branch | Open it and focus its first available command. |
| Enter, Space, click or tap | Open a branch or invoke a leaf and close the menu. |
| Left / Escape in a submenu | Return one level and restore focus on the parent. |
| Move the pointer across an open bar | Switch branches without clicking. |

Submenus open beside their parent and flip inward near the edge. When
space is tight, one panel shows the current level and a back row.
Long panels scroll independently. Empty branches, separators and disabled
rows are skipped during keyboard navigation. The application owns the
value shown by `.checked(bool)`. Use `.key(...)` for dynamic targets,
including nested commands. See the [interactive example](demos.md#nested-menus).

### Pointer and touch

Hosts send logical pixel positions in `Event`. For a touchscreen use
`Event::Touch { id, phase, position }` with a stable contact ID. Send
`TouchPhase::Start`, any moves, then `End` or `Cancel`. The desktop runner
already translates these events. Avoid synthesizing a second mouse click.

The first contact owns the gesture. A tap activates on release. Passing six
logical pixels disarms a tap even at a scroll limit. A horizontal slider drag
edits its value. A vertical drag over the slider scrolls its ancestors.
Interactive canvases, tabs and scrollbar thumbs receive drags directly.

Panning keeps the original scrollport even as rows unmount. Remaining motion
passes to parents up to the modal boundary. Additional contacts are ignored
except on a `CanvasView`, where a second finger can pinch and pan.

Send `Event::Focus(false)` on focus loss or `Event::Cancel` on suspension.
Blur cancels gestures and IME composition and blocks keyboard input.
Send `Event::Focus(true)` when the window becomes active again. Zest restores
the previous widget only if the original instance is still visible, enabled
and allowed by the current modal scope. A replacement with the same key
does not inherit input.

### System bars and on-screen keyboards

Keep `FrameInput` and all pointer events in full-window logical coordinates.
Set `Context::safe_area` to the logical pixels reserved along each edge. Android
does this automatically. If a keyboard covers a navigation bar, reserve the
greater of the two bottom insets. When the host already resizes the surface
to exclude a bar, leave that edge at zero.

`ui.viewport()` returns the usable size. `ui.content_rect()` also gives its
window origin. Nonzero insets clip the root and let it scroll to the focused
field without changing its ID. Popups use that same usable rectangle. The
frame's layout and GPU output still cover the whole window.

```rust
use zest::prelude::*;
let mut ctx = Context::new();
ctx.safe_area = Edges { top: 24., bottom: 288., ..Edges::default() };
let frame = ctx.frame(FrameInput::new(390., 844.), |ui| {
    assert_eq!(ui.content_rect(), Rect::from_xywh(0., 24., 390., 532.));
    ui.label("Above the keyboard");
})?;
assert_eq!(frame.layout.viewport(), Size::new(390., 844.));
# Ok::<(), UiError>(())
```

### File drops

`Event::HoveredFile`, `HoveredFileCancelled` and `DroppedFile` carry native
file drag events. Call `ui.hovered_files()` for feedback and
`ui.take_dropped_files()` once to receive the paths in the active scope.
Check type and size before opening a dropped file. These window-level events
can arrive while the source application still has keyboard focus.

## Layout and custom widgets

[Color and custom sliders](#color-and-custom-sliders) · [Editing gradients](#editing-gradients) · [Layer effects](#layer-effects) · [Navigating a document](#navigating-a-document) · [Animation](#animation)

When a composite control cannot represent an input, call
`ui.report_invalid_widget(&response.id, "row height")` and return from
the control. For a panel, use the ID passed to `panel_with_ref`.
The frame reports `UiError::InvalidWidget` before committing the new
scene. The closure continues to run, so validate before changing your
application model. The [dashboard](../examples/dashboard.rs) uses this
pattern when changing the size of its sample list.

Panels use logical pixels with Flexbox. A row centers its children on the
cross axis. A column stretches them. Use `.grow()` for leftover space,
`.wrap()` for flow across lines, `.scroll()` for a clipping scrollport and
`.absolute(x, y)` for placement outside the normal flow. Scrollbars use both
axes. Wheel movement left over at an inner edge reaches the parent. In a
desktop window Shift+wheel moves horizontally.

Use `ui.label_ref(title)` and `ui.button_ref(action)` for text that already
lives in your model. For styling or a custom key use `Label::borrowed` or
`Button::borrowed`. The source only has to live until the control is added.
A label or button built with `new` still owns its text, which works well
with `format!` and when returning widgets from helper functions.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut name = String::from("Quarterly report");
ctx.frame(Size::new(320., 100.), |ui| {
    ui.add_keyed_ref("title", Label::borrowed(&name).heading().ellipsize());
    name.clear();
    name.push_str("Download");
    ui.add_keyed_ref("download", Button::borrowed(&name).primary());
})?;
# Ok::<(), UiError>(())
```

Use `Label::new(title).single_line()` to flatten hard line breaks to spaces,
or `.no_wrap()` to keep explicit breaks and disable soft wrapping.
Use `Label::new(title).ellipsize()` for a shrinking, single-line label.
The shaped text fits its assigned width without splitting a grapheme cluster.
The full name stays in the semantic tree. `response.truncated()` reports the
last completed frame and `ctx.displayed_label(&response.id)` returns the
painted string after layout. These are useful for showing the full title in
a tooltip or checking a narrow layout in a test.

```rust
use zest::prelude::*;

struct Gain<'a>(&'a mut f32);

impl Widget for Gain<'_> {
    fn ui(self, ui: &mut Ui<'_>) -> Response {
        ui.column(|ui| {
            ui.caption(format!("Gain  {:.1} dB", self.0));
            ui.add(Slider::new(self.0, -24.0..=6.0).named("Gain").step(0.5))
        })
    }
}

let mut ctx = Context::new();
let mut gain = -3.0;
ctx.frame(Size::new(380.0, 180.0), |ui| {
    let card = Panel::column().padding(12.0).radius(10.0)
        .shadow(Shadow::new(18., Color::BLACK.alpha(72).linear()).offset(0., 5.))
        .background(ui.theme().colors.surface);
    ui.panel(card, |ui| { ui.add(Gain(&mut gain)); });
})?;
# Ok::<(), zest::widgets::UiError>(())
```

`Panel::shadow` casts the panel's rounded silhouette behind its background.
Only ancestors clip it. The shadow has no effect on layout, scrolling or hit
testing. Its blur radius is the distance in logical pixels at which the
filter reaches zero. For a custom canvas, call `painter.shadow(bounds, radius,
shadow)` before the fill. The shader evaluates the filter using one instance
in the same batch as normal shapes, without an intermediate texture.

Use `ui.region` when the compound widget itself needs a role, focus or
activation. Clicks on nested controls belong to the nested control.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut pinned = false;
ctx.frame(Size::new(380.0, 180.0), |ui| {
    let props = SemanticProperties::default().named("Brushes").test_id("brushes");
    let (row, _) = ui.region(
        "brushes", Panel::row().gap(12.0), SemanticRole::Row, props,
        |ui, _| {
            ui.label("Brushes");
            ui.checkbox(&mut pinned, "Pin");
        },
    );
    if row.clicked() {
        ui.label("Selected brushes");
    }
})?;
# Ok::<(), UiError>(())
```

`ui.canvas` takes a name, style, interaction flag and a paint closure. Move
the data needed for drawing into the closure. Zest invokes it after layout
with the effective clip already applied. Use `CanvasInfo::bounds` for local
coordinates and the returned `Response` for pointer positions, capture and
keys. `Color::rgb` takes packed sRGB. Call `.linear()` for paint primitives.
Lines have round caps. Rounded boxes support an inside border. See
[controls.rs](../demos/gallery/src/controls.rs) and
[canvas.rs](../demos/gallery/src/canvas.rs).

`Panel::radius` rounds the background and border. Use `Panel::clip_rounded`
to also clip child content, pointer hits and scrollbars. It enables scrolling
on overflow. `Image::radius` follows the visible image after fitting. For a
circular portrait combine a square size, `ImageFit::Cover` and a radius of
half the side. Custom canvases can call `Painter::with_rounded_clip` for
individual layers. See the [color picker](../demos/gallery/src/images.rs).

Use `Theme::light()`, `Theme::dark()` or `Theme::high_contrast()` as a
starting point. Set `context.theme` before the first frame. `ui.set_theme`
schedules a window change for the next frame and `ui.with_theme` changes a
subtree for the current declaration. Set `theme.transition` to
`Duration::ZERO` to disable built-in transitions and `ui.animate`.

### Color and custom sliders

Keep the `ColorPicker` next to your data. Use `.opaque()` to hide opacity.
The picker remembers hue on gray and black. `color()` keeps the last valid
value during a partial edit, and `has_valid_input()` can guard a Save button.
`set_color` replaces the draft when the user selects another swatch.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut picker = ColorPicker::new("Ink", Color::rgb(0x8046ec));
let mut value = 0.4;
ctx.frame(Size::new(360., 440.), |ui| {
    if ui.add(&mut picker).changed() {
        let ink = picker.color();
        assert_eq!(Color::from_hex(&ink.to_hex()), Some(ink));
    }
    let ink = picker.color();
    ui.add(Slider::new(&mut value, 0.0..=1.0).named("Strength").paint(move |p, info| {
        let track = info.track(12.);
        if !track.is_empty() {
            p.gradient(LinearGradient::horizontal(
                track, Color::BLACK.linear(), ink.linear()
            ).radius(6.))?;
        }
        p.circle(info.thumb(), 8., info.canvas.theme.colors.text.linear())
    }));
})?;
# Ok::<(), UiError>(())
```

On the color field, arrows adjust saturation and value. Hold Shift to take
larger steps. Home and End reach minimum and maximum saturation, Page Down
and Page Up select black and maximum brightness. Hue and opacity are normal
sliders. `Slider::paint` changes only their appearance. It receives the
clamped value, fraction, layout, state and the same axis used by pointer input.

`Color::from_hex` reads `#RRGGBB` and `#RRGGBBAA` with alpha last. The picker
also accepts input without `#`. `SrgbGradient::new(bounds, corners)` takes
four colors in sRGB bytes, ordered top left, top right, bottom left, bottom
right. Paint it with `p.srgb_gradient(...)` for a gradient that matches the
color field. `p.gradient(...)` interpolates two stops in linear light.

### Editing gradients

`ui.gradient_panel` applies a [multi-stop gradient](paths.md#multi-stop-gradients) to a panel.
It replaces the background and follows the existing corner radius, border, shadow and transform. Use
`p.fill_gradient(bounds, radius, &fill)` on a canvas.

```rust
use zest::prelude::*;

let fill = Gradient::angled(35_f32.to_radians(), [
    (0., Color::rgb(0x283782)),
    (0.4, Color::rgb(0x11d6d1)),
    (1., Color::rgb(0xffec99)),
]);
let mut editor = GradientEditor::new("Sky", fill)?;
let mut picker = ColorPicker::new("Stop", editor.selected_color());
let mut ctx = Context::new();
ctx.frame(FrameInput::new(440., 580.), |ui| {
    let selection = (editor.selected(), editor.gradient().stops().len());
    ui.add(&mut editor);
    if selection != (editor.selected(), editor.gradient().stops().len())
        || picker.color() != editor.selected_color()
    {
        picker.set_color(editor.selected_color());
    }
    if ui.add(&mut picker).changed() {
        editor.set_selected_color(picker.color());
    }
    let panel = Panel::column().height(120.).radius(14.);
    ui.gradient_panel(panel, editor.gradient(), |_| {});
})?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

Keep both editors in application state. The ramp shows the stops from left to
right for every fill type. Tap a marker to select it. Drag it or tap empty
space to move it. Shift-click adds a sampled color. Page Up and Page Down
select a neighbor. Arrows move the stop by 1%, or 10% with Shift. Home and
End move it to the edges. Enter inserts in the widest gap. Delete removes a
stop when more than two remain. The slider's semantic range is 0 to 100.

`Response::changed()` reports edits to the ramp, including changes in stop
order. Read `selected()` to track selection separately.
The [Gallery example](../demos/gallery/src/gradients.rs) adds touch buttons for cycling,
inserting and removing stops, and exports a Rust expression for the fill.

### Layer effects

`Ui::layer_panel` composites a panel's shadow, background, children, focus
rings and scrollbars together. The entire panel can fade without changing
the contrast between its text and its own background before compositing.

```rust
use zest::prelude::*;

fn preview(ui: &mut Ui<'_>, opacity: f32) {
    let effect = Layer::opacity(opacity).saturation(0.4);
    let panel = Panel::column().background(Color::WHITE).padding(12.);
    ui.layer_panel(panel, effect, |ui| {
        ui.label("Preview");
        ui.button("Open");
    });
}
```

Call `ui.set_layer(&id, effect)` on a keyed panel or a control's response ID
to apply an effect to an existing subtree. The last setting for an ID wins
within the frame. Changing only these settings preserves layout, semantics
and input, including at zero opacity. Use `ui.enabled(false, …)` if input
should be disabled or omit the subtree to remove it from the view.
See [compositing order and ranges](paths.md#isolated-layers) and the
[interactive example](demos.md#layer-mixer).

### Navigating a document

Keep one `CanvasView` per interactive viewport in application state. The center
uses document coordinates. Zoom is the number of logical pixels per document
unit. DPI is a separate conversion. The [transit map](../demos/gallery/src/map.rs)
shows how to cull a regular grid, pick a station and draw labels.

```rust
use zest::prelude::*;

fn map(ui: &mut Ui<'_>, camera: &mut CanvasView) {
    let label = ui.canvas_text("Origin", ui.theme().body).unwrap();
    let style = Style { height: Length::Px(280.), ..Default::default() };
    ui.canvas_view("Document grid", style, camera, move |p, info, view| {
        let origin = Point::new(0., 0.);
        let step = Size::new(64., 64.);
        let (cols, rows) = view.visible_cells(origin, step, 1_000, 1_000);
        for y in rows {
            for x in cols.clone() {
                let dot = Point::new(x as f64 * step.width, y as f64 * step.height);
                p.circle(view.transform.map(dot), 2., info.theme.colors.muted.linear())?;
            }
        }
        label.paint(p, view.transform.map(origin), info.theme.colors.text)
    });
}

let mut ctx = Context::new();
let mut camera = CanvasView::default();
camera.set_zoom_range(0.5, 4.);
ctx.frame(FrameInput::new(520., 360.), |ui| map(ui, &mut camera))?;
# Ok::<(), UiError>(())
```

Drag or press arrow keys to pan. Shift makes the arrow step larger. Page Up
and Page Down zoom at the center. Ctrl+wheel (Command on macOS) zooms under
the pointer. A two-finger touch gesture can move the focus while scaling.
Ordinary wheel events scroll the surrounding panel. Embedded hosts can send
`Event::Zoom { position, factor }` directly.

`CanvasProjection::visible` is a conservative document rectangle, suitable
for querying an index. The painter enforces the full clip including rounded
ancestors. To pick from input, call `camera.project(bounds, bounds)` with the
response's previous bounds and apply `projection.inverse.map(point)`. Programmatic
`pan` takes a logical delta. `zoom_at` keeps the document position under the
given anchor fixed even at the configured limits.

Prepare `ui.canvas_text` before the deferred paint closure on every frame.
It returns the natural size and uses the same shape cache and text atlas
as ordinary labels. Draw it at multiple positions and tints without extra
scene nodes. For a long document, prepare just the visible labels. Provide
semantic names and equivalent controls for important interactive content.

### Animation

`ui.animate(key, target, transition)` returns the current scalar. A new key
starts at its target. Each subsequent change continues from the value at
`FrameInput::time`, including reversals. Keys belong to the current panel and
`push_id` scope. Give each track a unique key. A successful frame drops any
track that was omitted.

```rust
use zest::prelude::*;

fn activity(ui: &mut Ui<'_>, busy: bool) {
    let t = ui.animate("status", if busy { 1. } else { 0. }, Transition::SPRING);
    let colors = ui.theme().colors;
    let tint = colors.muted.mix(colors.accent, t.clamp(0., 1.));
    ui.canvas("", Style { height: Length::Px(32.), ..Default::default() },
        false, move |p, info| {
            let origin = info.bounds.origin;
            let center = Point::new(origin.x + 16., origin.y + 16.);
            p.circle(center, 5. + 4. * t.clamp(0., 1.), tint.linear())
        });
}
```

`Transition::linear` and `smooth` take a duration. `cubic_bezier` takes a
duration and two control points. A spring retains velocity when its goal
changes. `Transition::spring(2.5, 0.72)` specifies frequency in Hz and a
damping ratio. The checked constructors return `None` for invalid inputs.
Springs can overshoot. Use the result in paint to reuse layout, or pass it
to a size setter when surrounding controls should move. The host should
honor `Frame::repaint_after` until the transition settles. The
[curve editor](../demos/gallery/src/canvas.rs) demonstrates both timing modes.

## Editors, images and background work

[Images](#images) · [Background work](#background-work)

`TextBuffer` retains the selection, undo history and IME preedit. A
`TextEdit` borrows it for the declaration. `.multiline(height)` enables
wrapping and internal scroll. `.byte_limit(n)` limits the size after
replacement. An insertion exceeding the limit is rejected in full. The
shaper accepts at most 64 KiB of UTF-8 per paragraph, including initial text.
Selection-only edits reuse existing bitmaps. Large reflowed paragraphs retain
their full geometry and rasterize just the visible tiles.

Single-line labels and committed single-line input turn CRLF, CR, LF,
vertical tab, form feed, next line (U+0085), line separator (U+2028) and
paragraph separator (U+2029) into one space per break. Multiline editors
normalize CRLF and CR to LF and preserve the remaining characters. Byte
limits apply to this result. Initial application text stays unchanged, and
IME preedit keeps its original offsets until commit.

`Context::native_edit` accepts a replacement and a directional selection in
UTF-8 bytes. For UIKit, Android and web fields use `native_edit_utf16` with
UTF-16 offsets. The editor maps both endpoints through line normalization
and rejects the complete edit if a new endpoint would split a grapheme.
For a direct buffer update, `TextBuffer::replace_all(text, selection)` uses
the supplied text verbatim. Undo and redo restore the corresponding selection.
Run `cargo run --example reply_editor --features desktop` to load a template,
type over a selected name and copy the edited subject and message.

The widget defaults include Noto Sans and Noto Sans Arabic. To choose other
fonts, use `Context::with_fonts(&[font_bytes, fallback_bytes])` with trusted
font data. Direct users of `zest-widgets` can disable default features to
omit the embedded fonts. The packaged fonts cover the languages shown in
the gallery. Other scripts may require more fallback families.

### Images

```rust
use zest::prelude::*;

let pixels = ImageData::from_rgba8(2, 1, vec![255, 0, 0, 255, 0, 255, 0, 255])?
    .with_filter(ImageFilter::Linear);
let mut ctx = Context::new();
let frame = ctx.frame(Size::new(350.0, 180.0), |ui| {
    ui.row(|ui| {
        ui.add(Image::new(&pixels).width(100.0).alt("Two color swatch"));
        ui.add(Image::new(&pixels).size(70.0, 70.0).fit(ImageFit::Cover).radius(35.));
    });
})?;
assert_eq!(frame.stats.textures, 1);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Create `ImageData` once and keep it with the application. Clones share the same
bytes and upload identity. A custom canvas can call `ui.image_id(&pixels)`
during declaration and pass the result to `zest::paint::Image::new` inside
its paint callback. CPU frames retain their assets independently of a GPU.

The default `ImageFilter::Nearest` preserves the original texels. Choose
`ImageFilter::Linear` on an asset to smooth a scaled image. The renderer
multiplies RGB by alpha in linear light before filtering, so transparent
neighbors cannot tint the visible edge.

The CPU asset stays in straight-alpha
sRGB. A changed filter creates a new upload identity, so retain the returned
value between frames. See [images.rs](../demos/gallery/src/images.rs).

For a same-device texture, `FrameRenderer::register_filtered` accepts a
`wgpu::FilterMode`. The host controls the pixel format and contents. For a
texture that already includes alpha in its linear RGB values, use
`Image::from_texture(id, width, height).premultiplied()`. On a custom
canvas, set `zest::paint::Image::premultiplied` on that image. Tint is
always straight color.

### Background work

For asynchronous work, obtain `ui.repaint_signal()` and move it into the
worker. Call `signal.request()` after sending an application message. For
a replaceable load, use `AsyncResource::begin` to obtain a one-shot producer.
On the UI thread, `poll` publishes the newest result without waiting.

```no_run
use zest::prelude::*;

let mut file = AsyncResource::<String, std::io::Error>::new();
run("Background file", move |ui| {
    if ui.button("Read file").clicked() {
        let request = file.begin(ui.repaint_signal());
        std::thread::spawn(move || {
            if !request.is_cancelled() {
                request.finish(std::fs::read_to_string("notes.txt"));
            }
        });
    }
    match file.poll() {
        LoadState::Loading => { ui.caption("Reading…"); }
        LoadState::Ready(text) => { ui.label(format!("{} bytes", text.len())); }
        LoadState::Failed(error) => { ui.label(error.to_string()); }
        _ => {}
    }
})?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

The application picks an executor. A new request supersedes the previous
producer. Cancellation is cooperative. Dropping an unfinished producer wakes
the consumer with `LoadState::Cancelled`.

## Lists and headless testing

[Select a group of rows](#select-a-group-of-rows) · [Drive an app without a window](#drive-an-app-without-a-window)

`ListLayout::fixed` uses constant storage for row geometry. Change its count
with `resize_fixed`. It retains overscan and removes pins for deleted rows.
An invalid total height or a variable layout returns `false` without changes.
`ListLayout::variable` takes row heights and uses a prefix sum with binary search.

For expandable rows, choose `ListLayout::dynamic`. Read the current height
with `row_height` and change it with `set_row_height` in O(log n) time.
Only dynamic lists accept individual changes. Invalid heights and indices
leave the list intact. A successful update keeps pins and reveal requests.

```rust
use zest::prelude::*;

let mut list = ListLayout::dynamic(std::iter::repeat_n(32., 100_000)).unwrap();
let range = list.range(1604., 320.);
let anchor = list.anchor(range.offset, |i| i).unwrap();
assert!(list.set_row_height(12, 96.));
assert_eq!(list.row_height(12), Some(96.));
assert_eq!(list.position(anchor.key) + anchor.offset, 1668.);
assert!(list.restore(&anchor, |&i| Some(i)));
```

When a click changes a row, record its index in the builder and resize it
after `show` returns. Call `ui.request_repaint()` for the next frame.
The [build history example](../examples/build_history.rs) keeps the same
record visible when closing an expanded row above the viewport.

The visible range, overscan and explicit pins invoke the row builder. Keep
data and selections outside the rows. Use `show_keyed` to receive the same
key used to identify each row. A duplicate pin never causes a second lookup.
`show_keyed_ref` borrows the list name and formats a `Display` key once per
mounted row. For numeric IDs and other keys up to 124 UTF-8 bytes this
avoids a temporary heap string. Longer keys keep every byte. You can switch
between these methods without losing row state when key text stays the same.
Use `scroll_to` to mount an offscreen record before focusing or querying it.
`reveal` moves only far enough to expose the row. `index_at` maps a content
position to a row. To preserve the view across insertions or new heights,
save the first visible key and pixel offset from the latest `ListRange`.

```rust
use zest::prelude::*;

let keys = [10, 20, 30];
let old = ListLayout::variable([24.0, 40.0, 36.0]).unwrap();
let range = old.range(26.0, 60.0);
let anchor = old.anchor(range.offset, |i| keys[i]).unwrap();
assert_eq!(anchor, ListAnchor { key: 20, offset: 2.0 });
let updated = [5, 10, 20, 30];
let mut list = ListLayout::variable([28.0, 24.0, 40.0, 36.0]).unwrap();
assert!(list.restore(&anchor, |key| updated.iter().position(|k| k == key)));
let mut ctx = Context::new();
ctx.frame(Size::new(300.0, 180.0), |ui| {
    let range = list.show_keyed_ref(ui, "list", 60.0, |i| updated[i], |ui, _, key| {
        ui.label(key.to_string());
    });
    assert_eq!(range.offset, 54.0);
})?;
# Ok::<(), UiError>(())
```

The same view works in a test without creating a window.

```rust
use zest::{prelude::*, semantics::SemanticQuery};

let mut ctx = Context::new();
let mut list = ListLayout::fixed(100_000, 42.0).unwrap();
list.scroll_to(99_999);
let mut selected = None;
let mut view = |ui: &mut Ui<'_>| {
    list.show(ui, "rows", 210.0, |i| i, |ui, i| {
        if ui.selectable(selected == Some(i), format!("Row {i}")).clicked() {
            selected = Some(i);
        }
    });
};
let viewport = Size::new(340.0, 300.0);
ctx.frame(viewport, &mut view)?;
let last = ctx.semantics().find_target(SemanticQuery::new().named("Row 99999"))?;
assert!(ctx.activate(&last));
ctx.frame(viewport, view)?;
assert_eq!(selected, Some(99_999));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Use `ctx.focus`, `ctx.set_value`, `ctx.scroll` and `ctx.type_text` with live semantic targets.
Queries accept role, name, test ID, value, availability and scope filters.
`ctx.semantic_view()` joins state with current bounds and clips. This inspection
API is available without a native accessibility adapter.

### Select a group of rows

A regular `ui.checkbox(&mut flag, label)` edits a boolean. Use
`ui.checkbox_state(&mut state, label)` for a group that can be partly
selected. Derive `CheckState::from_counts(selected, total)` from the whole
collection, including unmounted rows. An empty group is unchecked.
Activating a mixed checkbox selects the group. The next activation clears it.

The [bulk selection example](../examples/bulk_selection.rs) keeps a default
selection and a set of exceptions keyed by runner ID. Selecting all clears
the exceptions without iterating over the source rows. Individual changes
request a redraw so the header reflects the new count. A borrowed caption
can reuse the same formatting buffer for every visible row.

Partial selection is exposed as `SemanticValue::Mixed`. Include that case
when matching semantic values exhaustively. The desktop accessibility
bridge publishes AccessKit's mixed toggle state.

### Drive an app without a window

The testing harness takes ordinary application state and a view function.
Its clock and clipboard are local to the test. `click` and `tap` send real
pointer or touch events to the center of the visible portion of a control.
They fail if another control would receive the gesture. `activate`, `focus`,
`type_text`, `select_text`, `replace_text`, `scroll` and `set_value` use the
matched semantic instance. Selection offsets are UTF-8 bytes on grapheme
boundaries. Typing replaces the selected range.

```rust
use zest::{prelude::*, widgets::testing::{Harness, Query}};

#[derive(Default)]
struct Form { name: TextBuffer, saved: String }

impl Form {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.text_edit(&mut self.name, "Name");
        if ui.button("Save").clicked() {
            self.saved = self.name.text().into();
        }
    }
}
let mut app = Harness::new(
    Context::new(), FrameInput::new(360., 240.), Form::default(), Form::ui,
)?;
app.find(Query::new().named("Name"))?.replace_text("Tina")?;
app.find(Query::new().named("Name"))?.select_text(zest::text::Selection::new(0, 1))?;
app.find(Query::new().named("Name"))?.type_text("L")?;
app.find_visible(Query::new().named("Save"))?.tap()?;
assert_eq!(app.state.saved, "Lina");
# Ok::<(), zest::widgets::testing::TestError>(())
```

Actions follow immediate repaints up to a bounded limit. `advance` controls
elapsed time, `resize` changes the viewport and DPI, and `step` processes
one recorded batch of events in exactly one frame. Use `frame` to inspect
the last layout and display list. `find` requires a unique match, and
`find_visible` applies conservative rectangular bounds first. Pointer clicks
and taps also check rounded corners at the actual point of contact.
See the [journal scenarios](../demos/adaptive/src/tests.rs).

## Embed in a wgpu application

[Glyph masks](#glyph-masks) · [Text atlas](#text-atlas) · [Memory pressure](#memory-pressure)

Use the re-exported `zest::gpu::wgpu` types. Create one `FrameRenderer` per
device integration and one `Context` per view. For standalone captures build
the bridge with `Renderer::headless(Default::default())?` instead.

```rust
use zest::{gpu::{FrameRenderer, Renderer, RenderError, wgpu}, prelude::*};

fn attach(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    format: wgpu::TextureFormat,
) -> Result<(Context, FrameRenderer), RenderError> {
    let mut ctx = Context::new();
    ctx.theme.colors.background = Color::TRANSPARENT;
    let gpu = Renderer::from_device(device, queue, format)?;
    Ok((ctx, FrameRenderer::new(gpu)))
}

fn overlay(
    renderer: &mut FrameRenderer,
    frame: &Frame,
    pass: &mut wgpu::RenderPass<'_>,
) -> Result<(), RenderError> {
    let bundle = renderer.bundle(frame)?;
    pass.execute_bundles([&bundle]);
    Ok(())
}
```

Use a pass with one matching color target and no depth/stencil attachment.
`from_device` expects one sample. For 4× MSAA use
`Renderer::from_device_with_samples(device, queue, format, 4)` and resolve
in the host pass. Draw the host content first or load an existing attachment. Executing
a bundle resets pass bindings. Set them again before subsequent host draws.
An unchanged bundle can be replayed. Register live same-device textures via
`renderer.register_texture` and `Image::from_texture`. See the
[GPU composition test](../demos/gallery/src/gpu_checks.rs).

Direct image draws sample textures on every replay. `bundle` resolves layers
and backdrop blur when recording, submitting those extra passes immediately.
For a live camera, video frame or other host texture inside a layer, use
`prepare_bundle` once and call `encode` before opening the host pass each
frame. The host can generate the input in the very same command encoder.

```rust
use zest::gpu::{PreparedBundle, wgpu};

fn draw(
    ui: &PreparedBundle,
    encoder: &mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
) {
    let bundle = ui.encode(encoder);
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })],
        ..Default::default()
    });
    pass.execute_bundles([bundle]);
}
```

This example uses a single-sample target. Reuse the prepared bundle while
its layout, drawing commands and texture identities stay the same. Finish
encoding a frame's output before refreshing that bundle's intermediates.

A host supplies logical pointer coordinates and an increasing clock in
`FrameInput`. Route `Event` values through `ctx.handle_event`. Rebuild when it
returns true, before the next geometry-dependent event. Set the clipboard,
cursor and IME candidate area from `Frame`. Use `frame.repaint_after` for
the next timer and `ctx.set_repaint_callback` to wake the host from a worker.
The renderer queues image writes during preparation. The host submits its
own command encoder, presents and polls its device. Recreate the integration
and register GPU-owned images again after replacing a device.

### Glyph masks

Text pixels have three levels of reuse. The CPU rasterizer remembers glyph
masks across labels. Each paragraph keeps its visible bitmap tiles. The GPU
packs small text bitmaps into an atlas. Changing a label can reuse individual
glyph masks even when the paragraph has to be shaped and painted again.

`Context::glyph_cache_stats()` reports hits, misses, bytes, entries and the
effective CPU budget. `set_glyph_cache_budget(bytes)` on a `Context` or
`Rasterizer` changes the limit and clears the cache when the limit changes.
The default is 1 MiB shared by two generations of at most 2048 entries each.
Oversize entries bypass the cache. A zero budget disables it. The byte count
includes mask storage and variation coordinates. Fonts, hash table overhead,
layout, temporary rasterization buffers and frame bitmaps have separate costs.
The [frame benchmark](performance.md) compares both modes.

### Text atlas

`FrameRenderer::new` reserves a budget of four 512 × 512 RGBA pages, allocated
on demand. `FrameRenderer::with_text_atlas_budget(gpu, bytes)` rounds down to
whole 1 MiB pages. Pass zero to disable packing. Labels up to 512 × 128 pixels
can share a page. Large tiles, overflow and regular images use standalone
textures. The budget limits active atlas pages only. Call `text_atlas_stats()`
to check entries, live bytes, allocated bytes and the effective budget.

Slots are append-only. A relayout or eviction can replace a fragmented page
while a recorded bundle still references its original pixels. A bundle keeps
those resources alive until the host releases it. Textures registered explicitly
remain live views of the host's content. Keep them valid for as long as any
bundle uses them.

### Memory pressure

The window host responds to
[winit memory warnings](https://docs.rs/winit/latest/winit/application/trait.ApplicationHandler.html#method.memory_warning)
by dropping its last frame and trimming CPU and GPU caches. Input and timers
continue to work. The next redraw rebuilds the visible pixels.

In an embedded application, release unused `Frame`s and render bundles, then
call `ctx.trim_memory()` and `renderer.trim_memory()?` on the `FrameRenderer`.
The context retains fonts, shaping, layout, focus, selection, preedit and
scroll offsets. The renderer drops automatically uploaded images, atlas pages,
the intermediate MSAA target and reusable draw buffers. It releases idle upload
storage without waiting for the GPU. It leaves host polling and application
textures alone. A retained snapshot or bundle remains valid and can keep
its own resources alive.

## Grid and styled controls

Flexbox panels and CSS Grid panels can be nested. Supply static slices of
`Track::Px`, `Track::Percent` (a fraction), `Track::Fr` or `Track::Auto`.
Grid lines start at 1. Zero means automatic placement. A span counts tracks.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
ctx.frame(FrameInput::new(680., 400.), |ui| {
    let grid = Panel::grid(&[Track::Px(180.), Track::Fr(1.)],
                           &[Track::Auto, Track::Auto]).gap(12.);
    ui.panel(grid, |ui| {
        ui.panel(Panel::column().cell(1, 1).span(2, 1), |ui| {
            ui.heading("Document");
        });
        ui.label("Actions");
        let save = Button::new("Save").primary()
            .bg(Color::rgb(0x0067c0)).rounded(12.).padding(16.)
            .shadow(Shadow::medium()).transition(150);
        if ui.add(save).clicked() {
            ui.request_repaint();
        }
    });
})?;
# Ok::<(), UiError>(())
```

`transition` accepts milliseconds and honors a theme with motion disabled.
[Component defaults](themes.md) also apply to the standard button helpers.

### Size limits and margins

Panel dimensions include padding. A margin sits outside the panel, so clicks
in that space miss the control. Adjacent margins add to the parent's gap.
Use `margin` for all sides, `margin_xy` for symmetric spacing or `margins`
with individual `Edges`. Trailing margins contribute to the scroll range.
All values must be finite and nonnegative.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
ctx.frame(FrameInput::new(880., 480.), |ui| {
    ui.panel(Panel::row().align(Align::Start).gap(12.), |ui| {
        let pane = Panel::column().width(0.).padding(12.).margin_xy(4., 8.);
        ui.panel(pane.grow().min_width(160.).max_width(240.), |ui| {
            ui.heading("Sources");
        });
        ui.panel(pane.grow_by(2.).min_height(80.).max_height(300.).scroll(), |ui| {
            ui.label("Readings");
        });
    });
})?;
# Ok::<(), UiError>(())
```

`grow_by` shares spare space by weight. The minimum size wins if a maximum
on that axis is smaller. At the lower level, `Style::max_width` and
`Style::max_height` also accept `Length::Percent` and default to `Length::Auto`.
Use `..Style::default()` in struct literals to inherit new optional settings.
The [dashboard example](../examples/dashboard.rs) combines a capped flex
column with a grid that changes track count as the window narrows.

## Panels, images and effects

Use `Panel::gradient(top, bottom)` for a vertical fill. A glass panel samples
earlier content in the same render target, then applies a translucent tint.
Draw the content behind it first. Blur introduces extra work on the GPU.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
ctx.frame(FrameInput::new(560., 300.), |ui| {
    let colors = ui.theme().colors;
    ui.panel(Panel::column().height(200.).padding(32.)
        .gradient(colors.accent, colors.raised), |ui| {
        ui.panel(Panel::row().radius(10.).padding(12.)
            .glass(9., colors.surface.alpha(160)).rotate(-0.04).scale(0.95), |ui| {
            ui.label("Rotated content");
        });
    });
})?;
# Ok::<(), UiError>(())
```

Transforms preserve the original layout footprint. Angles are in radians.
The layout snapshot accounts for nested transforms during picking and
clipping. Use `ui.transformed(widget, affine)` for a single widget.

With the optional `images` feature, decode PNG, JPEG, WebP or a UTF-8 SVG
with `ImageData::decode(bytes)`. `ImageData::load(path)` reads a file.
Use `ImageData::from_svg(bytes, scale)` to rasterize at a chosen resolution.
External file references are disabled. The maximum side is 16,384 pixels
and the total output is limited to 33,554,432 pixels. Keep the result
outside the UI closure so it can reuse a texture across frames.

See [developer tools](devtools.md) for custom WESL materials and profiling.

## Window chrome and desktop services

Leave `WindowOptions::decorations` enabled for the platform frame.
`caption_colors` accepts a background and foreground on Windows.
For a custom title bar, set `options.decorations = false` and call
`ui.title_bar("Document")` in a full-width panel. Drag the title to move
the window, double-click it to toggle maximization, or right-click it on
Windows to open the system menu. On Windows and Linux drag the edges or
corners of an undecorated window to resize it. The caption buttons have
accessible names.

The optional `shell` feature exposes `zest::desktop::shell`. Create
`shell::menu_channel(ctx.repaint_signal())` once before handling menus.
On the event-loop thread, call `shell::tray(tooltip, &image, &items)` with
unique string ID and label pairs. Keep the returned handle alive. Drain
`receiver.try_iter()` in the view and dispatch by `event.id()`.
`shell::menu` also exposes a standalone native menu. Availability depends
on the host desktop. `shell::notify(title, body)` requests a notification.
The OS controls permission and delivery. See the [Studio example](../demos/gallery/examples/studio.rs).
