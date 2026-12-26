# Zest UI development checklist

[Zest](../README.md) · [Documentation](index.md) · **English** · [Русский](../todo.md) · [简体中文](zh-CN/checklist.md) · [Español](es/checklist.md) · [日本語](ja/checklist.md) · [Português (Brasil)](pt-BR/checklist.md)

**On this page** · [1. Developer tools](#1-developer-tools) · [2. New components](#2-new-components) · [3. CSS-like styling](#3-css-like-styling) · [4. Rendering and effects](#4-rendering-and-effects) · [5. Features for editors](#5-features-for-editors) · [6. Platforms](#6-platforms)

## 1. Developer tools

- [x] Move the [Gallery inspector](../demos/gallery/src/demo.rs) into the library and open it with [F12](devtools.md).
- [x] Pick a widget with the mouse and highlight its bounds on screen.
- [x] Show the ECS tree, widget ID, styles, dimensions and focus state.
- [x] Add graphs of frame time, CPU and GPU load and memory use.
- [x] Highlight redrawn areas and show what triggered the redraw.
- [x] Add a texture atlas viewer.
- [x] [Record and replay](devtools.md#recording-a-scenario) user actions to retest scenarios.

## 2. New components

- [x] Support **[multi-level menus](quickstart.md#nested-menus)** with a horizontal bar, vertical list, submenus, context menus, keyboard navigation and a back action on narrow screens.
- [x] Extend the **[`DataGrid`](extras.md#editable-grids-and-dates)** [virtual table](../crates/zest-extras/src/table.rs) with editable cells, column reordering and filters.
- [x] Add syntax highlighting, line numbers and autocompletion to **[`CodeEditor`](extras.md#inspecting-data-and-editing-code)**.
- [x] Add a calendar to **`DatePicker`** for selecting a date or range.
- [x] Add animated notifications with **`Toast`**.
- [x] Support formatting and links on individual spans in **`RichText`**.
- [x] Add interactive plots and charts with **`Plot`**.
- [x] Connect **`FileDialog`** to system file and folder pickers.
- [x] Edit color stops in **[`GradientEditor`](widgets.md#editing-gradients)** with a mouse, touch or keyboard and [export code from Gallery](demos.md#gradient-editor).

## 3. CSS-like styling

- [x] Chain methods to set the background, corner radius, padding, shadow and transitions.
- [x] Support [CSS Grid](widgets.md#grid-and-styled-controls) alongside Flexbox.
- [x] Allow themes to override individual component styles.
- [x] Build a visual theme editor using [live reload](themes.md#live-reload).

Button styling example

```rust
ui.add(
    Button::new("Save")
        .bg(Color::rgb(0x0067c0))
        .rounded(12.0)
        .padding(16.0)
        .shadow(Shadow::medium())
        .transition(150),
);
```

## 4. Rendering and effects

- [x] Add [image loading](widgets.md#panels-images-and-effects) for PNG, JPEG, WebP and SVG.
- [x] Implement gradients, background blur and glass panels.
- [x] Support [linear, radial and conic fills](paths.md#multi-stop-gradients) with multiple colors, hard stops and repetition.
- [x] Add [group opacity and color filters](paths.md#isolated-layers) to drawing, panels and embedded windows. Check [layers in Gallery](demos.md#layer-mixer) and texture updates inside the application's render pass.
- [x] Support rotated and scaled widgets and account for the transforms when handling input.
- [x] Allow components to use custom [WESL shaders](devtools.md#wesl-materials).
- [x] Profile GPU time at each stage of a frame.
- [x] Repeat [scroll measurements without background builds](performance.md#scroll-without-background-builds). With caching, p95 fell from 0.396 to 0.333 ms and from 0.397 to 0.334 ms across the two series. The [initial slowdown](performance.md#example-results) did not recur.

## 5. Features for editors

- [x] Save and restore the layout, sizes and active tabs of [docked panels](extras.md#split-panes-and-docking).
- [x] Support [dragging tabs between windows](demos.md#two-window-docking).
- [x] Add a common drag-and-drop API for transferring data between widgets.
- [x] Implement `#[derive(Inspect)]` to generate property inspectors for Rust structs automatically.

Property inspector example

```rust
#[derive(Inspect)]
struct Material {
    color: Color,
    roughness: f32,
    metallic: f32,
    enabled: bool,
}

ui.inspect(&mut material);
```

## 6. Platforms

- [x] **[Native theme](quickstart.md#system-appearance)** — let developers enable system colors, fonts and control styling for the current platform with `WindowOptions::with_native_theme(true)`. Keep the app's theme by default.
- [x] **[Web](../demos/webgpu/README.md)** — build a complete Zest browser app with WebAssembly and WebGPU.
- [x] **[Android](android.md)** — improve IME input and system text selection handles.
- [x] **Android** — connect TalkBack to the Zest accessibility tree.
- [x] **[iOS](ios.md)** — add system text selection and VoiceOver support.
- [ ] **iOS** — test input, selection and accessibility on a physical device. Deferred at the user's request.
- [x] **[Desktop](widgets.md#window-chrome-and-desktop-services)** — add system menus, a tray icon and native notifications.
- [x] **Desktop** — support custom window title bars.
