# Your first Rust app with Zest

[Zest](../README.md) · [Documentation](index.md) · **English** · [Русский](quickstart-ru.md) · [简体中文](zh-CN/quickstart.md) · [Español](es/quickstart.md) · [日本語](ja/quickstart.md) · [Português (Brasil)](pt-BR/quickstart.md)

**On this page** · [Try the library](#try-the-library) · [Create a window](#create-a-window) · [Test the form without a window](#test-the-form-without-a-window) · [Embed in an existing renderer](#embed-in-an-existing-renderer) · [Further reading](#further-reading)

## Try the library

[Metal on Intel Macs](#metal-on-intel-macs) · [Inspector and benchmarks](#inspector-and-benchmarks) · [Nested menus](#nested-menus) · [Gradients](#gradients) · [Layers and opacity](#layers-and-opacity) · [System appearance](#system-appearance) · [Launch on Windows](#launch-on-windows)

With Rust 1.95 or newer, run one of these applications from the repository root.

| Command | Try it |
| --- | --- |
| `cargo run -p zest-gallery --locked` | Open **Colors**, change a sunset color and select **Source** to see the code for the page. |
| `cargo run -p zest-gallery --example settings --locked` | In Zest settings, try a [light](settings-light.png) or [dark](settings-dark.png) theme, an accent color and a control size. |
| `cargo run -p zest-gallery --locked -- --page menus` | Open a [nested menu](menus.png) and change the drawing from the top bar or sidebar. |
| `cargo run -p zest-gallery --locked -- --page gradients` | Edit a [gradient](gradients.png) and choose **Copy Rust** to copy the fill code. |
| `cargo run -p zest-gallery --locked -- --page layers --samples 4` | In the [layer mixer](layers.png), select **Boats** and lower the opacity of the sailboats. |
| `cargo run -p zest-gallery --example studio --features studio --locked` | Edit a cell in **Editions**, try completion in **Source**, then adjust a theme in **Appearance** and save it as JSON. |
| `cargo run -p zest-workbench --locked` | Rotate the model in **Viewport**, edit a material and drag a tab to the edge of the adjacent panel. |
| `cargo run -p zest-adaptive --locked` | Add a journal entry and resize the window. Below 780 logical pixels wide, the list and entry open separately. |

In the gallery, Ctrl+K opens commands, Ctrl+Shift+T the theme editor and Ctrl+Shift+I the widget inspector. On macOS use Command in place of Ctrl. Journal changes last until the process exits.

### Metal on Intel Macs

On some Intel Macs running macOS 15, Metal device creation fails with `Parent device is lost`. If the `wgpu` log contains `invalid value 'metal3.2'`, launch the gallery from the repository root using Python 3.

```sh
python3 tools/metal31.py run -p zest-gallery --locked
python3 tools/metal31.py run -p zest-gallery --example settings --locked
```

The [script](../tools/metal31.py) selects Metal Shading Language 3.1 on Intel Macs running macOS 15 in a local copy of `wgpu-hal 30.0.1` under `target`. The override applies only to this Cargo invocation. The gallery runs on a Radeon R9 M370X, but the Workbench 3D preview can reset the GPU. Intel Iris Pro may encounter a separate Metal compiler error.

### Inspector and benchmarks

Press **F12** in any standard Zest host window to open the [inspector](devtools.md). Enable mouse picking and click a widget. To try Zest in a browser, see the [WebGPU example](../demos/webgpu/README.md).

The [benchmark table](../README.md#cpu-frame-benchmarks) compares Zest, GPUI, gpui-fast and dear-imgui-rs on the same five scenes. It shows CPU frame preparation time in microseconds. Use the [method and commands](../benchmarks/README.md) to repeat the test on your machine.

### Nested menus

Press Ctrl+M to open **Menus**. In the top bar, choose **Design → Petals → Count → 8 petals**. In the vertical menu, choose **Palette → Cool → Tide**. You can also right-click the drawing to access the commands.

Use `ui.menu_bar` for a horizontal bar and `ui.vertical_menu` for a vertical list. Both accept the same `MenuItem` tree. Nested branches also work in `ui.menu_button` and `ui.context_menu`.

```rust
use zest::prelude::*;

fn commands() -> [MenuItem<&'static str>; 2] {
    [
        MenuItem::submenu("File", [
            MenuItem::submenu("Export", [
                MenuItem::new("PNG", "png"),
                MenuItem::new("SVG", "svg"),
            ]),
            MenuItem::separator(),
            MenuItem::new("Save", "save").hint("Ctrl+S"),
        ]),
        MenuItem::new("Help", "help"),
    ]
}

fn menus(ui: &mut Ui<'_>) -> Option<&'static str> {
    let top = ui.menu_bar(commands());
    let side = ui.panel(Panel::column().width(200.), |ui| ui.vertical_menu(commands()));
    top.or(side)
}
```

Press F10 to focus the top menu. Move left and right with the arrow keys. In the [side menu](menus-vertical.png), use Up and Down. Enter or Space opens a branch or selects a command. Right opens the next level. Escape goes back one level. On a [narrow screen](menus-touch.png), tap the arrow next to the parent label to go back. `.checked(true)` shows a check mark. `.hint("Ctrl+S")` displays a hint. Register the shortcut separately with `Shortcut`.

If the application draws its UI in its own wgpu pass, try the [`zest-immediate` menus](reference.md#choosing-a-menu-api). Nest `ui.menu` calls inside `ui.menu_bar` and `ui.vertical_menu` and handle selections with `ui.menu_item`.

[Gallery source](../demos/gallery/src/menus.rs) · [Headless menu test](widgets.md#nested-menus)

### Gradients

Press **Ctrl+9** in the gallery. Drag a stop or select it and tap a new position on the track. Shift-click adds a stop with the sampled color. Page Up and Page Down switch stops. The arrows move a stop by 1%, or 10% with Shift. Disable **Layers** to see the fill without the circles.

**Copy Rust** copies a `let fill = …` declaration. Paste it in your window callback before `ui.gradient_panel` to fill the panel. Here is a linear gradient with three colors.

```rust
use zest::prelude::*;

fn preview(ui: &mut Ui<'_>) {
    let fill = Gradient::angled(35_f32.to_radians(), [
        (0., Color::rgb(0x2a166c)),
        (0.4, Color::rgb(0x11d6d1)),
        (1., Color::rgb(0xffec99)),
    ]);
    let panel = Panel::column().height(120.).radius(14.);
    ui.gradient_panel(panel, &fill, |_| {});
}
```

The [GradientEditor example](widgets.md#editing-gradients) shows how to add a track and a color picker for the selected stop.

### Layers and opacity

Press **Ctrl+0** in the gallery. Select **Scene** to adjust the whole landscape or **Sky**, **Peaks** or **Boats** for a group. Change opacity, saturation, brightness and contrast. Toggle **Original** to see the starting view while keeping your settings. **Copy Rust** copies the selected layer's parameters.

To dim a panel of text and buttons, apply the effect to the group. Overlapping elements are drawn together first. Zest then composites the image at the requested opacity.

```rust
use zest::prelude::*;

fn preview(ui: &mut Ui<'_>) {
    let layer = Layer::opacity(0.7).saturation(0.3);
    let panel = Panel::column().padding(16.).background(Color::rgb(0x31498a));
    ui.layer_panel(panel, layer, |ui| {
        ui.add(Label::new("Preview").color(Color::WHITE));
    });
}
```

Use `ui.set_layer(&response.id, layer)` on an existing widget. On a canvas, use `p.with_layer(layer, |p| …)` or `p.with_opacity(0.5, |p| …)`. Opacity ranges from 0 to 1. Even at zero, widgets keep their space, focus and input handling. Wrap them in `ui.enabled(false, |ui| …)` to disable interaction.

### System appearance

Zest keeps the app theme by default. To use platform colors, fonts and control sizes, opt in per window. With version 0.3.0 from crates.io, use `.with_native_theme(true)`. The next snippet uses the new API from the local checkout. If a system font is missing, Zest falls back to its bundled fonts.

```rust
use zest::prelude::*;

fn main() -> zest::desktop::Result {
    let options = WindowOptions::new("Notes").with_platform_style(PlatformStyle::Native);
    run_with(options, Context::new(), |ui| {
        ui.heading("Notes");
        if ui.button("Close").clicked() {
            ui.close();
        }
    })
}
```

On macOS the window uses the system frame. Zest reads colors, font size and accessibility preferences from AppKit and draws the widgets on the GPU. On any platform, set `ctx.theme = Theme::macos(false)` for a light preview or use `Theme::macos(true)` for dark.

In the [settings example](../demos/gallery/examples/settings.rs), press ⌘F, type “шрифт” and press Enter. Use ⌘1–⌘5 to switch sections. Changes apply only to that window until you close it.

`.with_native_theme(true)` still enables system appearance. Studio starts in this mode and keeps the system title bar and window buttons on macOS. Append `-- --classic` to compare the default Zest theme and title bar. See the [theme guide](themes.md).

### Launch on Windows

Build the three main demos without a console to launch them by double-clicking in Windows Explorer. With Cargo defaults the `.exe` files appear under `target/release`.

```sh
cargo build --release --locked -p zest-gallery -p zest-workbench -p zest-adaptive --features windows-gui
```

## Create a window

Outside the checkout run `cargo new hello-zest` and enter the `hello-zest` directory. Add [`zest-ui` from crates.io](https://crates.io/crates/zest-ui) under `[dependencies]` in `Cargo.toml`.

```toml
zest = { package = "zest-ui", version = "0.3.0", features = ["desktop"] }
```

To develop against a local checkout next to `hello-zest`, use a path dependency instead.

```toml
zest = { path = "../zest", features = ["desktop"] }
```

Replace `src/main.rs` with the code below. If you translate the labels, check [font coverage](../assets/fonts/README.md). Use `Context::with_fonts(&[font_bytes, fallback_bytes])` with `run_with` to supply your own fonts.

```rust
use zest::prelude::*;

#[derive(Default)]
struct Form {
    name: TextBuffer,
    greeting: String,
}

impl Form {
    fn show(&mut self, ui: &mut Ui<'_>) {
        ui.heading("Welcome");
        let field = ui.add(
            TextEdit::new(&mut self.name)
                .named("Name")
                .placeholder("What is your name?"),
        );
        let name = self.name.text().trim();
        let greet = ui.add_enabled(!name.is_empty(), Button::new("Say hello").primary());
        if !name.is_empty() && (field.submitted() || greet.clicked()) {
            self.greeting = format!("Hello, {name}!");
        }
        ui.label(&self.greeting);
    }
}

fn main() -> zest::desktop::Result {
    let mut form = Form::default();
    run("My app", move |ui| form.show(ui))
}
```

Run `cargo run`. Enter a name and press Enter or click the button. The button stays disabled while the field is empty. `Form` holds the data between frames. Zest retains widget state, focus, scrolling and layout results. Give rows that can be reordered or filtered a stable key with `ui.add_keyed` or `ui.push_id`.

## Test the form without a window

Add this test to the end of the same file and run `cargo test`. It exercises the same controls without a graphics device.

```rust
#[test]
fn greeting() -> Result<(), zest::widgets::testing::TestError> {
    use zest::widgets::testing::{Harness, Query};

    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(360., 300.),
        Form::default(),
        Form::show,
    )?;
    app.find(Query::new().named("Name"))?.type_text("Lena")?;
    app.find_visible(Query::new().named("Say hello"))?.tap()?;
    assert_eq!(app.state.greeting, "Hello, Lena!");
    Ok(())
}
```

## Embed in an existing renderer

Enable `features = ["widgets", "gpu"]` and use `zest::gpu::wgpu`. Call `Renderer::from_device` with your device, queue and color target format. Pass the renderer to `FrameRenderer::new`. Build the frame with `Context::frame`, call `FrameRenderer::bundle` and execute the resulting `RenderBundle` inside your render pass. See the [integration guide](widgets.md#embed-in-a-wgpu-application) and [GPU check](../demos/gallery/src/gpu_checks.rs).

If a texture inside a layer changes every frame, call `FrameRenderer::prepare_bundle` once. Then call `prepared.encode(&mut encoder)` each frame after updating the texture and before starting the main pass. In that pass run the returned bundle with `pass.execute_bundles([bundle])`. With `FrameRenderer::bundle`, the layer contents are fixed at recording time.

In the embedded `zest-immediate` module, both `Ui` and `DrawListMut` provide `with_layer` and `with_opacity`. The effect applies to commands in the selected list. Use `WgpuRenderer::prepare_draw_data` for changing textures in a group.

UI shaders live in [WESL modules](../crates/zest-gpu/src/shaders). The linked modules compile to WGSL in Cargo's `OUT_DIR`. For a custom pass, see the [material shader](../demos/workbench/src/shaders) and [pipeline setup](../demos/workbench/src/gpu.rs).

## Further reading

- [Widgets, animation, input and virtual lists](widgets.md)
- [Themes and live reload from JSON](themes.md)
- [Vector graphics and transforms](paths.md)
- [Commands, history, tables and panels](extras.md)
- [Measuring performance](performance.md)
- [Desktop accessibility](accessibility.md)
- [Android](android.md) and [experimental iOS support](ios.md)
