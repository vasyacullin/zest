# 用 Zest 创建第一个 Rust 应用

[Zest](README.md) · [文档](index.md) · [English](../quickstart.md) · [Русский](../quickstart-ru.md) · **简体中文** · [Español](../es/quickstart.md) · [日本語](../ja/quickstart.md) · [Português (Brasil)](../pt-BR/quickstart.md)

**本页内容** · [试用组件库](#试用组件库) · [创建窗口](#创建窗口) · [在无窗口环境中测试表单](#在无窗口环境中测试表单) · [嵌入现有渲染器](#嵌入现有渲染器) · [延伸阅读](#延伸阅读)

## 试用组件库

[Intel Mac 上的 Metal](#intel-mac-上的-metal) · [检查器和基准测试](#检查器和基准测试) · [多级菜单](#多级菜单) · [渐变](#渐变) · [图层与不透明度](#图层与不透明度) · [系统外观](#系统外观) · [在 Windows 上启动](#在-windows-上启动)

使用 Rust 1.95 或更高版本，在仓库根目录运行以下任一应用。

| 命令 | 操作 |
| --- | --- |
| `cargo run -p zest-gallery --locked` | 打开 **Colors**，修改晚霞配色，点击 **Source** 查看本页代码。 |
| `cargo run -p zest-gallery --example settings --locked` | 在 Zest 设置中选择[浅色](../settings-light.png)或[深色](../settings-dark.png)主题，调整强调色和控件大小。 |
| `cargo run -p zest-gallery --locked -- --page menus` | 打开[多级菜单](../menus.png)，通过顶部栏或侧栏修改图案。 |
| `cargo run -p zest-gallery --locked -- --page gradients` | 编辑[渐变](../gradients.png)，点击 **Copy Rust** 复制填充代码。 |
| `cargo run -p zest-gallery --locked -- --page layers --samples 4` | 在[图层混合器](../layers.png)中选择 **Boats**，降低帆船的不透明度。 |
| `cargo run -p zest-gallery --example studio --features studio --locked` | 在 **Editions** 中编辑单元格，在 **Source** 中试用代码补全，在 **Appearance** 中调整主题并保存为 JSON。 |
| `cargo run -p zest-workbench --locked` | 在 **Viewport** 中旋转模型，编辑材质，再将标签页拖到相邻面板的边缘。 |
| `cargo run -p zest-adaptive --locked` | 新建一篇日志并调整窗口宽度。宽度小于 780 逻辑像素时，列表和详情分开显示。 |

在组件库中，Ctrl+K 打开命令面板，Ctrl+Shift+T 打开主题编辑器，Ctrl+Shift+I 打开控件检查器。macOS 上用 Command 代替 Ctrl。退出进程后，日志更改会丢失。

### Intel Mac 上的 Metal

在运行 macOS 15 的部分 Intel Mac 上，创建 Metal 设备可能会失败并报告 `Parent device is lost`。如果 `wgpu` 日志中出现 `invalid value 'metal3.2'`，请在仓库根目录用 Python 3 启动组件库。

```sh
python3 tools/metal31.py run -p zest-gallery --locked
python3 tools/metal31.py run -p zest-gallery --example settings --locked
```

[脚本](../../tools/metal31.py)在 `target` 下的 `wgpu-hal 30.0.1` 本地副本中为 macOS 15 的 Intel Mac 选择 Metal Shading Language 3.1。该设置仅影响本次 Cargo 命令。Radeon R9 M370X 可以运行组件库，但 Workbench 的 3D 预览可能导致 GPU 重置。Intel Iris Pro 可能还会遇到另一种 Metal 编译错误。

### 检查器和基准测试

在任意标准 Zest 宿主窗口中按 **F12** 打开[检查器](devtools.md)。启用鼠标拾取并点击控件。要在浏览器中试用，请查看 [WebGPU 示例](webgpu.md)。

[基准测试表](README.md#cpu-帧耗时基准测试)对比 Zest、GPUI、gpui-fast 和 dear-imgui-rs 在相同五个场景中准备一帧的 CPU 耗时，单位为微秒。按[测试方法和命令](benchmarks.md)在本机复现。

### 多级菜单

按 Ctrl+M 打开 **Menus**。在顶部栏选择 **Design → Petals → Count → 8 petals**，在垂直菜单选择 **Palette → Cool → Tide**。右键点击图案也能访问这些命令。

横向菜单栏使用 `ui.menu_bar`，纵向列表使用 `ui.vertical_menu`。两者都接受同一棵 `MenuItem` 树。`ui.menu_button` 和 `ui.context_menu` 也支持嵌套分支。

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

按 F10 聚焦顶部菜单，左右方向键切换项目。在[侧边菜单](../menus-vertical.png)中用上下方向键。Enter 或空格打开分支或选择命令。右键展开下一级，Esc 返回上一级。在[窄屏](../menus-touch.png)上，点按父菜单名称旁的箭头即可返回。`.checked(true)` 显示勾号，`.hint("Ctrl+S")` 显示提示，实际快捷键需要用 `Shortcut` 单独注册。

应用在自己的 wgpu 通道中绘制界面时，可使用 [`zest-immediate` 菜单](reference.md#选择菜单-api)。在 `ui.menu_bar` 和 `ui.vertical_menu` 内嵌套调用 `ui.menu`，通过 `ui.menu_item` 处理选择。

[组件库源码](../../demos/gallery/src/menus.rs) · [无窗口菜单测试](widgets.md#嵌套菜单)

### 渐变

在组件库按 **Ctrl+9**。拖动色标，或选中色标后在色带上点按新位置。按住 Shift 点击会添加光标处的采样颜色。Page Up 和 Page Down 切换色标，方向键移动 1%，配合 Shift 移动 10%。关闭 **Layers** 可隐藏上方的圆形，仅查看填充。

**Copy Rust** 复制 `let fill = …` 声明。将它粘贴到窗口回调中的 `ui.gradient_panel` 之前即可填充面板。下面是三色线性渐变示例。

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

[GradientEditor 示例](widgets.md#编辑渐变)演示如何添加色带和所选色标的颜色选择器。

### 图层与不透明度

在组件库按 **Ctrl+0**。选择 **Scene** 调整整个风景，或选择 **Sky**、**Peaks**、**Boats** 调整单组图形。更改不透明度、饱和度、亮度和对比度。切换 **Original** 可查看原图并保留设置。**Copy Rust** 复制当前图层的参数。

要淡化带文本和按钮的面板，可对整组应用效果。Zest 先把相互重叠的元素绘制到一起，再按指定不透明度合成图像。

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

已有控件使用 `ui.set_layer(&response.id, layer)`。画布中可用 `p.with_layer(layer, |p| …)` 或 `p.with_opacity(0.5, |p| …)`。不透明度范围为 0 到 1。即使为零，控件仍占据布局空间、保持焦点并处理输入。用 `ui.enabled(false, |ui| …)` 包裹控件即可禁用交互。

### 系统外观

Zest 默认保留应用主题。要采用平台的配色、字体和控件尺寸，请按窗口启用该选项。crates.io 上的 0.3.0 版使用 `.with_native_theme(true)`。下例使用本地仓库的新 API。如果系统字体不可用，Zest 会回退到内置字体。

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

在 macOS 上，窗口使用系统边框。Zest 从 AppKit 获取颜色、字号和无障碍偏好，在 GPU 上绘制控件。在任意平台上，设置 `ctx.theme = Theme::macos(false)` 可预览浅色外观，使用 `Theme::macos(true)` 可预览深色外观。

在[设置示例](../../demos/gallery/examples/settings.rs)中按 ⌘F，输入「шрифт」并按 Enter。⌘1–⌘5 可切换分区。更改仅对该窗口有效，关闭窗口后失效。

`.with_native_theme(true)` 仍可启用系统外观。Studio 启动时采用系统样式，在 macOS 上保留系统标题栏和窗口按钮。追加 `-- --classic` 即可对比 Zest 默认主题和标题栏。详见[主题指南](themes.md)。

### 在 Windows 上启动

可以将三个主要示例构建为无控制台窗口版本，在 Windows 资源管理器中双击启动。Cargo 默认将 `.exe` 文件放在 `target/release` 下。

```sh
cargo build --release --locked -p zest-gallery -p zest-workbench -p zest-adaptive --features windows-gui
```

## 创建窗口

在仓库外运行 `cargo new hello-zest`，进入 `hello-zest` 目录。在 `Cargo.toml` 的 `[dependencies]` 中添加 [crates.io 上的 `zest-ui`](https://crates.io/crates/zest-ui)。

```toml
zest = { package = "zest-ui", version = "0.3.0", features = ["desktop"] }
```

如果用与 `hello-zest` 同级的本地仓库开发，请改用路径依赖。

```toml
zest = { path = "../zest", features = ["desktop"] }
```

用下方代码替换 `src/main.rs`。示例中的标签使用英文。若改为中文，请先检查[字体覆盖范围](fonts.md)，用 `Context::with_fonts(&[font_bytes, fallback_bytes])` 和 `run_with` 提供自己的字体。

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

运行 `cargo run`。输入姓名，按 Enter 或点击按钮。输入框为空时按钮不可用。`Form` 在帧之间保存数据。Zest 保留控件状态、焦点、滚动位置和布局结果。对可重排或筛选的行，用 `ui.add_keyed` 或 `ui.push_id` 设置稳定键。

## 在无窗口环境中测试表单

将测试添加到同一文件末尾并运行 `cargo test`。测试使用相同的控件，无需图形设备。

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

## 嵌入现有渲染器

启用 `features = ["widgets", "gpu"]` 并使用 `zest::gpu::wgpu`。用现有的设备、队列和颜色目标格式调用 `Renderer::from_device`，把渲染器传给 `FrameRenderer::new`。通过 `Context::frame` 构建一帧，调用 `FrameRenderer::bundle`，在自己的渲染通道中执行返回的 `RenderBundle`。详见[集成指南](widgets.md#嵌入-wgpu-应用)和 [GPU 检查](../../demos/gallery/src/gpu_checks.rs)。

如果图层内的纹理每帧都变化，先调用一次 `FrameRenderer::prepare_bundle`。之后每帧在更新纹理后、开启主通道前调用 `prepared.encode(&mut encoder)`，再在通道中用 `pass.execute_bundles([bundle])` 执行返回的命令包。使用 `FrameRenderer::bundle` 时，图层内容在录制时就已固定。

嵌入式模块 `zest-immediate` 的 `Ui` 和 `DrawListMut` 都提供 `with_layer` 和 `with_opacity`。效果作用于选定列表的命令。组内有动态纹理时使用 `WgpuRenderer::prepare_draw_data`。

界面着色器位于 [WESL 模块](../../crates/zest-gpu/src/shaders)中。链接后的模块编译为 WGSL，输出至 Cargo 的 `OUT_DIR`。自定义通道可参考[材质着色器](../../demos/workbench/src/shaders)和[管线创建代码](../../demos/workbench/src/gpu.rs)。

## 延伸阅读

- [控件、动画、输入与虚拟列表](widgets.md)
- [主题与 JSON 热重载](themes.md)
- [矢量图形与变换](paths.md)
- [命令、编辑历史、表格与面板](extras.md)
- [性能测量](performance.md)
- [桌面无障碍](accessibility.md)
- [Android](android.md) 和 [iOS 实验性支持](ios.md)
