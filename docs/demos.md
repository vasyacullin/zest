# Zest demos and keyboard shortcuts

[Zest](../README.md) · [Documentation](index.md) · **English** · [Русский](ru/demos.md) · [简体中文](zh-CN/demos.md) · [Español](es/demos.md) · [日本語](ja/demos.md) · [Português (Brasil)](pt-BR/demos.md)

**On this page** · [macOS settings](#macos-settings) · [Studio](#studio) · [Bulk selection](#bulk-selection) · [Two-window docking](#two-window-docking) · [Component gallery](#component-gallery) · [Layer mixer](#layer-mixer) · [Material Lab](#material-lab) · [Adaptive field journal](#adaptive-field-journal)

## macOS settings

```sh
cargo run -p zest-gallery --example settings --locked
```

<p align="center">
  <a href="settings-light.png"><img src="settings-light.png" width="49%" alt="Light Zest settings with a sidebar, appearance previews and switches"></a>
  <a href="settings-dark.png"><img src="settings-dark.png" width="49%" alt="Dark Zest settings with the same controls"></a>
</p>

The [settings example](../demos/gallery/examples/settings.rs) opens a
Russian-language preferences window. Try **⌘F**, type `шрифт` and press
Enter to open the text settings. Use Up and Down in the sidebar or press
**⌘1** through **⌘5** to jump between sections. Use Ctrl for these
shortcuts on Windows and Linux. **Предпросмотр**
opens a preview. Changes stay in this window until you close it.

On macOS, **Авто** follows the system appearance. On other desktops the
example starts with the [portable macOS theme](themes.md#macos-controls).
Pass `-- --dark` or `-- --light` to choose the initial mode.
Use `-- --page 3 --preview` to open the text settings with the preview
dialog. For a Retina capture, append `-- --scale 2 --capture settings.png`.

## Studio

```sh
cargo run -p zest-gallery --example studio --features studio --locked
```

<p align="center">
  <a href="studio-source.png"><img src="studio-source.png" width="49%" alt="Rust source, editable properties and a glass preview in Studio"></a>
  <a href="studio-theme.png"><img src="studio-theme.png" width="49%" alt="Theme editor with live previews of controls"></a>
</p>

[Studio](../demos/gallery/examples/studio.rs) follows the system appearance.
On macOS it keeps the system title bar and window buttons. Classic mode
uses the custom title bar on every desktop.
Append `-- --classic` to use the Zest default, `-- --source` to open the code
editor or `-- --theme` to start in the theme editor. Edit a run size in
**Editions** to update the bar chart. Move columns with the arrow beside
each filter. In **Source**, type `Col` and choose a completion. Changing
the color or opacity adjusts the gradient behind a rotated glass panel.

**Show tray icon** installs an optional native menu until the icon is
hidden or the app exits. The `--tray` flag requests it at startup. **Notify**
asks the desktop to deliver a notification. **F12** opens the
[inspector](devtools.md) in any demo using the standard window host.
Use `--inspect` to include its hierarchy in an offscreen capture.

For standalone Windows GUI executables, build both examples with

```sh
cargo build -p zest-gallery --release --locked --features studio,windows-gui --example studio --example dock_windows
```

With the default Cargo target directory, the executables are in
`target/release/examples`. Omit `windows-gui` to keep console output.

See the [WebGPU demo](../demos/webgpu/README.md) for a browser build.

## Bulk selection

```sh
cargo run --example bulk_selection --features desktop --locked
```

The [runner list](../examples/bulk_selection.rs) starts with three of
100,000 machines selected. Click **Select all**, jump to **Last**, then
uncheck an individual runner with Space. The header shows a dash whenever
only part of the fleet is selected. Jump back with **First** to check
that selections survive scrolling. Narrow windows hide the extra columns.

## Two-window docking

```sh
cargo run -p zest-gallery --example dock_windows --locked
```

Place the two windows side by side, choose **Save layout** and drag **Copy**
onto the second window. Edit the text, then choose **Restore layout**.
Both layouts return to their saved state while your edits stay in the
document. The [example](../demos/gallery/examples/dock_windows.rs) keeps
two JSON snapshots in memory for the session. Both windows must be open to
restore. Moving the last tab out of a window closes it.

## Component gallery

[Nested menus](#nested-menus) · [Gradient editor](#gradient-editor)

Use Rust 1.95 or newer. From the repository root, open the interactive gallery.

```sh
cargo run -p zest-gallery --locked
```

Drag the waveform marker, edit a multilingual note, navigate 100,000 keyed rows,
adjust a Bézier curve, sample a texture or open a dialog. On **Canvas**, play
and reverse the edited timing curve or switch to a spring. On **Dialogs**,
open **Actions** or right-click the workspace name.

**Source** displays
the running example's Rust file. **Inspect** shows controls, bounds, focus and
work done in the previous frame. Try light, dark or high contrast in the sidebar.
Use Ctrl+K to search commands, Ctrl+1 through Ctrl+9 and Ctrl+0 for the
first ten pages, Ctrl+M for **Menus** and Ctrl+Shift+I to inspect a page. On macOS use Command for these shortcuts.

Choose **Edit** under Appearance or press Ctrl+Shift+T to preview theme changes.
Copy the JSON to keep a preset, or drag a JSON file onto the gallery to
follow live edits. See [theme files](themes.md).

```sh
cargo run -p zest-gallery --locked -- --page text --theme dark
cargo run -p zest-gallery --locked -- --page canvas --width 420 --height 780
cargo run -p zest-gallery --locked -- --page map
cargo run -p zest-gallery --locked -- --page colors
cargo run -p zest-gallery --locked -- --commands
cargo run -p zest-gallery --locked -- --theme-file demos/gallery/themes/orchard.json
cargo run -p zest-gallery --locked -- --capture target/gallery.png --scale 1.5
cargo run -p zest-gallery --locked -- --smoke
cargo run -p zest-gallery --locked -- --window-smoke
```

`--capture` and `--smoke` use an offscreen GPU without opening a window.
The gallery's `--window-smoke` opens two native windows, verifies independent
closing, worker wakeup and scheduled redraw. Use `--help` for backend choices.

To launch the three demos from Windows Explorer without a console, build
their optional `windows-gui` feature. Use the default build for CLI output.

```sh
cargo build --release --locked -p zest-gallery -p zest-workbench -p zest-adaptive --features windows-gui
```

The [map example](../demos/gallery/src/map.rs) uses a single `CanvasView` to
query visible blocks in a 1,024 × 1,024 grid. Select a station on the map or
from the buttons below it. Drag to pan and use Ctrl+wheel or pinch to zoom.
See [document coordinates and canvas labels](widgets.md#navigating-a-document).

On **Colors**, select any of the five swatches. Drag the color marker or
enter a hex value to recolor the landscape. **Copy CSS** exports the whole
palette. See the [color picker guide](widgets.md#color-and-custom-sliders)
and [palette example](../demos/gallery/src/colors.rs).

![Color picker and live sunset palette](colors.png)

### Nested menus

```sh
cargo run -p zest-gallery --locked -- --page menus
cargo run -p zest-gallery --locked -- --page menus --open-menu Design/Petals/Count --width 1500 --samples 4 --capture target/menus.png
```

![Horizontal menu bar and vertical tools with a nested submenu](menus.png)

On **Menus** (Ctrl+M), choose **Design → Petals → Count → 8 petals**.
Then use **Palette → Cool → Tide** in the vertical tools, or right-click
the rosette and choose **Details → Grid lines**. The same drawing responds
to all three menus. **File → Copy recipe** copies its palette, petal count
and tip shape.

Compare the [vertical menu in dark mode](menus-vertical.png) with the
[narrow layout](menus-touch.png). When the columns no longer fit, tap the
arrow beside the parent's name to go back one level. In offscreen previews `--open-menu`
takes a slash-separated path of enabled menu items. See the
[widget API](widgets.md#nested-menus) and [example source](../demos/gallery/src/menus.rs).

### Gradient editor

```sh
cargo run -p zest-gallery --locked -- --page gradients
```

![Seven editable color stops, a conic gradient and the active color picker](gradients.png)

Open **Gradients** with Ctrl+9. Drag a stop or select one and tap its new
position. Shift-click inserts the sampled color. Use **Add** to split the
widest gap. Switch between **Linear**, **Radial** and **Conic** to compare
the same colors in each fill. Turn off **Layers** to see just the background.

**Copy Rust** copies that fill, including the current transparency and angle
or radius. Complete the hex color before copying. Paste the code into a
scope with `use zest::prelude::*;`. See [keyboard controls](widgets.md#editing-gradients) and the
[example source](../demos/gallery/src/gradients.rs).

## Layer mixer

```sh
cargo run -p zest-gallery --locked -- --page layers --samples 4
```

![Layer mixer with a mountain sunset, two sailboats and four controls for the peaks](layers.png)

Press **Ctrl+0** to open **Layers**. Select **Boats** and reduce **Opacity**.
The sails, masts and hulls fade together. Set **Saturation** to zero and the
boats turn gray while the lake keeps its colors. **Scene** adjusts the whole
composition, including edits made to the other three groups.

Click a track, drag its thumb or use the arrow keys. **Original** bypasses
the adjustments without losing them. **Reset** restores the initial mix.
**Copy Rust** copies the selected layer's settings for use with
[`ui.layer_panel`](widgets.md#layer-effects) or
[`painter.with_layer`](paths.md#isolated-layers).
The [example](../demos/gallery/src/layers.rs) paints every shape with Zest.

## Material Lab

On Intel Macs with macOS 15, review the [Metal notes](quickstart.md#metal-on-intel-macs) before starting the 3D preview.

```sh
cargo run -p zest-workbench --locked
```

![Material Lab showing a live WESL preview, material table and inspector](workbench.png)

Filter 100,000 materials with Ctrl+F, sort columns, drag the preview to orbit
and edit a finish in the inspector. Undo an entire slider drag with Ctrl+Z.
Drag tabs between panels or onto an edge to split. F6 restores the layout.
Ctrl+K lists all commands. Right-click the viewport or focus it and press
Shift+F10 to reset the camera, toggle a pin, reveal the material or copy
its constants. The preview renders a [WESL material](../demos/workbench/src/shaders)
to a texture on the window's `wgpu` device and samples it directly in the UI.
The [workbench source](../demos/workbench/src) also shows how to refresh that
texture only when its inputs change.

The workbench's `--window-smoke` also exercises recovery. It destroys its
own wgpu device after presentation, then checks that the new renderer draws
the same viewport, recreates its text atlas and rejects stale image IDs.

```sh
cargo run -p zest-workbench --locked -- --capture target/workbench.png
cargo run -p zest-workbench --locked -- --menu --capture target/menu.png
cargo run -p zest-workbench --locked -- --smoke
cargo run -p zest-workbench --locked -- --window-smoke
```

## Adaptive field journal

```sh
cargo run -p zest-adaptive --locked
cargo run -p zest-adaptive --locked -- --width 390 --height 844 --detail
cargo run -p zest-adaptive --locked -- --width 360 --height 720 --edit
```

![Field journal with a scrollable record list and an illustrated note](adaptive.png)

This Russian-language example shows a two-pane layout at widths of 780 logical
pixels and up. At narrower sizes tap an entry to read it and use **Назад** or
Escape to return. Scroll position and unsaved edits survive resizing. Ctrl+F
focuses search, Ctrl+N starts a draft and Ctrl+S saves it for this session.
**Копировать** exports a note to the clipboard. The journal keeps data in memory.
Its [landscapes](../demos/adaptive/src/art.rs) use paths, gradients and 4× MSAA.
The [tests](../demos/adaptive/src/tests.rs) exercise touch input and keyboard
navigation without a window.

The [Android demo](android.md) uses the same Rust view and a native
Vulkan surface. The Android host handles system insets, the soft keyboard,
clipboard and surface recreation on resume. To package both ARM64 and x86_64
with the Android SDK, NDK and `cargo-apk` installed, run
`cargo apk build -p zest-android --lib`.

An [experimental iOS host](ios.md) uses UIKit, Metal and the same
`zest-adaptive` entry point. Use `bash demos/adaptive/ios/build-simulator.sh`
on macOS with the simulator target installed. The iOS code has been
cross-compiled. Runtime behavior still needs verification on Apple hardware.
