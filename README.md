# Zest 🍋

Zest is a Rust UI library for desktop, mobile and the web. Describe each view
with a closure. Zest keeps focus, scroll positions and layout between frames
and renders with [wgpu](crates/zest-gpu) and [WESL shaders](crates/zest-gpu/src/shaders).

[Быстрый старт на русском](docs/quickstart-ru.md) · [Widgets](docs/widgets.md) · [Embed in wgpu](docs/widgets.md#embed-in-a-wgpu-application) · [API reference](docs/reference.md)

<p align="center">
  <a href="docs/gallery.png"><img src="docs/gallery.png" width="49%" alt="Gallery with an interactive waveform and controls"></a>
  <a href="docs/workbench.png"><img src="docs/workbench.png" width="49%" alt="Material Lab with a live 3D preview, table and inspector"></a>
  <br>
  <a href="docs/studio-theme.png"><img src="docs/studio-theme.png" width="49%" alt="Studio theme editor with a live preview of controls"></a>
  <a href="docs/adaptive.png"><img src="docs/adaptive.png" width="49%" alt="Field journal with a note list and illustrated entry"></a>
</p>

## Run a demo

Use **Rust 1.95+** from the repository root.

| Command | Try it |
| --- | --- |
| `cargo run --example dashboard --features desktop,extras --locked` | Resize the [latency dashboard](examples/dashboard.rs), switch time ranges and inspect individual samples. |
| `cargo run --example build_history --features desktop --locked` | Expand entries in a [100,000-row build history](examples/build_history.rs) and jump to the open record. |
| `cargo run -p zest-gallery --locked` | Explore the controls, change the [sunset palette](docs/colors.png) and open **Source** to see the Rust code. |
| `cargo run -p zest-gallery --locked -- --page menus` | Try a [horizontal menu bar and vertical menus](docs/demos.md#nested-menus) with nested commands, keyboard navigation and touch. |
| `cargo run -p zest-gallery --locked -- --page gradients` | [Edit a gradient](docs/demos.md#gradient-editor), preview linear, radial and conic fills and copy the Rust code. |
| `cargo run -p zest-gallery --locked -- --page layers` | [Mix layers](docs/demos.md#layer-mixer) in a vector landscape. Fade overlapping shapes together and adjust their colors. |
| `cargo run -p zest-gallery --example studio --features studio --locked` | Edit a grid, try code completion and preview a theme in [Studio](docs/demos.md#studio). |
| `cargo run -p zest-gallery --example dock_windows --locked` | [Drag tabs between two windows](docs/demos.md#two-window-docking) and restore the saved layout. |
| `cargo run -p zest-workbench --locked` | Dock panels, search 100,000 materials and edit a live 3D preview. |
| `cargo run -p zest-adaptive --locked` | Resize the journal to switch between desktop and [phone](docs/android.png) layouts. |

Press **F12** in a desktop demo to [inspect a widget](docs/devtools.md),
highlight repainted regions or [record and replay input](docs/devtools.md#recording-a-scenario).

## Build an app

Add [`zest-ui`](https://crates.io/crates/zest-ui) to your application's
`Cargo.toml`. Import the library as `zest`.

```toml
[dependencies]
zest = { package = "zest-ui", version = "0.3.0", features = ["desktop"] }
```

```rust
use zest::prelude::*;

fn main() -> zest::desktop::Result {
    let mut count = 0;
    let window = WindowOptions::new("Counter").with_native_theme(true);
    run_with(window, Context::new(), move |ui| {
        if ui.button("Add one").clicked() {
            count += 1;
        }
        ui.label(format!("Count {count}"));
    })
}
```

[System appearance](docs/themes.md#platform-appearance) is optional per window.
Zest draws its controls using platform colors, fonts and sizing where available.
Omit `.with_native_theme(true)` to keep your application's theme.

The `desktop` feature includes `widgets` and re-exports
[`#[derive(Inspect)]`](docs/extras.md#inspecting-data-and-editing-code)
through the prelude. You can use it without adding a separate dependency.
See the feature guide for [local builds](docs/reference.md#start-an-app)
and [upgrading from 0.2](docs/reference.md#upgrading-from-02) or
[0.1](docs/reference.md#upgrading-from-01).

## Platform examples

| Platform | What to try |
| --- | --- |
| [Windows, macOS and Linux](docs/demos.md#studio) | Run Studio with `-- --theme` to open the theme editor or `-- --classic` to start with Zest's default theme. |
| [Android](docs/android.md#native-editor-and-talkback) | Build the field journal with native text selection and TalkBack. Add `-NativeTheme` to follow Android colors and font scale. |
| [WebAssembly and WebGPU](demos/webgpu/README.md) | Mix colors in [Ink study](docs/webgpu.png), export CSS and use `?theme=system` to follow browser colors. |
| [iOS (experimental)](docs/ios.md) | Build the journal for the simulator on macOS. Text selection and VoiceOver still need testing on a physical device. |

## CPU frame benchmarks

The first two scenes draw a grid on a canvas. The other three lay out 240
clickable color swatches. Each cell shows **p50 / p95 in microseconds** to
prepare one frame on the CPU. Lower is faster.

| CPU frame, µs (p50 / p95) | Zest | GPUI | gpui-fast | dear-imgui-rs |
| --- | ---: | ---: | ---: | ---: |
| Canvas, 1,200 rectangles | 240.4 / 270.1 | 861.2 / 909.3 | 499.4 / 529.7 | 115.4 / 127.2 |
| Canvas, 4,800 rectangles | 516.4 / 935.4 | 3752.5 / 3901.3 | 2034.2 / 2138.2 | 429.1 / 468.9 |
| 240 buttons, new colors | 1662.2 / 1934.4 | 1755.3 / 1906.3 | 1584.6 / 1704.6 | 147.0 / 160.9 |
| 240 buttons, changing widths | 2228.4 / 2553.8 | 2244.9 / 2400.7 | 2144.2 / 2276.2 | 146.2 / 159.8 |
| 240 buttons, advancing one row | 1883.0 / 2201.1 | 1814.1 / 1923.8 | 1692.3 / 1813.6 | 147.6 / 159.5 |

We ran release builds of Zest 0.3.0, GPUI 0.3.0, gpui-fast 0.1.24 and
dear-imgui-rs 0.24.0 with Rust 1.100.1 (x64 MSVC) on an Intel Core i7-6950X
running Windows 11 Pro (build 26220, High Performance). Each scene uses
800 × 600 pixels at 100% scale. We report the median of each percentile
across eight runs of 500 frames after 80 warmup frames per run.

**Host load matters.** All four binaries ran sequentially on the same logical
processor (CPU 10, Above Normal priority) while other builds were running.
Average host CPU utilization was 100%. Treat small differences with caution.

The adapters check the same rectangle positions, sizes and colors. They
produce different CPU outputs, from display lists to triangle data. These
times exclude text, GPU rendering and presentation. They do not predict FPS.

[Methodology and commands](benchmarks/README.md) · [80,000 frame times](benchmarks/windows-x64.csv) · [Zest with text and input](docs/performance.md#widget-frames)

## Guides

- [Demos and shortcuts](docs/demos.md) · [Cargo features](docs/reference.md#choose-a-feature-set) · [Performance](docs/performance.md) · [Inspector and replay](docs/devtools.md)
- [Themes](docs/themes.md) · [Vector drawing](docs/paths.md) · [Editor tools](docs/extras.md) · [Accessibility](docs/accessibility.md)
- [Embedded windows](crates/zest-immediate) · [Web DOM adapter](crates/zest-web) · [Development checklist](todo.md)

[Apache-2.0](LICENSE) · [Font licenses](assets/fonts/README.md)
