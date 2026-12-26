# Zest UI documentation for Rust developers

[Zest](../README.md) · **English** · [Русский](ru/index.md) · [简体中文](zh-CN/index.md) · [Español](es/index.md) · [日本語](ja/index.md) · [Português (Brasil)](pt-BR/index.md)

Build a desktop app, add controls to an existing wgpu renderer or run a view in a headless test. The guides cover Zest 0.3.0 with Rust 1.95 or newer. Install [`zest-ui`](https://crates.io/crates/zest-ui) and import it as `zest`.

## Start here

| I want to… | Start with | Then try |
| --- | --- | --- |
| See a working app | [Gallery, Studio and Material Lab](demos.md) | [Run the browser demo](../demos/webgpu/README.md) |
| Build my first window | [A counter](../README.md#build-an-app) | [A form and a headless test](quickstart.md#create-a-window) |
| Choose a Rust GUI library | [When Zest fits](choosing-zest.md) | [CPU comparison and raw samples](../benchmarks/README.md) |
| Upgrade or reduce dependencies | [Installation and migration](reference.md#start-an-app) | [Cargo feature table](reference.md#choose-a-feature-set) |

## Build and debug an interface

- [Widgets and layout](widgets.md) covers stable keys, focus, keyboard and touch input, menus, Flexbox, Grid and virtual lists.
- [Editor components](extras.md) covers commands, undo, data grids, code completion and docking across windows.
- [Themes](themes.md) explains system appearance, JSON files, live reload and visual editing.
- [Vector drawing](paths.md) covers Bézier paths, gradients, isolated layers and clipping.
- [Inspector and replay](devtools.md) explains how to pick a widget, inspect the texture atlas and replay an input trace.
- [Accessibility](accessibility.md) covers AccessKit, TalkBack and VoiceOver. Check [font coverage and licenses](../assets/fonts/README.md) before shipping.
- [Performance](performance.md) shows how to measure frame costs, text caching, scrolling and GPU work.

## Integrate with a host

- [Desktop windows](widgets.md#multiple-windows) · [Menus, tray and notifications](widgets.md#window-chrome-and-desktop-services) · [Headless testing](widgets.md#drive-an-app-without-a-window)
- [Embed in wgpu](widgets.md#embed-in-a-wgpu-application) · [Custom WESL materials](devtools.md#wesl-materials) · [Embedded menu API](reference.md#choosing-a-menu-api)
- [Android](android.md) · [iOS (experimental)](ios.md) · [WebAssembly and WebGPU](../demos/webgpu/README.md)

## Look up an API or contribute

- [Technical reference](reference.md) · [Rust API on docs.rs](https://docs.rs/zest-ui/latest/zest/) · [Source code](../src/lib.rs)
- [Development checklist](checklist.md) · [Checks](reference.md#more-examples-and-checks) · [Publishing the crates](publishing.md) · [License](../LICENSE)

Choose a language at the top of any guide to open the same page in translation. The examples keep Rust identifiers and demo labels so you can find them in the source.
