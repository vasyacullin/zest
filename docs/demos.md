# Zest demos

[Component gallery](#component-gallery) · [Material Lab](#material-lab) · [Field journal](#adaptive-field-journal) · [Back to Zest](../README.md)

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
