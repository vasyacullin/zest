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
| `cargo run -p zest-gallery --locked` | Explore the controls, change the [sunset palette](docs/colors.png) and open **Source** to see the Rust code. |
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
zest = { package = "zest-ui", version = "0.2.0", features = ["desktop"] }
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
and [upgrading from 0.1](docs/reference.md#upgrading-from-01).

## Platform examples

| Platform | What to try |
| --- | --- |
| [Windows, macOS and Linux](docs/demos.md#studio) | Run Studio with `-- --theme` to open the theme editor or `-- --classic` to start with Zest's default theme. |
| [Android](docs/android.md#native-editor-and-talkback) | Build the field journal with native text selection and TalkBack. Add `-NativeTheme` to follow Android colors and font scale. |
| [WebAssembly and WebGPU](demos/webgpu/README.md) | Mix colors in [Ink study](docs/webgpu.png), export CSS and use `?theme=system` to follow browser colors. |
| [iOS (experimental)](docs/ios.md) | Build the journal for the simulator on macOS. Text selection and VoiceOver still need testing on a physical device. |

## Guides

- [Demos and shortcuts](docs/demos.md) · [Cargo features](docs/reference.md#choose-a-feature-set) · [Performance](docs/performance.md) · [Inspector and replay](docs/devtools.md)
- [Themes](docs/themes.md) · [Vector drawing](docs/paths.md) · [Editor tools](docs/extras.md) · [Accessibility](docs/accessibility.md)
- [Embedded windows](crates/zest-immediate) · [Web DOM adapter](crates/zest-web) · [Development checklist](todo.md)

[Apache-2.0](LICENSE) · [Font licenses](assets/fonts/README.md)
