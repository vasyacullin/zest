# Zest 🍋 Rust GUI library for desktop, mobile and WebGPU

**English** · [Русский](docs/ru/README.md) · [简体中文](docs/zh-CN/README.md) · [Español](docs/es/README.md) · [日本語](docs/ja/README.md) · [Português (Brasil)](docs/pt-BR/README.md)

**Zest** (`zest-ui` on crates.io) pairs immediate-mode Rust widgets with retained layout and a [wgpu renderer](crates/zest-gpu). Describe a view in a closure. Keep your application data in Rust and let Zest remember focus, scrolling and layout between frames.

[Quick start](docs/quickstart.md) · [Documentation](docs/index.md) · [crates.io](https://crates.io/crates/zest-ui) · [API on docs.rs](https://docs.rs/zest-ui/latest/zest/) · [Choosing Zest](docs/choosing-zest.md)

<p align="center">
  <a href="docs/gallery.png"><img src="docs/gallery.png" width="49%" alt="Zest Gallery with an interactive waveform and controls"></a>
  <a href="docs/workbench.png"><img src="docs/workbench.png" width="49%" alt="Material Lab with a live 3D preview, table and inspector"></a>
  <br>
  <a href="docs/studio-theme.png"><img src="docs/studio-theme.png" width="49%" alt="Studio theme editor with a live preview of controls"></a>
  <a href="docs/adaptive.png"><img src="docs/adaptive.png" width="49%" alt="Field journal with a note list and illustrated entry"></a>
</p>

## What can I build with Zest?

- **An editor with dockable panels.** Combine [editable grids, undo and docking](docs/extras.md) with a [live 3D viewport](docs/demos.md#material-lab). Press F12 to inspect a widget or [record and replay input](docs/devtools.md#recording-a-scenario).
- **An overlay for a wgpu app.** Reuse your device and queue, then [draw the UI in your render pass](docs/widgets.md#embed-in-a-wgpu-application). Use [WESL shaders](docs/devtools.md#wesl-materials) for custom materials.
- **A form you can test in CI.** Use the same view to [type, click and check the result without a window or GPU](docs/quickstart.md#test-the-form-without-a-window).

## Run a demo

Install **Rust 1.95+**. Clone Zest and run the gallery from the repository root.

```sh
git clone https://github.com/vasyacullin/zest.git
cd zest
cargo run -p zest-gallery --locked
```

Open **Gradients**, move a color stop and choose **Copy Rust**. Paste the generated fill into [a gradient panel](docs/quickstart.md#gradients). Open **Source** to see the code behind the page. On an Intel Mac with a Metal compiler error, see the [macOS notes](docs/quickstart.md#metal-on-intel-macs).

| Command | Try it |
| --- | --- |
| `cargo run --example dashboard --features desktop,extras --locked` | Resize the [latency dashboard](examples/dashboard.rs), switch time ranges and inspect individual samples. |
| `cargo run --example build_history --features desktop --locked` | Expand entries in a [100,000-row build history](examples/build_history.rs) and jump to the open record. |
| `cargo run -p zest-gallery --locked -- --page menus` | Navigate [nested menus](docs/demos.md#nested-menus) by keyboard or touch. |
| `cargo run -p zest-gallery --locked -- --page gradients` | [Edit and export](docs/demos.md#gradient-editor) a linear, radial or conic gradient. |
| `cargo run -p zest-gallery --locked -- --page layers` | [Fade overlapping shapes together](docs/demos.md#layer-mixer) in a vector landscape. |
| `cargo run -p zest-gallery --example studio --features studio --locked` | Try code completion and preview a theme in [Studio](docs/demos.md#studio). |
| `cargo run -p zest-gallery --example dock_windows --locked` | [Drag tabs between windows](docs/demos.md#two-window-docking) and restore the layout. |
| `cargo run -p zest-workbench --locked` | Search 100,000 materials and edit a live 3D preview. |
| `cargo run -p zest-adaptive --locked` | Resize the journal to switch between desktop and [phone](docs/android.png) layouts. |

## Build an app

Run `cargo new hello-zest` outside the checkout, then `cd hello-zest`. Add the dependency under the existing `[dependencies]` heading in `Cargo.toml`. The package is `zest-ui` and the import is `zest`.

```toml
zest = { package = "zest-ui", version = "0.3.0", features = ["desktop"] }
```

Replace `src/main.rs` with this counter and run `cargo run`.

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

Click **Add one** to see **Count 1**. Omit `.with_native_theme(true)` to keep your own [theme](docs/themes.md#platform-appearance). Zest draws its controls using platform colors, fonts and sizing where available.

The `desktop` feature includes `widgets` and re-exports [`#[derive(Inspect)]`](docs/extras.md#inspecting-data-and-editing-code) through the prelude. See [local builds](docs/reference.md#start-an-app), [Cargo features](docs/reference.md#choose-a-feature-set) and upgrades from [0.2](docs/reference.md#upgrading-from-02) or [0.1](docs/reference.md#upgrading-from-01).

## Platform examples

| Platform | What to try |
| --- | --- |
| [Windows, macOS and Linux](docs/demos.md#studio) | Run Studio with `-- --theme` to open the theme editor or `-- --classic` for the default Zest theme. |
| [Android](docs/android.md#native-editor-and-talkback) | Build the journal with native text selection and TalkBack. Add `-NativeTheme` to follow system colors and font scale. |
| [WebAssembly and WebGPU](demos/webgpu/README.md) | Mix colors in [Ink study](docs/webgpu.png), export CSS and use `?theme=system` to follow browser colors. |
| [iOS (experimental)](docs/ios.md) | Build for Simulator on macOS. Text selection and VoiceOver still need testing on a physical device. |

## CPU frame benchmarks

For the two canvas scenes below, Zest prepared frames in less CPU time at p50 than GPUI and gpui-fast. The button results vary by workload. dear-imgui-rs had the lowest p50 in all five scenes. See [how to compare these libraries](docs/choosing-zest.md#how-does-zest-compare-with-gpui-gpui-fast-and-dear-imgui-rs).

The first two scenes draw a grid on a canvas. The other three lay out 240 clickable color swatches. Each cell shows **p50 / p95 in microseconds** to prepare one frame on the CPU. Lower is faster.

| CPU frame, µs (p50 / p95) | Zest | GPUI | gpui-fast | dear-imgui-rs |
| --- | ---: | ---: | ---: | ---: |
| Canvas, 1,200 rectangles | 240.4 / 270.1 | 861.2 / 909.3 | 499.4 / 529.7 | 115.4 / 127.2 |
| Canvas, 4,800 rectangles | 516.4 / 935.4 | 3752.5 / 3901.3 | 2034.2 / 2138.2 | 429.1 / 468.9 |
| 240 buttons, new colors | 1662.2 / 1934.4 | 1755.3 / 1906.3 | 1584.6 / 1704.6 | 147.0 / 160.9 |
| 240 buttons, changing widths | 2228.4 / 2553.8 | 2244.9 / 2400.7 | 2144.2 / 2276.2 | 146.2 / 159.8 |
| 240 buttons, advancing one row | 1883.0 / 2201.1 | 1814.1 / 1923.8 | 1692.3 / 1813.6 | 147.6 / 159.5 |

We ran release builds of Zest 0.3.0, GPUI 0.3.0, gpui-fast 0.1.24 and dear-imgui-rs 0.24.0 with Rust 1.100.1 (x64 MSVC) on an Intel Core i7-6950X running Windows 11 Pro (build 26220, High Performance). Each scene uses 800 × 600 pixels at 100% scale. We report the median of each percentile across eight runs of 500 frames after 80 warmup frames per run.

**Host load matters.** All four binaries ran sequentially on the same logical processor (CPU 10, Above Normal priority) while other builds were running. Average host CPU utilization was 100%. Treat small differences with caution.

The adapters check the same rectangle positions, sizes and colors. They produce different CPU outputs, from display lists to triangle data. These times exclude text, GPU rendering and presentation. They do not predict FPS.

[Methodology and commands](benchmarks/README.md) · [80,000 frame times](benchmarks/windows-x64.csv) · [Zest with text and input](docs/performance.md#widget-frames)

## Guides

- [All guides by task](docs/index.md) · [Widgets](docs/widgets.md) · [Demos and shortcuts](docs/demos.md) · [Inspector and replay](docs/devtools.md)
- [Themes](docs/themes.md) · [Vector drawing](docs/paths.md) · [Editor tools](docs/extras.md) · [Accessibility](docs/accessibility.md)
- [Embedded windows](crates/zest-immediate) · [Web DOM adapter](crates/zest-web) · [Development checklist](docs/checklist.md)

## Share a demo

Save a PNG of the gradient editor without opening a window. The [gallery capture commands](docs/demos.md#component-gallery) also accept a theme file. Share the screenshot with the Rust snippet or JSON preset and the command to reproduce it. [Report a bug](https://github.com/vasyacullin/zest/issues/new) with your OS, GPU, Zest version and a minimal example.

```sh
cargo run -p zest-gallery --locked -- --page gradients --scale 2 --capture target/gradients.png
```

[Apache-2.0](LICENSE) · [Font licenses](assets/fonts/README.md)
