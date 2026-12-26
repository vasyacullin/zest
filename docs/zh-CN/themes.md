# Zest 主题、系统外观与实时 JSON 编辑

[Zest](README.md) · [文档](index.md) · [English](../themes.md) · [Русский](../ru/themes.md) · **简体中文** · [Español](../es/themes.md) · [日本語](../ja/themes.md) · [Português (Brasil)](../pt-BR/themes.md)

**本页内容** · [平台外观](#平台外观) · [文件格式](#文件格式) · [热重载](#热重载) · [可视化编辑](#可视化编辑)

可选特性 `theme-files` 为 `Theme` 提供 JSON 导入和导出。需要原生窗口时再添加 `desktop`。用 [Orchard 预设](../../demos/gallery/themes/orchard.json)启动组件库，体验实时编辑。

```sh
cargo run -p zest-gallery --locked -- --theme-file demos/gallery/themes/orchard.json
```

在组件库打开时保存修改，或将本地 JSON 文件拖入窗口。选择内置配色即可停止监视。**Edit** 打开实时预览。选择强调色，或展开 **Custom color** 编辑饱和度、明度、色相和十六进制值。编辑器根据强调色的亮度选择深色或浅色按钮文字。**Copy JSON** 把完整主题复制到剪贴板。Esc 放弃预览，**Apply** 将更改保留在内存中。组件库不会改动原文件。

## 平台外观

使用 `PlatformStyle`、`apply_native_theme` 和 macOS 控件的示例需要本地仓库版本。若使用 crates.io 上的 `zest-ui` 0.3.0，请用 `WindowOptions::new("Notes").with_native_theme(true)` 启用系统样式。

平台样式按窗口启用。默认保留上下文的主题和字体。启用桌面特性后可这样启动窗口。

> **复制 Rust 示例。** 以 `# `（井号和空格）开头的行用于 rustdoc 测试。将主要逻辑复制到已有函数中时，沿用自己的错误处理方式。请保留 `#[derive(...)]` 等 Rust 属性。

```no_run
# #[cfg(feature = "desktop")] {
use zest::prelude::*;

let options = WindowOptions::new("Notes").with_platform_style(PlatformStyle::Native);
run_with(options, Context::new(), |ui| {
    ui.heading("Notes");
    ui.primary_button("Create");
})?;
# }
# Ok::<(), Box<dyn std::error::Error>>(())
```

原有的 `.with_native_theme(true)` 也能启用同一设置。`PlatformStyle::Classic` 会原样保留上下文。宿主在打开窗口时读取系统外观，并在支持的外观变化发生时更新主题。Zest 根据所得颜色、字体、间距和圆角半径自行绘制控件。Windows 使用 UISettings 并查找 Segoe UI。macOS 采用 AppKit 的颜色和字号。Linux 在可用时读取 GNOME 设置和 fontconfig。Android 使用系统字体缩放，在 API 31 及以上还使用系统调色板资源。iOS 通过 UIKit 获取外观信息。系统字体不可用时保留内置备用字体。

仅获取一次主题且不更换字体时调用 `zest::desktop::native_theme(dark)`。对嵌入式或离屏视图，使用 `zest::desktop::apply_native_theme(&mut ctx, dark)` 还可尝试加载系统字体。按钮的显式样式优先于组件默认值。运行 [Studio](demos.md#studio) 可体验编辑器并比较两种启动模式。

以 `-NativeTheme` 运行的 [Android 日志](android.md)会随系统模式切换而更新调色板和系统栏图标。

<p align="center">
  <img src="../android-native-light.png" width="32%" alt="Android 浅色主题下的日志">
  <img src="../android-native-dark.png" width="32%" alt="Android 切换到深色模式后的同一日志">
</p>

### macOS 控件

在 macOS 上，[设置示例](demos.md#macos-设置)使用系统窗口边框，读取 AppKit 颜色和字体度量、增强对比度与减弱动态效果设置。窗口重新获得焦点时宿主会检查变化。Zest 自行渲染控件、处理输入、焦点和无障碍树，无需 SwiftUI 视图层级。

在各平台用 `Theme::macos(false)` 预览浅色样式，或用 `Theme::macos(true)` 预览深色样式。控件包括紧凑按钮、行末开关、复选框、单选按钮、滑块、组合框和文本框。调用 `theme.with_accent(Color::rgb(0x0069da))` 可修改强调色，同时更新选区、焦点和前景色。

```rust
use zest::prelude::*;

let mut ctx = Context::new();
ctx.theme = Theme::macos(false);
let mut query = TextBuffer::new("");
let mut size = 1;
let mut icons = true;
ctx.frame(FrameInput::new(420., 220.), |ui| {
    ui.add(TextEdit::search(&mut query).named("Search").placeholder("Search"));
    ui.segmented("Size", &mut size, &["Small", "Medium", "Large"]);
    ui.switch(&mut icons, "Show icons");
})?;
# Ok::<(), zest::widgets::UiError>(())
```

`TextEdit::search` 使用常规编辑器，按 Enter 时报告 `submitted()`。绑定索引改变时 `ui.segmented` 报告 `changed()`。分段按钮获得焦点后，可用左右方向键、Home 或 End 改变选择。这两种控件也支持经典主题。

## 文件格式

每个文件必须包含 `"version": 1`。未指定的样式值继承自 `base`，可选 `light`（默认）、`dark` 或 `contrast`。版本 1 接受不超过 64 KiB 的 UTF-8 文件。未知字段或无效值会返回错误。

```rust
use zest::prelude::*;

let theme = Theme::from_json(r##"{
    "version": 1,
    "base": "dark",
    "colors": {
        "accent": "#74f0d4",
        "selection": "#369e8760",
        "on_accent": "#112921"
    },
    "components": {
        "button_background": "#305f53",
        "button_text": "#ffffff",
        "button_radius": 9,
        "button_padding": 12
    },
    "body": { "size": 15, "weight": 520 },
    "radius": 12,
    "transition_ms": 0
}"##)?;
assert_eq!(theme.colors.background, Theme::dark().colors.background);
assert_eq!(theme.colors.selection.0, [0x36, 0x9e, 0x87, 0x60]);
let export = theme.to_json()?;
assert_eq!(Theme::from_json(&export)?, theme);
# Ok::<(), zest::widgets::ThemeError>(())
```

| 样式项 | 取值 |
| --- | --- |
| `colors` | sRGB 字符串 `#RRGGBB` 或 `#RRGGBBAA`，透明度通道在末尾 |
| `body`, `heading`, `caption` | 字体的 `size` 为 1 到 128 逻辑像素，`weight` 为 1 到 1000 的整数 |
| `control_height` | 1 到 512 逻辑像素 |
| `gap` 和 `radius` | 0 到 512 逻辑像素 |
| `transition_ms` | 0 到 60000 毫秒，零表示禁用过渡 |

颜色项包括 `background`、`surface`、`raised`、`text`、`muted`、`border`、`control`、`accent`、`on_accent`、`selection`、`focus` 和 `danger`。可选对象 `components` 接受十六进制颜色 `button_background`、`button_text`、`label_text` 和 `heading_text`，`button_radius` 和 `button_padding` 的范围为 0 到 512 逻辑像素，`editor_height` 为 1 到 512 逻辑像素。将 `control_style` 设为 `"macos"` 可保留自定义配色并采用 macOS 控件几何与绘制方式，默认值为 `"classic"`。旧文件使用 `"classic"`。省略字段即可使用常规组件样式。对应的 Rust 字段见 `Theme::components`。

结合应用实际使用的缩放比例、布局和备用字体测试所选字号。

## 热重载

单次读取使用 `Theme::read_json(path)`。需要跟踪文件时，将 `ThemeWatcher` 与上下文一起保存。只有监视器会启动工作线程。它在启动时读取文件，之后每 350 毫秒读取一次。文件内容改变或读取失败时会唤醒视图。在帧边界调用 `poll` 发布最新结果。此示例适用于任何宿主。

```no_run
use zest::prelude::*;

let mut ctx = Context::new();
let mut source = ThemeWatcher::watch("theme.json", ctx.theme, ctx.repaint_signal())?;
# fn render(ctx: &mut Context, source: &mut ThemeWatcher) -> Result<(), UiError> {
if source.poll() {
    ctx.theme = source.theme();
}
ctx.frame(Size::new(640.0, 480.0), |ui| {
    if let Some(message) = source.error() {
        ui.caption(message);
    }
    ui.heading("Live preview");
})?;
# Ok(()) }
# render(&mut ctx, &mut source)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

解析失败或文件被删除时，监视器保留上一个有效主题。首次成功读取前使用提供的备用主题。释放监视器即可停止监视。[组件库的实现](../../demos/gallery/src/theme.rs)在现有视图内轮询时调用 `ui.set_theme`。

## 可视化编辑

`ThemeEditor::new(theme)` 在内存中创建草稿。编辑器包含颜色选择器、组件样式覆盖项，以及间距、排版和过渡时长设置。`show` 方法会在下一帧更新窗口。将编辑器放在可滚动面板中，并在帧之间保留它。

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut editor = ThemeEditor::new(ctx.theme);
ctx.frame(FrameInput::new(700., 600.), |ui| {
    ui.panel(Panel::column().height(540.).scroll(), |ui| editor.show(ui));
})?;
# Ok::<(), UiError>(())
```

`editor.save_as(path, ctx.repaint_signal())` 创建新文件，不覆盖已有文件。`ThemeEditor::open(path, ctx.repaint_signal())` 打开已有文件。两者都会跟踪外部更改。未修改的草稿自动更新。若两边都有改动，编辑器保留本地草稿并报告冲突。在 Studio 中选择 **Reload** 放弃本地更改，或用 **Save as** 另存一份。读取失败时草稿仍会保留。只有明确保存时才会写入磁盘。
