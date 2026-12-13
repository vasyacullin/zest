# Zest demos

[Studio](#studio) · [Two-window docking](#two-window-docking) · [Component gallery](#component-gallery) · [Material Lab](#material-lab) · [Field journal](#adaptive-field-journal) · [Back to Zest](../README.md)

## Studio

```sh
cargo run -p zest-gallery --example studio --features studio --locked
```

<p align="center">
  <a href="studio-source.png"><img src="studio-source.png" width="49%" alt="Rust source, editable properties and a glass preview in Studio"></a>
  <a href="studio-theme.png"><img src="studio-theme.png" width="49%" alt="Theme editor with live previews of controls"></a>
</p>

[Studio](../demos/gallery/examples/studio.rs) follows the system appearance.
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

See the [WebGPU demo](../demos/webgpu) for a browser build.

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

Use Rust 1.95 or newer. From the repository root, open the interactive gallery.

```sh
cargo run -p zest-gallery --locked
```

Drag the waveform marker, edit a multilingual note, navigate 100,000 keyed rows,
adjust a Bézier curve, sample a texture or open a dialog. On **Canvas**, play
and reverse the edited timing curve or switch to a spring. On **Dialogs**,
open **Actions** or right-click the workspace name. **Source** displays
the running example's Rust file. **Inspect** shows controls, bounds, focus and
work done in the previous frame. Try light, dark or high contrast in the sidebar.
Use Ctrl+K to search commands, Ctrl+1 through Ctrl+8 to jump to a page and
Ctrl+Shift+I to inspect it. On macOS use Command for these shortcuts.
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

## Material Lab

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
