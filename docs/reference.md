# Zest Rust API and Cargo feature reference

[Zest](../README.md) · [Documentation](index.md) · **English** · [Русский](ru/reference.md) · [简体中文](zh-CN/reference.md) · [Español](es/reference.md) · [日本語](ja/reference.md) · [Português (Brasil)](pt-BR/reference.md)

[Getting started](#start-an-app) · [Features](#choose-a-feature-set) · [Checks](#more-examples-and-checks) · [Demos](demos.md) · [Back to Zest](../README.md)

[Layout](#retained-flexbox-layout) · [Semantics](#semantic-inspection) · [Renderer](#wgpu-renderer-and-wesl-shaders) · [Paint](#display-lists-and-clipping) · [Images](#image-resources) · [Editing](#unicode-editing-model) · [Text](#paragraph-shaping-and-rasterization) · [Scene](#scene-updates)

## Start an app

[Upgrading from 0.2](#upgrading-from-02) · [Upgrading from 0.1](#upgrading-from-01)

Use the [published library](https://crates.io/crates/zest-ui) with Rust 1.95 or newer.

```toml
[dependencies]
zest = { package = "zest-ui", version = "0.3.0", features = ["desktop"] }
```

To work against a local checkout, use this dependency instead.

```toml
[dependencies]
zest = { path = "../zest", features = ["desktop"] }
```

```rust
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

[Read the widget guide](widgets.md) for stable keys, custom widgets,
layout, input, themes, images, background tasks, virtualization, headless tests
and rendering into an existing `wgpu::RenderPass`. See the
[editor guide](extras.md) for commands, history, tables, trees and docking.
The [vector drawing guide](paths.md) covers Bézier paths, canvas
transforms, gradients, clipping and multisampling.
See the [frame benchmarks and GPU checks](performance.md) to measure
redraw, editing, animation, scrolling and the cost of text rendering.
The [gallery sources](../demos/gallery/src) use the public API throughout.

### Upgrading from 0.2

The widget entry points `menu_button` and `context_menu` still accept flat
menus. To add levels, pass [nested commands](widgets.md#nested-menus).
Handle `SemanticRole::MenuBar` when matching roles exhaustively. A menu
item can report `SemanticValue::Expanded` for a branch or
`SemanticValue::Checked` for a check mark.

Custom renderers need to handle three new [display list commands](#display-lists-and-clipping)
for multi-stop gradients and isolated layers. That section also lists the
new paint errors and frame statistics. For changing host textures inside
a layer, [prepare the passes](paths.md#isolated-layers) before opening
the application render pass.

### Upgrading from 0.1

Update the dependency to `0.3.0` and keep the `zest` import. If you construct
`WindowOptions` with a struct literal, use `..WindowOptions::new("My app")`
to fill in the new `native_theme`, `decorations` and `caption_colors` fields.
Call [`with_native_theme(true)`](themes.md#platform-appearance) to follow the
system appearance. Exhaustive matches on `gpu::Backend` now need a
`WebGpu` arm.

## Choose a feature set

[Choosing a menu API](#choosing-a-menu-api)

| Facade features | Included |
| --- | --- |
| Default | ECS scene, events, semantic queries, typed geometry, resources and paint commands |
| `text` | Unicode buffer, selection, IME and bounded undo/redo |
| `text-raster` | Text plus explicit fonts, shaping, navigation and CPU bitmaps |
| `layout` | Retained Flexbox and CSS Grid, clipping, scrolling and transformed hit testing |
| `layout-text` | Layout measurement using shaped text |
| `widgets` | Immediate UI, built-in controls, Noto fonts, owned CPU frames and the [F12 inspector](devtools.md) |
| `paths` | Optional reusable Bézier fills and strokes for the painter |
| `theme-files` | Widgets, versioned JSON themes, file observation and a visual theme editor |
| `images` | PNG, JPEG, WebP and SVG decoding for widgets |
| `shaders` | WESL materials rendered to a widget texture |
| `gpu` | Native `wgpu` renderer, WESL shaders, textures and readback |
| `widgets,gpu` | `FrameRenderer` for offscreen rendering and GPU embedding |
| `desktop` | Widgets, GPU bridge, winit windows, keyboard, pointer, touch, clipboard and IME |
| `shell` | Desktop plus native menus, tray icons and notifications |
| `dialogs` | Extras plus desktop file and directory pickers |
| `android` | Widgets, GPU bridge and [NativeActivity integration](android.md) on Android |
| `ios` | Widgets, GPU bridge and experimental [UIKit integration](ios.md) on iOS |
| `accessibility` | Desktop plus an [AccessKit bridge](accessibility.md) for each window |
| `extras` | Widgets, command palette, undo history, editable grids, calendar, rich text, plots, toasts, trees, split panes and docking |
| `desktop,extras` | Desktop runner with the editor extensions used by Material Lab |
| `immediate` | Embedded windows in a custom winit loop and wgpu pass (published package) |
| `web` | Browser DOM and keyed list adapter for WebAssembly (published package) |

For Android builds, enable `android` to include the native host and its
Java bridge. A project targeting both desktop and Android can enable
`desktop,android` together.

The published package also includes the workspace's `zest-immediate` and
`zest-web` crates as `zest::immediate` and `zest::web`. Enable the `immediate`
and `web` features respectively. With `widgets`, the prelude exports both
the `Inspect` trait and the matching derive macro.

`zest::prelude::Ui` is the widget builder. `zest::Ui` is the lower-level
explicit-key scene builder used by `Scene::update`. The default build has no
window, renderer, text or layout dependency. High-level API names may still
change during development.

### Choosing a menu API

For widgets, build one tree with `MenuItem::submenu` and use
[`ui.menu_bar` or `ui.vertical_menu`](widgets.md#nested-menus). The
same tree can be passed to a button or attached as a context menu.

For embedded windows, use nested callbacks. The local workspace crate is
`zest_immediate`. In the combined package with feature `immediate`, import
`zest::immediate::Ui`. The menu bar wraps to fit its window. Vertical
groups and submenus open sideways. When another column would cover
an earlier one, the submenu opens in place. Its back row stays visible
as the commands scroll.

```rust
use zest_immediate::Ui;

// Call inside the application's window on every frame.
fn menus(ui: &Ui, grid: &mut bool) -> bool {
    let mut export_png = false;
    ui.menu_bar(|| {
        ui.menu("File", || {
            ui.menu("Export", || {
                export_png = ui.menu_item("PNG");
            });
        });
    });
    ui.vertical_menu(|| {
        ui.menu("View", || {
            ui.menu_item_toggle_no_shortcut("Grid", grid, true);
        });
    });
    export_png
}
```

Press F10 to focus the first visible bar heading. Use the arrow keys to
navigate and Enter or Space to select. Escape closes the deepest popup.
Custom event loops can feed `Io::add_key_event`, `Io::add_mouse_pos_event`
and `Io::add_mouse_button_event` before `Context::frame`. Hosts already using
`WinitPlatform` should forward each event only once. A custom editor can
call `Io::request_text_input` each frame while focused so menu navigation
leaves its keys alone. `Io::has_keyboard_input` also reports repeats and
committed text from an input method.

## More examples and checks

```sh
cargo run -p zest-headless
cargo run -p zest-text-demo
cargo run -p zest-layout-demo
cargo run -p zest-layout-text-demo
cargo run -p zest-quad -- --layout
cargo run -p zest-quad -- --smoke
cargo test --workspace --all-features --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
```

The [publishing guide](publishing.md) covers exporting and testing both
crates.io packages from a Git commit.

The rest of this reference describes the independently usable
[layout](#retained-flexbox-layout), [semantics](#semantic-inspection),
[renderer](#wgpu-renderer-and-wesl-shaders), [paint](#display-lists-and-clipping),
[images](#image-resources), [editing](#unicode-editing-model),
[text rasterization](#paragraph-shaping-and-rasterization) and
[scene](#scene-updates) APIs. The `zest-quad` examples implement their own
low-level bindings and exercise the individual subsystems.

## Retained Flexbox layout

[Sizing and layout snapshots](#sizing-and-layout-snapshots) · [Compare layout snapshots](#compare-layout-snapshots) · [Hit testing and semantic views](#hit-testing-and-semantic-views) · [Reveal a semantic target](#reveal-a-semantic-target) · [Clipping and scroll offsets](#clipping-and-scroll-offsets) · [Plan a scroll or reveal](#plan-a-scroll-or-reveal) · [Text measurement](#text-measurement) · [Keyboard and pointer controls in the layout demo](#keyboard-and-pointer-controls-in-the-layout-demo) · [Activation and event routing](#activation-and-event-routing) · [Deferred commands and paint invalidation](#deferred-commands-and-paint-invalidation) · [Enabled state, focus and modal scopes](#enabled-state-focus-and-modal-scopes)

Flexbox is the default. Set `Style::grid` to `Some(Grid { columns, rows })`
for explicit tracks and use `Style::cell` for placement and spans. Both
layout modes use the same text measurement, scroll, transform and hit-test
code. See the [widget examples](widgets.md#grid-and-styled-controls).

Enable `zest`'s `layout` feature to use `zest::layout`, or depend directly on
`zest-layout`. It keeps a private [Taffy 0.15.1](https://docs.rs/taffy/0.15.1/taffy/)
tree keyed by the scene's `WidgetId`; Taffy/ECS node IDs stay private. The default
facade does not include this dependency. Layout needs no fonts, window or GPU.

```rust
use zest::{Scene, geometry::Size, layout::{LayoutTree, Length, Style}};

let mut scene = Scene::default();
let mut save = None;
scene.update(|ui| save = Some(ui.button("save", "Save"))).unwrap();
let mut layout = LayoutTree::default();
layout.sync(&scene, |_| Style {
    width: Length::Px(100.0),
    height: Length::Px(24.0),
    ..Default::default()
}).unwrap();
let frame = layout.compute(Size::new(400.0, 200.0)).unwrap();
let bounds = frame.snapshot.bounds(&save.unwrap()).unwrap();
assert_eq!(bounds.size.width, 100.0);
```

### Sizing and layout snapshots

`Style` supports wrapping rows and columns, auto/pixel/percentage dimensions
(0.5 means 50%), minimum sizes, padding, gap, flex grow/shrink and cross/main-axis
alignment. Minimum sizes default to zero. Leaves use the caller's
`intrinsic_size` for auto content dimensions; nonempty containers measure their
children. Supply new intrinsic metrics when text, fonts or other content change.
The optional text adapter below adds font-based, width-dependent measurement.
Scene roots sit inside a private viewport-sized, stretched vertical column.

`sync` walks the complete scene and evaluates the style callback before changing
any layout node. Invalid styles and callback panics leave the accepted tree and
snapshot intact. It updates only changed styles and child lists, retains nodes
through keyed reorders, and removes omitted nodes. Partial `Scene::update_children`
updates are reflected by the next complete layout sync. Hover/focus and label
changes do not invalidate layout unless the supplied style/metrics also change.

`compute` returns absolute, unrounded `Rect<Logical>` bounds in parent-before-child
declaration order. Taffy's calculations use f32 logical pixels; DPI conversion
belongs to painting/platform code. Zero-sized viewports are supported. Invalid
dimensions are rejected, and nonfinite coordinates or negative computed sizes are never
published.

Existing snapshot clones remain immutable after edits or failures.
`snapshot()` returns None while accepted layout inputs await computation.
Unchanged inputs reuse the same snapshot without calling Taffy; other updates
reuse Taffy's retained caches where constraints permit. `SyncStats` counts changed
nodes/child lists, and `ComputeStats` reports engine execution and intrinsic
measurement calls, rather than total node visits.

### Compare layout snapshots

`new.changes_since(&old)` compares computed snapshots without changing the scene,
layout engine or either snapshot. `LayoutChanges` lists `added` and `changed` IDs
in new declaration order, and `removed` IDs in old order. Retained-node comparison
includes projected/unscrolled bounds, effective clips, scroll metrics, parent and
clip-children policy, including invisible nodes. `order_changed` compares the full
declaration sequence, so additions/removals also set it; `viewport_changed` can be
true even for an empty layout. `is_empty()` checks all lists and flags.

Shared snapshots compare empty immediately. Otherwise the comparison walks both
snapshots using existing identity indexes; independently computed equal geometry
also compares empty. Style inputs, text/appearance and entity generations are
outside this comparison. A recreated key with identical layout can compare equal;
combine layout changes with scene paint invalidation to cover that case. Old/new
bounds remain available on their respective snapshots for repaint decisions.

This API does not calculate damage rectangles, run layout, mark scene flags or
schedule frames. The layout preview marks added/changed nodes for paint, and its
root on viewport/sequence/removal changes, then redraws the whole frame. Geometry
changes therefore invalidate paint without a scene declaration update; unchanged
geometry keeps paint clean. Text/image caches stay reusable for clip/scroll changes.

The headless `zest-layout-demo` checks reorder identity, focus/hover, fractional
bounds, snapshot/cache reuse and explicit conversion of layout bounds into quads.
Use `Style::wrap` for flex wrapping and `Style::absolute` for an out-of-flow logical position. The high-level builder exposes both on `Panel`.

### Hit testing and semantic views

`LayoutSnapshot::hit_test(point, |id| accepts(id))` finds the last accepted box in
snapshot declaration order. Paint in that order to use the same layering. It
clips hits to the viewport, uses logical coordinates with half-open rectangle
edges, ignores empty boxes and rejects nonfinite/out-of-viewport points. The
predicate lets the caller exclude containers, disabled or noninteractive nodes.
Use freshly computed geometry before positional input; old snapshots remain
immutable and cannot detect scene edits on their own. Hit testing includes all
ancestor masks and the node's own clip radius. A custom canvas transform still
needs its own inverse for picking objects within the canvas.

`layout.semantic_view(&semantic_snapshot)` creates an immutable `SemanticView`
in `zest::layout`, joining published observations by `WidgetId`. Clones retain the
same layout/semantic data. `nodes()` follows semantic declaration order; `node(id)`,
`find(query)` and `find_all(query)` expose a `SemanticViewNode` with its semantic
node and optional `&LayoutBox`. Missing geometry stays distinguishable from a known
box outside the viewport or ancestor clip. Projected/unscrolled bounds, clips and
scroll metrics remain available through that geometry.

`visible_bounds()` and `is_visible()` use positive logical border area after
viewport/ancestor clipping. `find_visible(query)` applies this filter before requiring
a unique match; `find_visible_target` binds that match's observed semantic generation.
Missing/empty/fully clipped geometry is excluded, while disabled/modal-blocked nodes
remain unless the semantic query filters them.

Use `input_allowed(true)` for an
input policy. `hit_test(point, |node| accepts(node))` shares layout's reverse painter
order and half-open clips, supplying semantic nodes to the predicate and skipping
layout-only nodes. Rectangular visibility does not test occlusion or minimum
physical-pixel extent; custom overlays/transforms remain application concerns.

Pair compatible, current snapshots from the same synchronized scene before input.
Joining does not certify provenance or layout/style freshness. Target generations
come from the semantic observation, so reusing identical layout never upgrades an
old semantic binding to a recreated node. Current scene checks, window ownership
and visibility policy still apply when acting. Constructing/querying a view runs no
layout, shaping, uploads or state mutation; the default layout feature stays font/GPU
independent. Headless and GPU smoke compare semantic hits/visible targets with scene
input and rendered pixels across clipping and scrolling.

### Reveal a semantic target

`SemanticView::reveal_target(&target)` binds nearest-edge reveal advice to the
observed target and each changed scroll-owner instance. `SemanticRevealPlan`
exposes the target, source layout, predicted visible bounds and inner-to-outer
`SemanticScrollAdjustment`s with absolute, clamped offsets. Missing geometry,
unreachable/empty bounds, missing semantic owners or a mismatched target binding
return None. Planning remains available for disabled or modal-blocked observations.

Before applying offsets, call `plan.can_apply(&scene, &current_layout)` with freshly
synchronized geometry. It requires the exact source layout snapshot and live,
currently input-eligible target and changed owners. Recreated/foreign instances,
new layout snapshots (including independently computed equal geometry), disabled
targets and owners outside the active modal scope fail this check. An empty plan
does not require input access to unchanged outer owners. The guard cannot certify
that callers synchronized styles or paired compatible snapshots.

The caller applies all accepted offsets to styles, recomputes layout and checks
current visibility and target eligibility before focusing or dispatching an action.
After a nonempty plan changes geometry, obtain a fresh plan before reuse. Planning
and validation themselves do not scroll or focus anything. The preview's semantic
helper reveals hidden targets through this path, then uses its shared activation
route with current physical-pixel/window checks. Already visible targets retain
their scroll position. Unit and GPU checks cover modal owner limits, stale bindings,
nearest-edge scrolling and rendered selection without reshaping or uploading text.

### Clipping and scroll offsets

`Style::clip_children` (default false) intersects descendants' clips with that
node's border bounds, in logical coordinates. It affects both axes and propagates
through nonclipping descendants. A nonclipping parent permits overflow; an empty
clipping parent hides its descendants. Every `LayoutBox::clip` includes the
viewport and all clipping ancestors. It does not clip the node's own paint to its
own bounds.

Clipping alone leaves `bounds` unchanged, while
`LayoutSnapshot::visible_bounds(id)` (also on `LayoutBox`) returns their visible
rectangular intersection, or None for empty/fully clipped/unknown nodes.

Set `Style::clip_radius` to round the clipping area. The maximum radius is
half the shorter side of the original box. `visible_bounds` stays conservative
in rounded corners. Use `LayoutBox::contains` for point tests.

Paint each node through the same effective clip used by hit testing:

```rust
use zest::paint::Quad;

for node in snapshot.boxes() {
    painter.with_clips(node.clip, node.ancestor_clips(), |painter| {
        painter.quad(Quad { bounds: node.bounds, color: [0.1, 0.4, 0.8, 1.0] })
    })?;
}
```

Changes to clipping, scrolling or transforms alone create a new immutable snapshot
without rerunning Taffy or text measurement (`ComputeStats::performed == false`).
Changing which nodes clip their children recalculates the scroll ranges.
Offsets, corner radii and paint transforms reuse them. Unchanged settings reuse
the same snapshot. Geometry/style changes still use the normal layout caches.
Old snapshots retain their original clips and positions. Paint a container's
own background with its chosen radius. Paint overlays such as its scrollbars
with `&node.rounded_clips` to include the container's own mask.

`Style::scroll_offset: Point<Logical>` requests a nonnegative, finite content
offset for a clipping container. Its descendants move by the negative offset;
the container's own border and clip stay fixed. Both axes are supported. Offsets
are inert when `clip_children` is false. `LayoutSnapshot::scroll(id)` (also the
`LayoutBox::scroll` field) returns `ScrollMetrics { offset, max_offset }` with the
applied, clamped position and maximum allowed position. Oversized finite requests
are safe; invalid requests reject the whole sync before mutation.

Ranges include positive descendant overflow, trailing margins and padding.
Overflow passes through nonclipping descendants. A clipping child's own margins
count, while its internal overflow stops at its border. Nested
scrollers calculate independent ranges from unscrolled layout. Resizing/content
changes recompute those ranges and reclamp requested positions. Empty containers
have no range. Negative overflow before the origin is inaccessible.
The widget layer routes wheel input and touch pans through these ranges.
Wrap text in a container to scroll it; a leaf's own bitmap is not scroll content.

`LayoutBox::layout_bounds` retains absolute unscrolled geometry; `bounds` contains
the projected position after all ancestor scrolling. Paint, clips, visible bounds
and hit testing use that same projection. Sizes/text measurement stay unchanged.
The core scene remains geometry-independent: update eligibility/cancel gestures
from current snapshots when scrolling or restoring focus.

### Plan a scroll or reveal

`LayoutSnapshot::reveal_plan(id)` computes a read-only `RevealPlan` with absolute
`ScrollAdjustment { widget, offset }` values for changed ancestors, ordered from
innermost to outermost. Apply them to those nodes' styles and sync/compute again.
`visible_bounds` predicts the visible portion after all changes, including the
viewport. Small targets use the nearest edge that fits them; oversized targets
fill their scrollport and stay still when they already span it.

An inner clip
passes only its visible portion outward, avoiding unnecessary outer movement.
Visible targets can return an empty list. Unknown, empty or completely
unreachable targets return None. Planning does not mutate the scene/snapshot,
run Taffy or measure text. Use fresh snapshots and check scene eligibility;
plans carry no entity-generation or input/modal authorization.

`LayoutSnapshot::scroll_plan(target, delta, boundary)` routes a signed logical
offset delta through a target and its clipping ancestors. Positive components
increase offsets; negate normalized wheel content movement before calling it.
Each scrollport consumes only the available movement, passing the remainder
outward independently on each axis. `ScrollPlan::adjustments` contains absolute
`ScrollAdjustment` offsets, inner-first; apply them to styles and sync/compute.
`remaining` holds movement unused by the chain. Nonclipping nodes pass it through;
starting at a container includes that container, and sibling branches are skipped.

The optional boundary is an inclusive ancestor/target where routing stops, such
as the active modal root. Unknown/unrelated boundaries and nonfinite deltas reject
the plan without mutation. Zero requests and exhausted chains return an empty
adjustment list. Planning uses a fresh immutable snapshot, does no layout/text
measurement, and carries no scene eligibility or entity-generation checks.
Choose the start with current hit testing and scene permissions before applying
it. Applications may discard remaining movement or forward it to another owner.
Discard the remainder when the boundary is intended to contain input, such as a modal.

`ScrollbarGeometry::new(track, Axis::{Row, Column}, viewport_extent, metrics,
min_thumb)` provides shared logical track/thumb geometry for custom painting and
input. Row is horizontal; Column is vertical. It hides empty/invalid tracks and
zero overflow, clamps finite oversized offsets and bounds the minimum thumb to
the track. Proportional size and drag mapping avoid overflowing large finite
metrics.

`hit_test` uses half-open edges; `grab_offset` records where the thumb was
pressed so dragging does not jump. `drag_offset` clamps captured pointers outside
the track; `page_offset` moves one viewport before/after the thumb. A tiny track
with no thumb travel retains its offset without division. The helper owns no
scene widget or capture state; callers cancel drags when geometry/ranges change.

### Text measurement

Enable the facade's `layout-text` feature (or `zest-layout/text`) to connect
shaped text to Flexbox leaves. Create `TextContent::new(raster.shape(text,
families, ShapeOptions { font_size, scale })?)`, then call
`layout.sync_with_text(&scene, |id| (style, optional_text_content))`. Nonempty
containers cannot contain measured text. `Style::intrinsic_size` remains the
fallback for leaves without text; ordinary `sync` clears measured text content.

Text measurement receives Taffy's known content dimensions and available width,
after padding. It uses real line breaking for min/max-content requests and
reflows for definite widths, including zero. Known dimensions remain fixed.
The same shaping is reused as a viewport narrows or expands, so paragraph height
and following siblings adapt without rasterizing glyphs.

Cloning `TextContent`
preserves its identity and retained measurement caches. Shape a replacement
after text, font/fallback, font size or DPI changes; its new identity invalidates
the node and dependent sizes. Color changes need no new shape. A measurement
failure publishes no snapshot and clears placeholder measurement caches before
retry. `SyncStats::content_changed` counts replacements separately from styles.

`zest-layout-text-demo` embeds the existing licensed demo fonts and checks
Unicode/RTL wrapping, padding, sibling movement, content replacement and cache
reuse. The CI workflow includes it. The plain `layout` feature stays free of
font/shaping dependencies. The `widgets` feature adds automatic text paint and caches shapes and visible bitmaps independently.

### Keyboard and pointer controls in the layout demo

`cargo run -p zest-quad -- --layout` opens a responsive text preview. Resizing
reflows its labels and moves the following marker using scene layout bounds.
It renders from the same shaped text used for measurement, retaining one
paragraph/image per label. Unchanged widths, tint and position changes reuse
those images; width/content/DPI changes rebuild them and retire old textures.
GPU restoration can reupload the retained CPU paragraph without reshaping.
The preview clips to the viewport, limits the readable column width, omits text
when its content width is below one physical pixel and handles empty viewports.

Hover highlights a label/marker; pressing the primary mouse button focuses it.
Releasing over the same node toggles selection (green underline/marker). Moving
away disarms the press without transferring capture; moving back re-arms it.
Blank-space presses clear focus. Tab/Shift+Tab cycles eligible interactive nodes
in declaration order, revealing hidden targets through the column's scrollport.
Disabled/modal-blocked nodes and unreachable clips are skipped. Enter/Space toggles selection on release; repeats and
synthetic keys cannot activate nodes. Unsupported modifiers cancel a pending press.

**F2** toggles the body label's enabled state. Disabled labels are dimmed, reject
pointer/keyboard activation and are skipped by Tab; selection stays retained.
Re-enabling re-hits a stationary pointer without restoring the old focus/press.

**F3** restricts input to the body label and marks its top edge in amber. Other nodes
are dimmed and reject clicks; Tab/Shift+Tab stays in the scope. Esc or F3 closes
it and restores the previous visible, available focus. F2 disabling the scoped
label also closes its scope. These shortcuts ignore synthetic/repeated events.

**F4** clips the column to its fixed 96.25-logical-pixel border height, or allows its
overflow again. Text and the marker keep the same layout bounds and textures.
Paint, pointer hits, Tab and restored focus use the same effective ancestor clip;
visible slivers narrower/shorter than one physical pixel are ineligible. Changing
clips cancels pending gestures and re-hits a stationary pointer before more input.

Keyboard traversal applies a reveal plan before checking the new focused node's
visibility. It works in both directions and when a modal retains the same focused
ID but needs a scroll adjustment. Repeated revelation of a spanning/visible
target leaves the snapshot unchanged. Mouse input still requires currently
visible bounds, including the minimum one-physical-pixel extent.

While F4 clipping is enabled, the wheel scrolls the column under the pointer.
Line deltas use 36 logical pixels; touchpad pixels are divided by window DPI.
Shift redirects vertical-only deltas horizontally; unsupported modifiers and
nonfinite deltas are ignored. Positions clamp at the ends; boundary no-ops reuse
the snapshot.

Wheel routing uses `scroll_plan` from the topmost input-eligible
box, including container padding or the scrollbar track. Modal scopes stop the
chain at their root, so a non-scrollable leaf modal cannot scroll an outside owner.
A disabled/unfocused column rejects it. Zero/nonfinite deltas are ignored without
cancelling an active scrollbar drag.

Scrolling re-hits a stationary pointer and
cancels gestures; fully hidden focus is cleared. Resizing reclamps the position;
turning F4 off resets it. Text paragraphs and GPU images stay reusable.

The clipped column also paints a vertical scrollbar in its right padding. Drag
the thumb to move content, or click the track to page once (no held-button repeat).
Thumb/track input takes precedence over scene hits and does not activate or focus
an underlying node. Capture continues outside the track until release; leaving
the window still depends on the platform delivering captured events.

Resize,
DPI, reconciliation, blur, occlusion, root disabling, modal entry, scrolling by
wheel or keyboard commands cancel a drag. An unchanged redraw keeps it active.
Esc cancels a scrollbar drag before closing a scope/window.

The overlay hides
without overflow, on disabled/tiny columns and while a modal scope is open.
This preview overlay is a geometry/input demonstration, not a scene scrollbar
widget or accessibility implementation. It changes quads without uploading text.

Targets that cannot reveal a one-physical-pixel visible area are skipped. Geometry is refreshed before
pointer/keyboard/wheel input, and resize re-hits a stationary pointer. DPI changes discard
stale pointer coordinates; focus remains on the keyed node while it is visible.
Focus loss clears hover/focus/modifiers and resets pending gestures. Geometry,
DPI, occlusion and Tab changes cancel a pending gesture without activating it.
Keyed reorder retains focus/selection; removal clears them. These changes update
scene flags and paint without invalidating layout, paragraphs or text images.
Repeated movement within one target requests no redraw.

**F6** lets the column intercept child activations and marks its top edge orange.
Clicks and Enter/Space still show press/focus feedback, but their selection action
is prevented. F6 restores normal activation. An F3 modal scope excludes the outer
column from its event route, so activation inside that scope still works.

**F7** lets the column move focus to the footer after an allowed child activation,
marking its bottom edge cyan. Selection still applies to the originally activated
node before focus changes. Prevented activations and modal routes that exclude the
column do not schedule this focus change. F7 restores normal focus behavior.

Text/IME editing remains in the default demo. Esc closes the layout window when
neither a modal scope nor a scrollbar drag is active.
The raster bitmap budgets still apply. Layout smoke uses controlled input replay
for state/highlight pixels and ignores live pointer/Tab input for deterministic
captures; native keyboard/window focus and outside-window release delivery still
need platform testing.

### Activation and event routing

`zest::input::ActivationState` provides the window-independent gesture controller
used by this preview. Keep one per scene/primary pointer, supply eligible hit
targets or focused nodes, and handle the returned `InputResult::activated` once.
`WidgetState::pressed()` shares the existing flags component and marks paint dirty
without changing ECS archetypes. Captures record scene identity and entity
generation, so a removed/recreated key cannot finish its predecessor's gesture.

Call `reconcile` after scene/focus changes, `cancel` after geometry/eligibility
changes, and `reset` when the window loses input ownership. Cancellation retains
held-input latches until release; reset forgets them. Reset with the owning scene
before dropping/switching controllers. Capture is logical: the window backend
must deliver releases outside its bounds; the controller does not grab the cursor.

`zest::event` adds typed, synchronous routing with no window, layout or GPU dependency.
`Scene::dispatch_event(target, &mut payload, handler)` delivers `EventContext` and
the mutable payload to the handler at each node: capture from the outermost
ancestor to the parent, target once, then bubble from parent to outermost ancestor.
`dispatch_focused_event` chooses the current focused node. Identity-only `push_id`
scopes are skipped. The active modal root is an inclusive boundary; handlers outside
it are not called. Unknown, disabled or modal-blocked targets return `None` without
calling handlers or changing the payload.

Return `EventControl::Continue`, `StopPropagation`, `PreventDefault` or `Consume`
(stop and prevent). Stopping propagation alone leaves the default action allowed,
even if capture stopped before target delivery. Prevention persists through later
handlers; `EventContext::default_prevented` reports earlier prevention.
`DispatchResult` reports visits, target delivery, propagation stopping and default
prevention. Apply the application/widget default only for `Some(result)` with
`!result.default_prevented`. The layout preview uses this path for both pointer
and keyboard selection actions.

Handlers may mutate application state and the typed payload while borrowing the
scene immutably. Record reconciliation/focus changes as intents and apply them
after dispatch. Nested dispatches have independent propagation/default state.
`EventContext::scene()` exposes the routed scene for read-only queries and command binding.
Each dispatch reads the current hierarchy; a recreated key addresses its new node.
Validate queued/stale input separately: `ActivationState` checks gesture generations,
and positional targeting requires current geometry. Routing does not automatically
activate, focus, capture input or invalidate paint.

`EventHandlers<E, S>::new(&scene)` stores typed callbacks for components, with one
callback per widget/phase. `set(&scene, id, phase, callback)` installs or replaces
that binding; callbacks receive `EventContext`, `&mut E` and `&mut S` for application
state. They can own captured data, require no Send/Sync bound, and must have a
`'static` capture lifetime. Pass transient application state through `S`.

`dispatch(&scene, target, &mut event, &mut state)` and `dispatch_focused` use the
same scene route and controls. Nodes without a callback continue; `visits` counts
route nodes/phases rather than callback invocations. The preview registers its
parent interceptor through this API; the headless demo registers a button action
that updates application state and prevents the default.

A registry belongs to its original scene. Bindings retain the exact entity
generation through keyed reorder/label changes; deleted/recreated nodes never
inherit old callbacks. Explicitly call `set` to bind the new node. Disabled and
modal-blocked nodes keep their bindings but reject delivery.

`prune(&scene)` drops
stale callbacks after reconciliation and returns the count removed; delivery skips
them even without pruning. `len` includes stale entries until removal.
`remove(id, phase)`, replacement and `clear` release owned captures. Foreign scenes
cannot bind or dispatch; pruning a foreign scene leaves the registry unchanged.

The registry is mutably borrowed during dispatch, so change bindings and apply
scene edits afterward. Independent registries can handle different event types;
recursive dispatch through the same registry is not supported.

### Deferred commands and paint invalidation

`zest::commands::SceneCommands::new(&scene)` collects scene edits for after event
dispatch. Queue `focus`, `set_enabled`, `push_modal` or `invalidate_paint` with the
scene and target ID; unknown/foreign targets return false without appending.
Bindings capture exact entity generations when queued. Keyed reorder/label changes
retain them; deleted/recreated nodes are skipped.

`clear_focus()` and `pop_modal()`
are scene-wide intents applied to the current focus/stack, without a saved target.
These methods only enqueue; use `apply(&mut scene)` to execute in insertion order.
Earlier commands can change later eligibility (enable then focus, push then pop).
Commands obey the existing focus, availability and modal rules at application time.

`apply` returns `Some(CommandStats { applied, skipped, changed })` and drains its
owner's queue. Accepted no-ops count as applied; stale/rejected commands count as
skipped. `changed` includes local availability changes even under disabled ancestors.
Applying to a foreign scene returns None and retains the entire queue. `len`,
`is_empty` and `clear` inspect/discard pending intents.

The queue is ordered, not
transactional, and does not rebuild declarations, run layout/hit testing or render.
After applying, reconcile input controllers and refresh geometry/eligibility before
the next dependent input. The demo applies its F7 bubble handler's focus intent
after dispatch and the original selection default, then refreshes input. Queueing
is independent of default prevention: handlers must explicitly choose whether
their intents should run when the event default was prevented.

`Scene::needs_paint()` reports pending appearance or structural changes in O(1).
`paint_invalidation()` returns a non-consuming `PaintInvalidation` snapshot:
`widgets` lists current dirty nodes in declaration preorder (including disabled or
modal-blocked nodes), while `structure_changed` records additions, removals and
reorders. Identity scopes are omitted. Removing the last root still produces
nonempty work through `structure_changed`, even though `widgets` is empty, so the
old frame can be cleared. This is a coarse signal; damage rectangles and automatic
display-list extraction are not implemented.

`take_paint_invalidation()` returns that work and clears only the paint flags and
structural signal. Focus, hover, pressed state and input ownership are preserved.
Later changes accumulate separately. When draining before rendering, retain the
returned work across failure or suspension and retry it. A full-frame renderer
can instead call `clear_paint_invalidation()` after a successful frame without
intervening scene edits. This clears the flags without allocating an ID list.
The Quad layout demo uses this path. Skipped, suspended, resize-required and
smoke clear-only frames retain work.

Changing application-owned visual state requires `invalidate_paint(id)` after
event dispatch. Repeated marks coalesce; unknown IDs return false and known nodes
may be marked regardless of input eligibility. The preview marks both previous and
new selection and its parent interception decoration. Invalidating/consuming paint
does not affect layout, paragraphs, GPU images or ECS archetypes. On stable trees,
clearing visits each dirty widget once. A structural edit discards the queue
and the next clear checks all live nodes. Requesting an ordered list for a
dirty scene traverses the hierarchy. Window exposure, external
style/layout changes, resizing and device recovery can require repaint independently
of clean scene flags. The caller still schedules redraws and chooses repaint bounds.

### Enabled state, focus and modal scopes

`Scene::set_enabled(id, enabled)` changes a retained local setting. Its effective
value, `WidgetState::enabled()`, includes disabled ancestors; an enabled child
cannot override a disabled container. `Scene::locally_enabled` reads the local
setting. New children inherit effective availability, including during partial
updates. Reorders and label changes retain local settings; deletion resets them.

Availability propagation walks only the affected subtree, marks changed appearance dirty, and
immediately clears hover/focus/pressed/capture flags. Re-enabling before another
input event cannot revive an old gesture. These flags share the existing ECS
component and do not affect layout or archetypes. `focus` and `set_hovered(true)`
reject disabled targets. Update the caller's hit targets after availability changes.

`Scene::focus_next(FocusDirection::{Forward, Backward}, predicate)` cycles enabled
focusable controls in declaration preorder and skips static or disabled subtrees.
The predicate supplies application eligibility, such as current viewport bounds.
An excluded old focus starts at the first/last candidate; no candidates clears
focus. It returns whether focus changed. The preview uses this shared traversal.

`Scene::push_modal(root)` and `pop_modal()` manage a stack of modal input scopes.
The innermost `modal_root()` and its descendants are the only input-eligible nodes;
`input_allowed(id)` also checks effective availability. Use it for hit testing.
Explicit focus, hover, activation and Tab traversal enforce the same boundary.
Scope roots may be containers or individual buttons. Nested roots must belong to
the current scope; invalid pushes and empty pops return false without mutation.

Opening preserves an eligible focus inside the scope, or selects its first enabled
button. An empty scope traps input with no focused widget. Closing restores the
saved focus only if its exact ECS generation remains available inside the outer
scope; otherwise focus stays empty.

Removing or disabling a scope root closes it
and every nested scope, restoring the invalidated outer scope's previous focus.
Re-enabling/recreating roots does not reopen them. Reorders retain live scopes.

Every successful scope transition revokes all in-flight gestures, including ones
inside the new scope, clears blocked hover, and marks the scene paint-dirty.
Text/layout caches, enabled settings and ECS archetypes remain unchanged. Call
`ActivationState::reconcile` after scope changes before querying cached capture.
This API manages input boundaries; applications paint overlays/portals, filter
visibility and handle outside clicks or window lifecycle. The preview retains
focus on outside clicks, keeps scopes across window blur, and clears clipped
restored focus using current geometry. `Ui::modal` in the widget layer supplies a centered, scrollable dialog and focus restoration.

## Semantic inspection

[Semantic changes and target lifetime](#semantic-changes-and-target-lifetime)

`Scene::semantic_snapshot()` copies the hierarchy, names, roles and interaction
state into an immutable `zest::semantics::SemanticSnapshot`. Clones share owned
data; old observations remain readable after reconciliation without borrowing the
scene. `nodes()` follows declaration preorder, `roots()` retains root order, and
`node(id)` looks up the same stable `WidgetId` used by layout/events. Identity-only
scopes are omitted.

`SemanticNode` exposes parent/children, semantic name, optional
description/test ID, role and optional typed value. Built-ins expose checked,
selected, expanded, numeric range and committed text values.
Names default to scene labels; containers initially have empty names.

State reports effective enabled, focused, hovered, pressed and
input-allowed values; the last includes the current modal boundary. Paint/capture
bookkeeping is excluded, and reading snapshots never consumes paint work.

`snapshot.find(SemanticQuery::new().role(SemanticRole::Button).named("Save"))`
requires exactly one match. No match returns `FindError::NotFound`; ambiguity
returns `FindError::Ambiguous` with all matching IDs in declaration order.
`find_all(query)` returns every match. Query filters `role`, `named`, `test_id`, `id`, `value`, `within`,
`enabled` and `input_allowed` combine with AND. Names match exactly, including case
and Unicode. `within(id)` includes that node and its descendants; an unknown scope
matches none. Disabled and modal-blocked nodes stay observable unless filtered out.

`Ui::set_semantics(&id, SemanticProperties::default().named("Save document")
.described("Writes the open document").test_id("save"))` supplies declaration metadata
for an already declared node; unknown/undeclared IDs return false. Semantic names
can describe icon buttons independently of their painted labels. `None` uses the
label fallback; an explicit empty name stays empty. Description/test ID are optional
and preserve explicit empty strings distinctly from absence. Test IDs do not change `WidgetId`
or event/focus identity. Duplicates are permitted across reusable components;
combine `test_id` with `within` or other filters, or receive an ambiguity error.

```rust
use zest::{
    Scene,
    semantics::{SemanticProperties, SemanticQuery},
};

let mut scene = Scene::default();
scene.update(|ui| {
    for panel in ["draft", "published"] {
        let id = ui.container(panel, |ui| {
            let save = ui.button("save", "Save");
            ui.set_semantics(&save, SemanticProperties::default().test_id("save"));
        });
        ui.set_semantics(&id, SemanticProperties::default().test_id(panel));
    }
}).unwrap();

let tree = scene.semantic_snapshot();
let saves = SemanticQuery::new().test_id("save");
assert_eq!(tree.find_all(saves).len(), 2);

let draft = tree.find(SemanticQuery::new().test_id("draft")).unwrap();
let button = tree.find(saves.within(&draft.id)).unwrap();
assert_eq!(button.parent.as_ref(), Some(&draft.id));
```

Metadata follows declaration lifetime: redeclaring a node without it restores
defaults, as does explicitly setting default properties. Partial updates preserve
metadata on their retained root and untouched branches. Repeated assignment replaces
the complete properties; failed declarations leave accepted metadata unchanged.

Metadata-only changes count in `UpdateStats::updated` while leaving paint flags,
layout, paragraph/image caches and ECS archetypes unchanged. Current snapshots show
new properties and old snapshots retain their observations.

The layout preview uses
`layout.root`, `layout.title`, `layout.body` and `layout.footer` test IDs, with a
separate semantic name/description for its footer. GPU smoke checks that changing
these properties retains the exact paint snapshot and identical pixels.

### Semantic changes and target lifetime

`current.changes_since(&previous)` produces `SemanticChanges`. `added`, `changed`
and `replaced` follow current declaration preorder; `removed` follows the old
order. Changed nodes include differences in role, metadata, parent/children and
observed state. A matching path whose entity generation or scene changed appears
only in `replaced`, even with identical node data. Other lists remain disjoint.
Private instance stamps support this distinction without exposing ECS handles in
nodes, query diagnostics or snapshot Debug output.

`order_changed` compares the full node sequence, including additions/removals;
`roots_changed` compares root IDs/order. `modal_changed` compares the innermost root
path and instance, including empty scopes. `is_empty()` checks all lists/flags.
Shared snapshots compare empty immediately; `same_snapshot` checks storage identity.
Independent observations of unchanged data/instances also compare empty. Other
comparisons walk both lists using existing indexes.

These are endpoint differences:
transient focus/press changes between observations and unpublished modal stack depth
are omitted. Geometry and paint bookkeeping remain separate. A recreated widget
can therefore require a semantic replacement while reusing identical layout/paint.
Consumers read old/new node data from their snapshots and choose update ordering;
comparison itself does not publish platform updates or consume scene invalidation.

`snapshot.target(id)` and `find_target(query)` create an opaque `SemanticTarget`
bound to the observed scene/entity generation, including when obtained from an
older snapshot. Unknown IDs return None; unique-query errors match `find`.
`Scene::semantic_target(id)` binds a known current ID without a full snapshot.

Targets support Clone/Eq/Hash and expose only their path through `id()`.
`is_live(&scene)` checks instance existence; `input_allowed(&scene)` also checks
current enabled/modal eligibility. Reorder/rename/state changes retain the binding;
deletion/recreation and foreign scenes reject it, even with identical published
data. Query filters describe the original observation and are not rerun by actions.

`target.focus(&mut scene)` follows current Scene focus rules and leaves focus
unchanged on rejection. `target.dispatch_event(&scene, &mut event, handler)` uses
the current capture/target/bubble route and controls; stale/ineligible bindings call
no handlers and leave the payload unchanged. `EventHandlers::dispatch_target`
provides the same instance guard for registered handlers. Routing still leaves
default actions to the caller.

`SceneCommands::focus_target(&scene, &target)`
guards the observed instance when queueing and rechecks its generation/eligibility
when applying. Disabled nodes can be queued before an enabling command takes effect.
Bindings check scene membership/availability, while current geometry, visibility,
window ownership and gesture cancellation remain application policy.

The preview routes logical activation as `ActivationSource::Semantic`, with its
usual visible-button/window-focus policy. It cancels a pending gesture while
retaining held-input latches, focuses the target, then runs shared handlers,
selection default and deferred effects. An invalid binding leaves existing gestures
untouched; a later release cannot complete a cancelled gesture. F6 interception,
modal boundaries and F7 deferred focus apply to this path too. This exercises the
library contracts through controlled smoke tests without synthesizing mouse/key pairs.

These snapshots copy the scene and queries scan their nodes. The optional
[desktop AccessKit bridge](accessibility.md) publishes the active scope
and [editable text ranges](accessibility.md#text-ranges), and receives
native actions. Query result IDs identify paths and
require current eligibility checks when used for input or queued actions. Query fresh
data and join with current layout/visibility before routing input or binding scene
commands. Headless and GPU smoke exercise semantic queries, immutable observations,
gesture state and modal/disabled eligibility alongside the existing input path.

## wgpu renderer and WESL shaders

[Create or embed a renderer](#create-or-embed-a-renderer) · [Low-level window example](#low-level-window-example) · [Select a graphics backend](#select-a-graphics-backend) · [Frame statistics](#frame-statistics) · [Pixel checks and capture](#pixel-checks-and-capture)

The `gpu` feature exposes `zest::gpu` and re-exports the matching [wgpu 30.0.1](https://docs.rs/wgpu/30.0.1/wgpu/).
Zest uses the public `wgpu` API throughout. `wgpu-hal` appears transitively in
native dependency graphs. All library crates forbid unsafe Rust. The Android
[demo entry point](../demos/android/src/lib.rs) exports `android_main` and borrows
the JNI activity pointer once to obtain an owned global reference.

Author shaders in [src/shaders](../crates/zest-gpu/src/shaders).
`quad.wesl` imports the shape, clip, gradient and shadow functions from
`coverage.wesl`, `clip.wesl`, `gradient.wesl` and `shadow.wesl`.
[build.rs](../crates/zest-gpu/build.rs) runs the [WESL linker](https://docs.rs/wesl/0.4.0/wesl/struct.Wesl.html#method.build_artifact)
on the host and tracks imported files. Cargo places the linked WGSL in `OUT_DIR`.
`wgpu` receives that artifact through `ShaderSource::Wgsl`. Naga tests parse
and validate the result and check both vertex and fragment entry points. The application ships the
compiled source without a runtime WESL dependency.

### Create or embed a renderer

`Renderer::new` binds a window. `Renderer::headless` selects a device for
offscreen work. `Renderer::from_device` accepts an existing device, queue and
target format, preserving the host's callbacks. `bundle_list` and
`FrameRenderer::bundle` record reusable native `wgpu::RenderBundle` values.

Use a viewport starting at the attachment's top-left with the recorded
physical size. Masks and multi-stop gradients use the fragment's pixel
position. To position a layer inside a larger target, record it at the
target's size and translate the painter or composite a separate texture.
The [embedding check](../demos/gallery/src/gpu_checks.rs) renders over a host
background, samples a changing host texture and replays a saved bundle.

For direct images the saved bundle reads the texture on replay. For blur
prefixes and [isolated layers](paths.md#isolated-layers), `bundle_list` and
`FrameRenderer::bundle` submit the offscreen work at recording time.
`Renderer::prepare_bundle_list` and `FrameRenderer::prepare_bundle` return a
`PreparedBundle` for host-controlled submission. Call `encode` after producing
the live inputs on the host's encoder and before opening the output pass.
Execute the returned bundle in that pass. The [host example](widgets.md#embed-in-a-wgpu-application)
uses a single-sample attachment.

`Renderer::from_device_with_samples` accepts the host pass's sample count
(1 or 4). For standalone windows and captures configure
`RendererOptions::sample_count`. Four samples enable MSAA with an internal
resolve target. The default of one avoids the extra color attachment.

### Low-level window example

`zest-quad` uses its own winit event loop to exercise individual subsystems.
The demo renders overlapping quads, a checker texture and text with rectangular clips and changes the
left quad's color on hover. Resize and DPI events update surface/geometry. Normal
operation uses an event-driven `Wait` loop. A timer runs only while an active
text drag can scroll beyond a viewport edge; other idle states request no frames.

Click the text field to edit, or click outside it to release text focus. Use Ctrl on Windows and Linux. On macOS use Cmd for shortcuts marked Ctrl/Cmd and Option for those marked Ctrl/Option.

| Keys | Action in the text field |
| --- | --- |
| `← / →` | Move in visual order in LTR and RTL text. |
| `↑ / ↓` | Keep the desired horizontal position across short or wrapped lines. |
| `Shift + ← / → / ↑ / ↓` | Extend the selection. |
| `Home / End` | Go to the logical start or end of the displayed line. On macOS, Cmd+←/→ also works. |
| `Ctrl/Cmd + Home / End` | Go to the start or end of the document. On macOS, Cmd+↑/↓ also works. |
| `Ctrl/Option + ← / →` | Move by visual word boundaries. Shift extends the selection. Without Shift an existing range first collapses to the requested visual edge. |
| `PageUp / PageDown` | Move about one viewport through displayed lines, keeping the column and scrolling with the caret. Shift extends the selection. From the first or last line, another step outward reaches the document edge. Ctrl, Alt and Cmd combinations are consumed without an action. |
| `Enter` | Insert a newline. |
| `Backspace / Delete` | Delete a grapheme. |
| `Ctrl/Option + Backspace / Delete` | Delete the selection or the previous or next word in logical text order in one undo step. |
| `Ctrl/Cmd + A` | Select all. |
| `Ctrl/Cmd + Z` | Undo. |
| `Ctrl/Cmd + Shift + Z / Ctrl/Cmd + Y` | Redo. |

A click places the caret using layout hit testing. Shift+click extends the selection to that point. Double-click to select a Unicode word or a punctuation or whitespace segment. Triple-click to select a displayed line, including its newline when present. Drag after a double or triple click to extend by complete words or lines. Crossing the original word or line keeps it fully selected.

The demo groups left clicks when each follows the previous press within 500 ms and stays within 4 logical pixels of the first. The fourth starts a new series. These thresholds are independent of OS preferences. Moving farther, keyboard input, composition, scrolling, focus or lifecycle changes, rebuilding the layout or cancelling the pointer breaks the series. Native IME enable and disable notifications between clicks preserve it.

Hold the left button and drag to extend from a fixed anchor, including across graphemes and wrapped or RTL runs. Dragging past a text viewport edge scrolls in that direction until release or the document boundary. Releasing the button, leaving the window, losing focus, a DPI or lifecycle change or starting composition ends the drag.

The wheel scrolls the field under the pointer without moving the selection or
taking text focus. Vertical-only Shift+wheel scrolls horizontally. Line deltas
use 36 logical pixels; touchpad pixel deltas are converted from physical pixels
using window DPI. Offsets are clamped to content extents. Wheel scrolling during
a drag extends its head at the stationary pointer while retaining its anchor.
Manual scroll position persists across redraws; subsequent typing, navigation or
composition changes reveal the caret again. The caret is steady so idle
rendering stays asleep. Escape cancels an active composition; otherwise it exits.

Ctrl/Cmd+C, X and V copy, cut and paste plain text while the field is focused
and no IME composition is active. Empty copy/cut selections and empty pastes do
nothing. Clipboard failures are reported to stderr and keep the editor open.
Close the window or press Esc to exit. Linux needs a Vulkan driver/loader and
X11 or Wayland; CI installs the native development libraries listed in its
workflow. Windows needs a working DX12 or Vulkan driver.

### Select a graphics backend

`RendererOptions::default()` uses `Backend::Auto`: DX12 then Vulkan on Windows,
Vulkan on Linux, Metal on Apple. Auto tries the next API if initialization fails;
`renderer.backend()` reports the chosen API and `renderer.backend_failures()`
retains earlier failures with their initialization stage. Explicit backend choices
return an error if unavailable or unsupported on the target, without falling back.

The low-level `Renderer` selects a backend at construction time. Its
`device_lost_reason()` reports [wgpu device loss](https://docs.rs/wgpu/30.0.1/wgpu/enum.DeviceLostReason.html)
separately from validation errors. The native window runner recreates a lost
device with the original options and keeps the UI state. See
[managing renderer lifetimes](widgets.md#multiple-windows).
The demo accepts the same choices through `--backend`:

```sh
cargo run -p zest-quad -- --backend dx12 --smoke
cargo run -p zest-quad -- --backend vulkan --smoke
```

In Rust, pass `RendererOptions { backend: Backend::Vulkan, ..Default::default() }`
to `Renderer::with_options`. The renderer selects an sRGB RGBA8 or BGRA8
surface with FIFO presentation. A zero-sized surface remains suspended until
a nonzero resize. The window path owns its window through `Arc` and confines
surface operations to the creation thread.

### Frame statistics

Each visible primitive uses `zest::gpu::FrameStats::INSTANCE_BYTES` of
instance data (currently 88 bytes, including the off-axis displacement).
The vertex shader expands a rectangle into two triangles and a triangle
instance into one visible triangle. Solids, lines, gradients, path triangles
and rounded rectangles can share a draw with images. A change of sampled
texture, layer boundary or backdrop operation starts a new run. An image between two solids takes one draw and
keeps painter order. Small text bitmaps share a bounded atlas.

Two reusable buffer
slots grow to a power-of-two capacity within device limits. An empty list
clears the target without allocating an instance buffer. The CPU counters
in `last_frame_stats()` cover primitive count, draw calls, uploaded instance
bytes and selected buffer capacity.

Rounded clips, transformed clips and
[multi-stop gradients](paths.md#multi-stop-gradients) share one optional
fragment storage buffer. `clip_bytes` counts the per-instance clip indices
and mask links. `gradient_bytes` counts one four-byte length and 20 bytes
per stop for each distinct stop allocation. Clones share this upload even
when their geometry differs.

All triangles in a mesh evaluate the same
gradient at physical pixel centers, including with multisampling enabled.
The renderer creates this pipeline on demand.
It requires two bind groups and one read-only fragment storage buffer on a
host device. Plain shapes, images, `LinearGradient` and `SrgbGradient` can
use the default pipeline without the table when no masks are needed.

`layer_count` counts visible isolated groups. `layer_bytes` is the size of
their resolved color pixels, excluding blur, alignment and multisampling.
`layer_reuses` counts matching resolved texture slots retained from the
previous frame. `trim_memory()` releases the renderer's retained slots.
`draw_calls` includes offscreen draws and replayed backdrop prefixes.

Each group renders into the enclosing rectangle of its transformed vertices,
rounded out to physical pixels and restricted to the viewport. Groups of the
same size share a multisample attachment. A 512 MiB budget covers resolved
layers, backdrop prefixes and their multisample attachments, charging each
texture in 64 KiB increments. Oversized plans fail before target allocation.

### Pixel checks and capture

`--smoke` presents 20 frames, requests a window resize, tests zero-size
suspend/resume, then reads offscreen renders back from the GPU. Eighteen
pixel samples check fractional DPI, bounds/orientation, padded row copies, sRGB
encoding and opaque/premultiplied-alpha blending (two byte tolerance). Additional
checks render 129 quads in one draw, test clipped gradients and shared triangle
edges at four device scales, nested clips and reversed painter order,
grow/reuse buffers, and check every pixel in a clear-only capture. The first two
onscreen frames test empty slots before their first vertex buffer allocation.

Image checks cover padded RGBA upload, UV crop/orientation, clipping, tint/alpha,
material order, adjacent batching, stale/foreign handles and fence retirement.
Smoke uses a 4 KiB texture upload ring, uploads 64 retained images through repeated
wraps, verifies every image in a later grid, and checks oversized dedicated
staging followed by another ring upload. To save
the demo display list rendered offscreen as PPM:

```sh
cargo run -p zest-quad -- --smoke --capture target/quad-smoke.ppm
```

Text checks shape Latin/Cyrillic/Arabic with explicit fallback fonts, upload
white coverage textures, and compare every readback pixel to the CPU coverage
blended on black in linear space (two byte tolerance after sRGB encoding).
They cover DPI 1/1.25/1.5, clipping and texture retirement. This verifies the
CPU-to-GPU path; it does not replace independent reference shaping goldens.

Editor smoke replays the same binding used for real keyboard/IME events, checks
selection/caret/preedit pixels, verifies that selection changes do not upload
text again, and exercises IME clear/commit/undo, focus cancellation, caret/drag
scrolling, wheel normalization at fractional DPI, clipped drag highlight pixels,
candidate-area bounds and texture retirement.

Pointer tests use controlled elapsed
time for stationary-edge autoscroll, limit its step after a stall, and verify it
stops at document boundaries or capture cancellation. Native IME candidate
windows and actual keyboard layouts still require manual platform testing;
event replay does not establish their behavior.

Navigation checks cover vertical goal columns, visual movement in mixed bidi
text, Shift extension, ligature/grapheme boundaries, empty documents and soft-wrap
affinity. Page tests also cover tiny/extreme viewport heights, fractional DPI,
short lines, trailing empty lines and progression through narrow wrapped bidi
text.

GPU checks verify the caret moves between visual lines even when its byte
offset is unchanged, page scrolling retains its viewport-relative height, Shift
page selection paints correctly and navigation reuses the same bitmap/image.
Controlled-time pointer tests and GPU replay exercise double/triple-click
selection, whole-word drag reversal, RTL, newline copy and highlight pixels
without accessing the system clipboard or sleeping between synthetic presses.

`Renderer::capture` and `capture_list` provide synchronous packed sRGB RGBA8 readback for tests and
screenshots. Ordinary rendering never reads pixels back. Validation and device
loss errors from a standalone device are surfaced as `RenderError`. Recreate
the renderer after a terminal device error. Host-owned devices keep their own
error handlers. Platform validation layers and loader diagnostics depend on
the system configuration.

## Display lists and clipping

[Cache a display list](#cache-a-display-list) · [Clip geometry and renderer upgrades](#clip-geometry-and-renderer-upgrades)

`zest::paint` is available without the GPU feature. `DisplayList` is an immutable
paint snapshot; `Painter` validates geometry/colors/UVs, preserves declaration order,
intersects nested clips and omits fully clipped or transparent primitives:

```rust
use zest::{geometry::Rect, paint::{DisplayList, Quad}};

let list = DisplayList::build(|p| {
    p.quad(Quad {
        bounds: Rect::from_xywh(0.0, 0.0, 100.0, 80.0),
        color: [1.0, 0.0, 0.0, 1.0],
    })?;
    p.with_clip(Rect::from_xywh(20.0, 20.0, 40.0, 40.0), |p| {
        p.quad(Quad {
            bounds: Rect::from_xywh(0.0, 0.0, 100.0, 80.0),
            color: [0.0, 0.0, 1.0, 0.5],
        })
    })
}).expect("valid paint data");
assert_eq!(list.len(), 2);
```

Pass the snapshot to `Renderer::render_list` or `capture_list`. Single-quad
`render`/`capture` calls and the `zest::gpu::Quad` import remain available.

### Cache a display list

`DisplayListCache<K>` retains one CPU snapshot under an application-owned key.
`get_or_try_build(key, builder)` returns an `Arc<DisplayList>`; equal keys skip the
builder and share command buffers. Changed keys publish a new snapshot only on
success. Errors are returned, rather than substituting old paint; errors/panics
leave the previous entry available under its previous key. `get(&key)` reads only
a matching entry, and `clear()` releases cache ownership. Previously returned Arcs
remain immutable CPU snapshots. Keys need `PartialEq`, with no Clone/Default bound;
builder errors may use any type.

The caller must include every paint input in the key, or clear the cache when it
changes. This includes resource identities and device recovery. The cache owns no
GPU images and does not schedule/acknowledge frames; keeping an old Arc does not
keep its referenced textures alive. Scene invalidation, layout comparison and GPU
resource validation remain separate contracts.

The layout window uses this cache with geometry identity, visible interaction
flags, selection/modal decoration, tint, scrollbar geometry/appearance and text
image identities/bitmap bounds. Dirty/capture bookkeeping is excluded, so retrying
or acknowledging a frame can reuse its commands. Clearing/restoring GPU images
replaces cached image handles while retaining CPU paragraphs. GPU smoke compares
cached/direct commands and pixels across interaction, clipping and scrolling.

### Clip geometry and renderer upgrades

Nonfinite clips are errors; empty/negative clip extents hide their child scope.
Invalid quad input is rejected even when clipped out. A returned clip-scope error
rolls back its commands, and a failed list builder exposes no partial snapshot.
Child painters preserve the parent's clip without a mutable global clip stack.

Clipping trims axis-aligned rectangles and adjusts image UVs on the CPU.
`Painter::rounded_rect`, `gradient`, `fill_gradient`, `shadow`, `line` and
`circle` keep their original geometry when partly clipped. The shader computes
antialiasing coverage in physical pixels.
`Painter::triangle`, `triangle_gradient`, `fill_triangles` and
`fill_triangles_gradient` clip both winding orders.

The
optional `paths` feature adds `PathMesh`, `Painter::mesh` and
`Painter::mesh_gradient`. See [vector drawing](paths.md).
`Painter::with_rounded_clip` applies a shared antialiased mask to every
primitive in a scope. Nested masks intersect without creating new draw calls.

Custom renderers should pair `DisplayList::primitives()` with
`DisplayList::rounded_clips()`. Each span indexes the original primitive
order. Iterate spans in reverse to visit enclosing masks before their children.

When updating a custom renderer from 0.2.0, handle `Primitive::GradientFill`
and `Primitive::GradientTriangle` by looking up each command's gradient
index in the same snapshot's `DisplayList::gradients()`. A
`Primitive::Layer { layer, count }` at index `i` groups the next `count`
commands, including any nested layer markers and transforms. Draw that
range over transparent black and composite it at `i`, then continue at
`i + 1 + count`. Apply masks indexed at the marker to the composite once.

Exhaustive error matches also need `PaintError::InvalidGradient` and
`PaintError::InvalidLayer`. Include `gradient_bytes`, `layer_count`,
`layer_bytes` and `layer_reuses` when constructing `gpu::FrameStats`, or use
`..Default::default()`.

## Image resources

[Texture uploads and retirement](#texture-uploads-and-retirement)

With the `gpu` feature, `Renderer::upload_rgba8(width, height, bytes)` accepts
top-to-bottom straight-alpha sRGB RGBA8 data and returns an `ImageId`. Use
`Painter::image(Image::new(id, bounds))` to include it in a display list.
`Image::uv` is a normalized rectangle within [0, 1]. The `tint` is straight-alpha
linear RGBA. Sampling defaults to nearest with clamp-to-edge at mip level zero.
Use [linear filtering](widgets.md#images) for smooth scaling.

The shader
decodes sRGB through the texture format and respects the premultiplied flag.
Enable `images` for `ImageData::decode` and `ImageData::load`. For raw pixels,
use `ImageData::from_rgba8`
and `ui.image(&data)` for CPU images, or `Renderer::register_texture` and
`Image::from_texture` for an existing same-device texture.

The widget API
supports contain, cover, stretch and tint. `ui.image_id` also makes the same
data available to a custom canvas. Visible clones share their uploaded texture.

### Texture uploads and retirement

On a standalone renderer, `upload_rgba8` uses a reusable staging ring with
aligned row pitches. The default capacity is 4 MiB. Set
`RendererOptions::upload_ring_capacity` to another power of two of at least
256 bytes within the adapter limit. Completion callbacks reclaim submitted
ranges. Ring exhaustion waits for completion, and an upload larger than the
ring uses a dedicated buffer. `wgpu` manages usage transitions and coherency.

Automatic widget textures and embedded renderers use `Queue::write_texture`.
`FrameRenderer` packs text into 512 × 512 RGBA pages with a default 4 MiB
budget. See the [embedding guide](widgets.md#embed-in-a-wgpu-application)
for controls, overflow and the lifetime of recorded bundles.
These writes take effect on the next queue submission. `upload_stats()`
reports direct queue uploads, ring uploads, bytes, pending ranges, wraps,
waits and dedicated allocations. The internal white texture is excluded.
`coherent` is always `None`. Ring capacity limits shared staging storage only.

`remove_image(id)` invalidates the handle immediately and queues native resources
for retirement after their last upload/draw submission completes. Later rendering,
captures and uploads collect completed entries; `wait_idle()` drains retirement
after waiting, and shutdown releases all owned resources.

`image_stats()` counts
live user images and retired entries, excluding the internal white texture.
Stale handles, handles from another arena/renderer, and wrong resource kinds
cannot alias an image after slot reuse. Display lists with stale/foreign handles
fail before GPU submission and do not make the renderer terminal. Recreating a
renderer requires reuploading images; old IDs belong to its old resource arena.

The underlying `zest::resource::{ResourceArena, ResourceId}` is also available in
headless builds. It provides typed, arena-local generational identities; its
owner controls actual destruction. Resource marker types prevent mixing kinds
at compile time; exhausted generations retire slots instead of wrapping.

## Unicode editing model

[Selection and navigation](#selection-and-navigation) · [Composition, history and clipboard](#composition-history-and-clipboard)

Enable the facade's `text` feature to use `zest::text`, or depend directly on
`zest-text`. Its default editing model has no window, font, ECS or GPU dependencies. The deterministic
console demo (`cargo run -p zest-text-demo`) checks editing and composition;
it does not open a text editor window.

```rust
use zest::text::{Selection, TextBuffer};

let mut text = TextBuffer::new("Привет 👩🏽‍💻");
text.backspace().unwrap(); // the whole emoji is one deletion
assert_eq!(text.text(), "Привет ");
text.set_preedit("にほん", Some(Selection::caret("にほん".len()))).unwrap();
assert_eq!(text.text(), "Привет "); // committed document is unchanged
assert_eq!(text.display_text(), "Привет にほん");
text.commit_preedit("日本");
text.undo().unwrap(); // one transaction for the entire commit
assert_eq!(text.text(), "Привет ");
```

### Selection and navigation

`Selection` stores anchor/head as UTF-8 byte offsets and preserves direction.
Document selections must lie on extended grapheme boundaries. Movement and
deletion use [unicode-segmentation](https://docs.rs/unicode-segmentation/1.13.3/unicode_segmentation/)
to keep combining marks, emoji sequences and CRLF together. New carets snap
forward to a grapheme boundary after an edit merges adjacent clusters. Movement
is in logical string order. The optional paragraph layer provides visual bidi
movement, line navigation and layout hit testing for interactive editors. Text and line
endings are preserved verbatim.

`Movement::PreviousWord` / `NextWord` and `delete_previous_word()` /
`delete_next_word()` use Unicode word segments in logical string order. Backward
steps reach the previous segment's start; forward steps reach the next segment's
end, skipping intervening whitespace. Punctuation and emoji remain navigable
segments. Segmentation keeps full-document context for apostrophes and numbers,
and endpoints snap outward to extended grapheme boundaries. Existing selections
collapse before unextended motion; deletion replaces the selected range directly
and undo restores its original direction. This is Unicode segmentation, without
locale-specific dictionary or programming-language subword rules.

The paragraph layer adds `Navigation::WordLeft` / `WordRight` using Parley's visual
word boundaries, preserving bidi/wrap affinity and Shift anchors. It skips stops
inside model graphemes and resets the saved vertical goal column. Logical model
steps and visual paragraph steps can differ in mixed-direction text. Word motion
does not change history, rebuild the paragraph or upload another text image.
Word commands are blocked during preedit; an accepted deletion that changes no
text still reveals a manually hidden caret.

`Paragraph::move_selection_page(&selection, PageDirection::Down, height, extend)`
takes a positive finite viewport height in logical pixels; `PageDirection::Up`
moves backward. It uses displayed-line metrics, moves at least one line when
possible and clamps at the first/last line before reaching the document edge on
another outward step.

Page and Up/Down moves share the saved horizontal goal,
including through short lines and grapheme normalization. Line lookup uses the
caret's center so small rounding overlaps between fractional-DPI line bounds do
not select a neighboring row. At wrapped bidi boundaries, it resolves the caret
affinity onto the target line to keep vertical navigation progressing.

Invalid
heights and foreign snapshot states return
errors without mutation. Page navigation preserves history and the text image;
the demo shifts the viewport by the actual caret displacement, clamps it and
reveals the caret after manual scrolling. IME, focus and synthetic-event guards
also apply to page keys.

### Composition, history and clipboard

Preedit replaces the selected range only in `display_text()`. Its cursor is
relative to the preedit string and may use any UTF-8 scalar boundary. Invalid
document/preedit offsets return an error before mutation. During composition,
document edits, navigation and undo/redo return `CompositionActive`; the host
must commit or cancel first. An empty preedit cancels it. A commit may differ
from the last preedit or arrive without one. `display_selection()` and
`preedit_range()` project document-relative state into display-string byte offsets;
a hidden IME cursor returns None. `TextBuffer::clone()` makes an independent
copy including composition and bounded history, supporting staged edits.

Each actual replacement is one undo step, restoring text and directional
selection. Cursor-only changes and identical replacements retain redo; a new
text edit discards the redo branch. `HistoryLimits` bounds combined undo/redo by
edit count and UTF-8 delta payload bytes (defaults: 128 edits / 1 MiB). It excludes
allocation overhead and document/preedit storage. Oldest edits are evicted;
an edit larger than the budget succeeds but clears history so stale deltas cannot
be replayed. Zero in either limit disables history. `history_stats()` reports
both stacks and their combined payload size.

The `String` model scans grapheme boundaries and shifts text during edits.
It targets short UI fields. `zest-widgets` handles pointer selection and scrolling.
The `desktop` feature adds native winit input and clipboard integration.

The demo routes [winit IME events](https://docs.rs/winit/0.30.13/winit/event/enum.Ime.html),
enables IME only for text focus, and updates the candidate area from the visible
caret in logical window coordinates. It handles the empty preedit preceding a
commit as one text edit. Focus loss, IME disablement and Escape cancel pending
preedit; late commits are ignored until IME is enabled again.

Key releases,
synthetic focus key events, shortcut payloads and control text are not inserted.
Ctrl+Alt text remains available for AltGr; Option text remains available on macOS.
Command shortcuts use physical A/Z/Y/C/X/V positions so switching to a Cyrillic
layout does not disable selection, history or clipboard commands; ordinary typing
uses the event's text payload.

The binding stages the model/history and paragraph layout before accepting an
edit. If a raster budget is exceeded, it keeps the last accepted document and
reports the rejection to stderr; an active native composition is reset.

The demo opens [arboard 3.7.0](https://docs.rs/arboard/3.7.0/arboard/struct.Clipboard.html)
lazily on the first clipboard command and retains it until the window closes,
including for Linux clipboard ownership. Image clipboard support is disabled;
the Linux build enables Wayland data control as well as X11 support. Clipboard
availability depends on the desktop session. The core text model and default
facade do not depend on an OS clipboard backend.

Copy preserves selection, navigation, history and the text image. Cut stages the
deletion and paragraph layout, writes the selected text, then accepts the edit;
a failed write or layout check keeps the document and history intact. Paste is
one undo step and converts CRLF and bare CR to LF, preserving tabs and Unicode
sequences. Other control characters are rejected; copying embedded NUL is also
rejected to avoid truncation on native backends.

Incoming plain text and the
resulting pasted document are limited to 64 KiB of UTF-8, with paragraph raster
budgets still applying. Clipboard rejections leave the accepted document intact.
Unit tests and the GPU smoke replay use an in-memory provider, including injected
read/write failures, and do not access the host clipboard. Native clipboard
interaction still needs manual verification on each target desktop.

## Paragraph shaping and rasterization

[Fonts and bitmaps](#fonts-and-bitmaps) · [Paragraph navigation and limits](#paragraph-navigation-and-limits)

Enable `zest`'s `text-raster` feature (or `zest-text/raster`) for
`zest::text::raster::{Rasterizer, RasterOptions}`. Parley/Fontique 0.11.1 perform
font selection, Unicode shaping, bidi ordering and line wrapping; Swash 0.2.10
rasterizes monochrome outlines. These dependencies are optional; `text` alone
retains the small editing-only dependency set. No system fonts are discovered.

`Rasterizer::shape` returns immutable `ShapedText` with resolved fonts and glyphs.
`shape.measure(MeasureWidth::Definite(width))` returns logical typographic width,
height and line count; `MinContent` and `MaxContent` use actual line-breaking
passes. Width includes trailing whitespace and excludes ink overhangs. Measurement
reflows a cloned layout, preserving the original shaping; it creates no glyph
masks or RGBA bitmap.

Shape options retain font-size/scale limits and the 64 KiB
text limit; measurement does not consume the bitmap dimension/pixel budget.
Shapes retain their font data after the rasterizer is dropped. They are
caller-owned; there is no global shaping cache or automatic font invalidation.
The current shaping API is part of `text-raster`, including its dependencies.

`Rasterizer::shape_weighted` accepts an OpenType weight. `ShapedText::reflow`
returns a reusable `ParagraphLayout` with navigation and selection geometry.
`Rasterizer::rasterize_region` takes a physical origin and size. It renders a
window of that layout, keeping selection identities valid across tile changes.
Large widget paragraphs cache visible 512 × 256 tiles. The complete paragraph
may exceed the per-bitmap limits.

`Rasterizer::paragraph_from_shape(&shape, width)` reflows and rasterizes a saved
shape into a `Paragraph` without font lookup or another shaping pass. Its width
is logical and its fonts/font size/DPI come from the shape (`shape.scale()`).
The receiving rasterizer needs no registered fonts. Raster width, dimension,
pixel and mask budgets remain enforced, so zero width is valid for measurement
but cannot produce a paragraph bitmap. The shape and prior paragraphs stay
unchanged after success or failure; each new paragraph has its own selection
snapshot identity. Retain it while only selection, tint or position changes.

```rust
use zest::text::raster::{RasterOptions, Rasterizer};

let mut raster = Rasterizer::new();
let families = raster.register_font(std::fs::read("assets/fonts/NotoSans.ttf").unwrap()).unwrap();
let bitmap = raster.rasterize("Привет, office!", &[families[0].as_str()],
    RasterOptions { font_size: 24.0, width: 400.0, scale: 1.5 }).unwrap();
// With the gpu feature: renderer.upload_rgba8(bitmap.width, bitmap.height, &bitmap.rgba8)
```

### Fonts and bitmaps

Register application-owned font bytes and supply an ordered list of registered
families for fallback. Missing characters produce tofu glyphs and increment
`metrics.missing_glyphs`. The demo/test fonts cover Latin/Cyrillic and Arabic,
not general CJK or emoji. Their source revision, SHA-256 hashes, copyrights and
SIL OFL 1.1 licenses are in [assets/fonts](../assets/fonts/README.md). The
`default-fonts` feature of `zest-widgets` includes both. `zest-text` itself uses
explicitly registered fonts. Distributions should retain the font licenses.

`RasterizedText` contains a white straight-alpha RGBA8 bitmap, physical bitmap
origin and dimensions, scale and logical typographic metrics. Ink bounds include
negative overhangs and accents beyond those metrics. To place a bitmap at logical
paragraph origin `(x, y)`, use image origin `(x + origin_x/scale, y + origin_y/scale)`
and size `(width/scale, height/scale)`; image tint supplies linear text color.
Coverage is alpha, so it is not sRGB encoded before upload. Normal GPU rendering
requires no readback.

Reuse one rasterizer per coarse UI context and retain the resulting bitmap/GPU
image until text, fonts, wrapping width or DPI changes. The demo reuses its image
across redraws and replaces it when text or DPI changes. The widget layer caches
shapes and reflowed paragraphs, then uploads visible text bitmaps. The GPU atlas
stores small bitmaps as units, so two different labels can contain duplicate
glyphs. The [CPU glyph cache](widgets.md#glyph-masks) reuses masks across
different labels. Rendering uses grayscale outlines. Color emoji and rich text decorations
remain outside this path.

### Paragraph navigation and limits

`Rasterizer::paragraph` returns an immutable `Paragraph` retaining that same
layout plus its bitmap. `caret`, `selection_rects` and `hit_test` use logical
coordinates relative to the paragraph origin. UTF-8 offsets are validated;
scalar offsets inside a shaped cluster resolve to cluster geometry. Hit testing
snaps forward to a grapheme boundary accepted by `TextBuffer`. These byte-only
methods canonicalize bidi/soft-wrap affinity.

Interactive editing uses
`Paragraph::layout_selection` or `selection_at` to create a `LayoutSelection`,
then `move_selection` with `Navigation`, or `move_selection_page` with a viewport
height and `PageDirection`, plus an extension flag. The state retains both
endpoint affinities and the horizontal goal for repeated vertical moves.

`selection_caret` and `selection_geometry` use that retained visual state;
`extend_selection` preserves the pointer anchor's affinity. `selection()` gives
grapheme-aligned model byte offsets. `same_position()` compares visual endpoints,
not the saved vertical goal column.

`selection_at_granularity(x, y, SelectionGranularity::Word)` selects the pointed
Unicode word segment; `Line` selects a displayed row including its hard line
break, and `Grapheme` places a caret. Range endpoints snap outward to extended
grapheme boundaries. `extend_selection_granularity` takes the original selection
from the press, coordinates and the same granularity on every drag update; it
keeps that complete initial word/line when crossing it.

Whitespace, punctuation,
wrapped lines, empty paragraphs and final empty lines have defined selections.
These operations share the paragraph snapshot/coordinate validation and leave
the text, history and bitmap untouched. The demo handles click timing in its
pointer binding; the text library does not read a system clock.

Layout selections belong to one immutable snapshot. Using them with another
paragraph returns `ForeignSelection`; rebuild them from model offsets after text,
font, wrapping width or DPI changes. The demo clears cached navigation on a layout
rebuild or model edit, and blocks navigation while IME preedit is active.

The demo projects the editing model's display selection into these snapshots,
paints selection behind text and preedit underlines/caret above it, and clips
everything to the field viewport. Selection-only changes reuse the same bitmap
and GPU image.

`Paragraph::content_size()` includes trailing whitespace, bitmap ink and the
line-end carets in the positive scroll extents from the paragraph origin, allowing
the viewport to reach whitespace and a final empty line. Negative ink overhangs
remain available through the bitmap's origin/dimensions.

Each call accepts at most 64 KiB of text. Registered input font bytes total at
most 16 MiB. Output is limited to 4096 pixels per dimension and 4 Mi pixels;
retained intermediate glyph masks have a separate 4 MiB limit. These limits do
not bound the libraries' internal caches or all temporary allocations. Font size
must be positive and at most 256 logical units, physical font size 1–512 pixels,
scale positive and at most 8, and physical wrapping width 1–4096 pixels for the
whole-bitmap paragraph constructor. Invalid
options, unknown fonts and budget failures return errors. Use trusted font assets.

## Scene updates

`Scene::update` declares the complete scene. `Scene::update_children` declares all
children of an existing container, recursively, without rebuilding its ancestors
or sibling branches:

```rust
use zest::Scene;

let mut scene = Scene::default();
let mut panel = None;
scene.update(|ui| {
    panel = Some(ui.container("panel", |ui| {
        ui.button("save", "Save");
    }));
    ui.button("status", "Ready");
}).expect("unique widget keys");

scene.update_children(&panel.unwrap(), |ui| {
    ui.button("save", "Save changes");
}).expect("valid panel and unique widget keys");
assert_eq!(scene.stats().nodes, 3); // status survives
```

The partial builder starts inside the target container's identity path. Repeat
only scopes declared inside it; do not redeclare the target. Omitted descendants
are removed, so an empty builder clears the container. Retained widgets keep
their ECS entities and interaction state; removing a widget clears its focus.
Removing a modal root also closes its nested scopes, restores saved focus when
available and refreshes scene-wide input eligibility/paint. Unknown targets,
leaves used as targets, duplicate IDs and declarations
outside the target subtree are rejected before scene mutation.

`roots()` and `children(&id)` expose declaration order without exposing ECS types.
Child lookup returns `None` for an unknown ID and an empty slice for an existing
empty node. The retained hierarchy lets partial reconciliation walk only the
old and new descendants of the chosen container. Updates remain synchronous
and explicit; there is no automatic dependency tracking. The optional layout
tree is synchronized separately.

## Coordinates

`zest::geometry` separates logical window pixels, physical device pixels and
canvas document coordinates at compile time:

```rust
use zest::geometry::{Logical, Point, Rect, ScaleFactor};

let scale = ScaleFactor::new(1.25).expect("valid DPI scale");
let bounds = Rect::<Logical>::from_xywh(0.0, 0.0, 100.0, 40.0);
assert!(bounds.contains(Point::<Logical>::new(10.0, 5.0)));
let physical = bounds.to_physical(scale);
assert_eq!(physical.size.width, 125.0);
```

Coordinates use `f64`. DPI conversion preserves fractional pixels; platform
adapters will choose the rounding policy for integer surface sizes. Scale factors
must be finite and positive. `CanvasTransform` maps document coordinates to
logical pixels independently of DPI.
Rectangle containment includes minimum edges and excludes maximum edges;
intersection returns `None` for empty, touching or disjoint bounds. Bounds with
nonfinite coordinates, sizes or maximum edges are treated as empty.

## Reconciliation baseline

```sh
cargo bench -p zest-core --bench reconciliation --locked
cargo bench -p zest-core --bench reconciliation --locked -- --smoke
```

The full benchmark runs 1,000 and 10,000 keyed buttons under one container. It
measures unchanged declarations, keyed reversal, one changed label and alternating
insertion/removal. Each scenario warms up for 10 updates, then reports nearest-rank
p50/p95/p99 over 100 samples. Timing includes the immediate builder, string and ID
allocation, duplicate validation and ECS reconciliation; key preparation and
correctness checks run outside the timed section. This measures complete scene
updates even when one label changes, rather than partial rebuild performance.

Every iteration checks mutation counts, retained focus/hover, node count and stable
archetype count. The smoke mode uses 100 buttons, two warmup updates and four
samples to exercise these checks in CI; its percentiles are not performance data.
The harness uses the standard library and adds no dependencies. Record the CPU,
OS, Rust version and power/build settings alongside results when comparing runs.

`FullSidebar` and `PartialSidebar` also compare the same one-button panel beside
the large list: both change its label on every update, using a complete scene
declaration or `update_children`, respectively. The partial path retains the
large list and validates the panel's identity, label and hierarchy after each
sample. Partial updates still rebuild the entire selected subtree; changing one
button in a flat list requires declaring that list's other children.

These timings cover CPU reconciliation only. The [widget frame benchmark](performance.md)
also measures layout, text, animation and paint. Measure presentation,
allocation counts and idle wakeups separately. CI has no timing gate.

CI is configured for formatting, Clippy, tests, the headless/text demos and benchmark
smoke checks on Windows, Linux and macOS. Linux additionally runs the quad/pixel
smoke under Xvfb with Mesa software Vulkan. A separate Linux job tests minimum
Rust 1.95. CI also cross-checks the Android ARM64 entry point. Local GPU checks
cover Windows on DX12 and Vulkan, Ubuntu 24.04 under WSL with Mesa software
Vulkan on X11 (Xvfb) and Wayland (Weston), and the Android 15 x86_64 emulator.
Antialiased edge pixels can vary slightly between backends. A real macOS/Metal
run and physical mobile hardware still need separate verification.

## Structure

- `zest` re-exports the public modules selected by Cargo features.
- `zest-core` owns the scene, input state, events, semantics and resources.
- `zest-layout` retains Flexbox trees and immutable logical snapshots.
- `zest-text` handles Unicode editing, explicit fonts, shaping and rasterization.
- `zest-paint` builds ordered, clipped, renderer-independent display lists.
- `zest-widgets` builds controls, themes, virtual lists, custom canvases and frames.
- `zest-gpu` renders WESL-based pipelines with the safe `wgpu` API.
- `zest-platform` runs native windows, translates input and exposes optional desktop accessibility.
- `zest-extras` adds application commands, history and virtualized editor controls.
- `demos` contains the gallery, workbench, adaptive journal and low-level examples.
- Local `examples` checkouts are reference material outside the workspace.

## License

Source code is licensed under [Apache-2.0](../LICENSE). Bundled Noto fonts retain
their [SIL OFL 1.1 licenses](../assets/fonts/README.md).
