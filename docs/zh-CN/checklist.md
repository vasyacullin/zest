# Zest UI 开发任务清单

[Zest](README.md) · [文档](index.md) · [English](../checklist.md) · [Русский](../../todo.md) · **简体中文** · [Español](../es/checklist.md) · [日本語](../ja/checklist.md) · [Português (Brasil)](../pt-BR/checklist.md)

**本页内容** · [1. 开发者工具](#1-开发者工具) · [2. 新组件](#2-新组件) · [3. 类 CSS 样式](#3-类-css-样式) · [4. 渲染和特效](#4-渲染和特效) · [5. 编辑器功能](#5-编辑器功能) · [6. 平台](#6-平台)

## 1. 开发者工具

- [x] 将 [Gallery 检查器](../../demos/gallery/src/demo.rs)移入库中，并支持按 [F12](devtools.md) 打开。
- [x] 用鼠标选择组件并在屏幕上高亮其边界。
- [x] 显示 ECS 树、组件 ID、样式、尺寸和焦点状态。
- [x] 添加帧耗时、CPU 和 GPU 负载以及内存占用图表。
- [x] 高亮重绘区域并显示触发重绘的原因。
- [x] 添加纹理图集查看器。
- [x] [录制和回放](devtools.md#录制操作)用户操作以复测场景。

## 2. 新组件

- [x] 支持 **[多级菜单](quickstart.md#多级菜单)**，包括横向菜单栏、纵向列表、子菜单、上下文菜单、键盘导航和窄屏返回操作。
- [x] 为 **[`DataGrid`](extras.md#可编辑表格与日期)** 的[虚拟表格](../../crates/zest-extras/src/table.rs)添加单元格编辑、列重排和筛选功能。
- [x] 为 **[`CodeEditor`](extras.md#检查数据与编辑代码)** 添加语法高亮、行号和自动补全。
- [x] 在 **`DatePicker`** 中添加可选择单个日期或日期范围的日历。
- [x] 用 **`Toast`** 实现带动画的通知。
- [x] 在 **`RichText`** 中支持为不同文本片段设置格式和链接。
- [x] 用 **`Plot`** 添加交互式曲线图和图表。
- [x] 让 **`FileDialog`** 调用系统文件和文件夹选择器。
- [x] 在 **[`GradientEditor`](widgets.md#编辑渐变)** 中支持用鼠标、触控和键盘编辑色标，并可[从 Gallery 导出代码](demos.md#渐变编辑器)。

## 3. 类 CSS 样式

- [x] 支持用链式调用设置背景、圆角、内边距、阴影和过渡。
- [x] 在 Flexbox 之外支持 [CSS Grid](widgets.md#网格和控件样式)。
- [x] 允许在主题中覆盖单个组件的样式。
- [x] 基于[热重载](themes.md#热重载)构建可视化主题编辑器。

按钮样式示例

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

## 4. 渲染和特效

- [x] 支持[加载图像](widgets.md#面板图像和效果)，包括 PNG、JPEG、WebP 和 SVG。
- [x] 实现渐变、背景模糊和玻璃面板效果。
- [x] 支持具有多种颜色、硬边色标和重复效果的[线性、径向和锥形填充](paths.md#多色标渐变)。
- [x] 为绘图、面板和嵌入窗口添加[组不透明度和颜色滤镜](paths.md#隔离图层)。检查 [Gallery 中的图层](demos.md#图层混合器)和应用渲染通道内的纹理更新。
- [x] 支持组件旋转和缩放，并在处理输入时考虑这些变换。
- [x] 允许组件使用自定义 [WESL 着色器](devtools.md#wesl-材质)。
- [x] 分析帧各个阶段的 GPU 耗时。
- [x] [在没有后台构建时复测滚动性能](performance.md#无后台构建时的-scroll)。启用缓存后，两组的 p95 分别从 0.396 降至 0.333 毫秒、从 0.397 降至 0.334 毫秒。[最初的性能下降](performance.md#结果示例)未再出现。

## 5. 编辑器功能

- [x] 保存和恢复[停靠面板](extras.md#分割面板与停靠)的布局、尺寸和活动标签页。
- [x] 支持[在窗口间拖动标签页](demos.md#双窗口停靠)。
- [x] 添加用于在组件间传递数据的通用拖放 API。
- [x] 实现 `#[derive(Inspect)]`，为 Rust 结构体自动生成属性检查器。

属性检查器示例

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

## 6. 平台

- [x] **[原生主题](quickstart.md#系统外观)** — 允许开发者通过 `WindowOptions::with_native_theme(true)` 启用当前平台的系统颜色、字体和控件样式。默认保留应用主题。
- [x] **[Web](webgpu.md)** — 使用 WebAssembly 和 WebGPU 构建完整的 Zest 浏览器应用。
- [x] **[Android](android.md)** — 改进 IME 输入和系统文本选择手柄。
- [x] **Android** — 将 TalkBack 接入 Zest 的无障碍树。
- [x] **[iOS](ios.md)** — 添加系统文本选择和 VoiceOver 支持。
- [ ] **iOS** — 在真机上验证输入、选择和无障碍功能。按用户要求暂缓。
- [x] **[桌面端](widgets.md#窗口装饰和桌面服务)** — 添加系统菜单、托盘图标和原生通知。
- [x] **桌面端** — 支持自定义窗口标题栏。
