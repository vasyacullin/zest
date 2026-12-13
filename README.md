# Zest 🍋

Zest is a Rust UI library for native apps and tools. Build views with closures.
Zest keeps focus, scroll positions and layout between frames. The renderer uses
[wgpu](crates/zest-gpu) and [WESL shaders](crates/zest-gpu/src/shaders).

[Быстрый старт на русском](docs/quickstart-ru.md) · [Widgets](docs/widgets.md) · [Embed in wgpu](docs/widgets.md#embed-in-a-wgpu-application) · [API reference](docs/reference.md)

<p align="center">
  <a href="docs/gallery.png"><img src="docs/gallery.png" width="49%" alt="Gallery with an interactive waveform and controls"></a>
  <a href="docs/workbench.png"><img src="docs/workbench.png" width="49%" alt="Material Lab with a live 3D preview, table and inspector"></a>
  <br>
  <a href="docs/colors.png"><img src="docs/colors.png" width="49%" alt="Color picker with a live sunset palette"></a>
  <a href="docs/adaptive.png"><img src="docs/adaptive.png" width="49%" alt="Field journal with a note list and illustrated entry"></a>
</p>

## Run a demo

Use **Rust 1.95+** from the repository root.

| Command | Try it |
| --- | --- |
| `cargo run -p zest-gallery --locked` | Explore eight pages of controls. Open **Source** to see the Rust code. |
| `cargo run -p zest-workbench --locked` | Dock panels, search 100,000 materials and edit a live 3D preview. |
| `cargo run -p zest-adaptive --locked` | Resize the journal to switch between desktop and [phone](docs/android.png) layouts. |

## Build an app

Add Zest to `Cargo.toml` using the path to your checkout.

```toml
[dependencies]
zest = { path = "../zest", features = ["desktop"] }
```

```rust
use zest::prelude::*;

fn main() -> zest::desktop::Result {
    let mut count = 0;
    run("Counter", move |ui| {
        if ui.button("Add one").clicked() {
            count += 1;
        }
        ui.label(format!("Count {count}"));
    })
}
```

## Guides

- [Demos and shortcuts](docs/demos.md) · [Cargo features](docs/reference.md#choose-a-feature-set) · [Performance](docs/performance.md)
- [Themes](docs/themes.md) · [Vector drawing](docs/paths.md) · [Editor tools](docs/extras.md) · [Accessibility](docs/accessibility.md)
- [Android](docs/android.md) · [iOS (experimental)](docs/ios.md) · [Embedded windows](crates/zest-immediate) · [Web adapter](crates/zest-web)

[Apache-2.0](LICENSE) · [Font licenses](assets/fonts/README.md)
