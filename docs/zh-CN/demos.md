# Zest 示例与快捷键

[Zest](README.md) · [文档](index.md) · [English](../demos.md) · [Русский](../ru/demos.md) · **简体中文** · [Español](../es/demos.md) · [日本語](../ja/demos.md) · [Português (Brasil)](../pt-BR/demos.md)

**本页内容** · [macOS 设置](#macos-设置) · [Studio](#studio) · [双窗口停靠](#双窗口停靠) · [组件库](#组件库) · [图层混合器](#图层混合器) · [Material Lab](#material-lab) · [自适应野外日志](#自适应野外日志)

## macOS 设置

```sh
cargo run -p zest-gallery --example settings --locked
```

<p align="center">
  <a href="../settings-light.png"><img src="../settings-light.png" width="49%" alt="浅色 Zest 设置窗口，含侧栏、外观预览和开关"></a>
  <a href="../settings-dark.png"><img src="../settings-dark.png" width="49%" alt="深色 Zest 设置窗口中的相同控件"></a>
</p>

[设置示例](../../demos/gallery/examples/settings.rs)打开俄语偏好设置窗口。按 **⌘F**，输入 `шрифт` 后按 Enter 打开文本设置。在侧栏用上下方向键或 **⌘1** 到 **⌘5** 切换分区。Windows 和 Linux 上请用 Ctrl。点击 **Предпросмотр** 打开预览。更改仅保留在当前窗口，关闭即失效。

在 macOS 上，**Авто** 跟随系统外观。其他桌面平台默认使用[可移植的 macOS 主题](themes.md#macos-控件)。传入 `-- --dark` 或 `-- --light` 选择初始模式，用 `-- --page 3 --preview` 打开文本设置并显示预览对话框。要截取 Retina 分辨率的图片，请追加 `-- --scale 2 --capture settings.png`。

## Studio

```sh
cargo run -p zest-gallery --example studio --features studio --locked
```

<p align="center">
  <a href="../studio-source.png"><img src="../studio-source.png" width="49%" alt="Studio 中的 Rust 源码、可编辑属性和玻璃面板预览"></a>
  <a href="../studio-theme.png"><img src="../studio-theme.png" width="49%" alt="实时预览控件的主题编辑器"></a>
</p>

[Studio](../../demos/gallery/examples/studio.rs) 跟随系统外观。在 macOS 上保留系统标题栏和窗口按钮。经典模式在所有桌面平台都使用自定义标题栏。追加 `-- --classic` 使用 Zest 默认主题，`-- --source` 打开代码编辑器，`-- --theme` 打开主题编辑器。在 **Editions** 修改印数会更新柱状图。用各筛选器旁的箭头移动列。在 **Source** 输入 `Col` 后选择补全项。改变颜色或不透明度可以调整倾斜玻璃面板后的渐变。

**Show tray icon** 启用原生菜单，直到隐藏图标或退出应用。`--tray` 在启动时启用它。**Notify** 请求系统发送通知。在使用标准窗口宿主的示例中按 **F12** 打开[检查器](devtools.md)。使用 `--inspect` 将其层级树包含在离屏截图中。

要将两个示例构建为独立的 Windows 图形程序，请运行

```sh
cargo build -p zest-gallery --release --locked --features studio,windows-gui --example studio --example dock_windows
```

Cargo 默认将可执行文件放在 `target/release/examples`。省略 `windows-gui` 可保留控制台输出。

浏览器构建请参阅 [WebGPU 示例](webgpu.md)。

## 双窗口停靠

```sh
cargo run -p zest-gallery --example dock_windows --locked
```

并排放置两个窗口，选择 **Save layout**，将 **Copy** 拖到第二个窗口。修改文本后选择 **Restore layout**。两个窗口都会恢复保存的布局，文档保留所做的编辑。[示例](../../demos/gallery/examples/dock_windows.rs)在会话期间将两份 JSON 快照保存在内存中。恢复时两个窗口必须都开着。移出最后一个标签页会关闭该窗口。

## 组件库

[多级菜单](#多级菜单) · [渐变编辑器](#渐变编辑器)

使用 Rust 1.95 或更高版本。在仓库根目录打开交互式组件库。

```sh
cargo run -p zest-gallery --locked
```

拖动波形标记，编辑多语言笔记，浏览 10 万个带键的行，调整贝塞尔曲线，从纹理采样，或打开对话框。在 **Canvas** 上正放或倒放修改后的缓动曲线，也可切换到弹簧动画。在 **Dialogs** 上打开 **Actions** 或右键点击工作区名称。

**Source** 显示运行示例的 Rust 文件。**Inspect** 显示控件、边界、焦点和上一帧的工作量。侧栏可切换浅色、深色或高对比度主题。Ctrl+K 搜索命令，Ctrl+1 至 Ctrl+9 和 Ctrl+0 打开前十页，Ctrl+M 打开 **Menus**，Ctrl+Shift+I 检查页面。macOS 上用 Command 代替 Ctrl。

在 Appearance 中选择 **Edit** 或按 Ctrl+Shift+T 预览主题。复制 JSON 以保留预设，或将 JSON 文件拖入组件库以跟踪实时编辑。参阅[主题文件](themes.md)。

```sh
cargo run -p zest-gallery --locked -- --page text --theme dark
cargo run -p zest-gallery --locked -- --page canvas --width 420 --height 780
cargo run -p zest-gallery --locked -- --page map
cargo run -p zest-gallery --locked -- --page colors
cargo run -p zest-gallery --locked -- --commands
cargo run -p zest-gallery --locked -- --theme-file demos/gallery/themes/orchard.json
cargo run -p zest-gallery --locked -- --capture target/gallery.png --scale 1.5
cargo run -p zest-gallery --locked -- --smoke
cargo run -p zest-gallery --locked -- --window-smoke
```

`--capture` 和 `--smoke` 通过 GPU 离屏运行，不打开窗口。组件库的 `--window-smoke` 会打开两个原生窗口，检查独立关闭、工作线程唤醒和计划重绘。用 `--help` 查看可选后端。

要从 Windows 资源管理器启动三个示例且不显示控制台，请在构建时启用 `windows-gui`。需要命令行输出时使用默认构建。

```sh
cargo build --release --locked -p zest-gallery -p zest-workbench -p zest-adaptive --features windows-gui
```

[地图示例](../../demos/gallery/src/map.rs)使用一个 `CanvasView` 查询 1,024 × 1,024 网格中的可见区块。在地图上或通过下方按钮选择车站。拖动平移，按住 Ctrl 滚动滚轮或双指捏合缩放。参阅[文档坐标和画布标签](widgets.md#文档导航)。

在 **Colors** 中任选一个色块。拖动颜色标记或输入十六进制值为风景重新着色。**Copy CSS** 导出完整的五色调色板。参阅[颜色选择器指南](widgets.md#颜色与自定义滑块)和[调色板示例](../../demos/gallery/src/colors.rs)。

![颜色选择器与实时更新的晚霞调色板](../colors.png)

### 多级菜单

```sh
cargo run -p zest-gallery --locked -- --page menus
cargo run -p zest-gallery --locked -- --page menus --open-menu Design/Petals/Count --width 1500 --samples 4 --capture target/menus.png
```

![水平菜单栏、垂直工具栏和嵌套子菜单](../menus.png)

在 **Menus**（Ctrl+M）中选择 **Design → Petals → Count → 8 petals**。再从垂直工具栏选择 **Palette → Cool → Tide**，或右键点击花形图案并选择 **Details → Grid lines**。三个菜单都会影响同一图案。**File → Copy recipe** 复制配色、花瓣数量和尖端形状。

比较[深色垂直菜单](../menus-vertical.png)和[窄屏布局](../menus-touch.png)。当列放不下时，点按父菜单名称旁的箭头返回上一级。离屏预览时，`--open-menu` 接受用斜杠分隔的已启用菜单项路径。参阅[控件 API](widgets.md#嵌套菜单) 和[示例源码](../../demos/gallery/src/menus.rs)。

### 渐变编辑器

```sh
cargo run -p zest-gallery --locked -- --page gradients
```

![七个可编辑色标、圆锥渐变和当前颜色选择器](../gradients.png)

按 Ctrl+9 打开 **Gradients**。拖动色标或选中后点按新位置。按住 Shift 点击插入采样颜色。**Add** 将最宽的间隔一分为二。切换 **Linear**、**Radial** 和 **Conic** 比较相同配色在不同渐变下的效果。关闭 **Layers** 后只显示背景。

**Copy Rust** 复制包含当前透明度和角度或半径的填充代码。复制前请补全十六进制颜色值。将代码粘贴到包含 `use zest::prelude::*;` 的作用域。参阅[键盘操作](widgets.md#编辑渐变)与[示例源码](../../demos/gallery/src/gradients.rs)。

## 图层混合器

```sh
cargo run -p zest-gallery --locked -- --page layers --samples 4
```

![图层混合器中的山间落日、两艘帆船和四个山峰调节控件](../layers.png)

按 **Ctrl+0** 打开 **Layers**。选择 **Boats** 并降低 **Opacity**，船帆、桅杆和船体会一起淡出。把 **Saturation** 设为零，帆船变灰，湖水仍保留颜色。**Scene** 调整整个画面，包括另外三组已有的更改。

点击轨道、拖动滑块或使用方向键。**Original** 暂时跳过调整并保留设置。**Reset** 恢复初始混合效果。**Copy Rust** 复制所选图层的设置，供 [`ui.layer_panel`](widgets.md#图层效果) 或 [`painter.with_layer`](paths.md#隔离图层) 使用。[示例](../../demos/gallery/src/layers.rs)中所有图形均由 Zest 绘制。

## Material Lab

在运行 macOS 15 的 Intel Mac 上，启动 3D 预览前请阅读 [Metal 注意事项](quickstart.md#intel-mac-上的-metal)。

```sh
cargo run -p zest-workbench --locked
```

![Material Lab 的实时 WESL 预览、材质表和检查器](../workbench.png)

用 Ctrl+F 筛选 10 万种材质，排序各列，拖动预览环绕观察，并在检查器中编辑表面效果。Ctrl+Z 可撤销整个滑块拖动操作。将标签页拖到其他面板，或拖到边缘以拆分。F6 恢复布局，Ctrl+K 列出命令。右键点击视口，或聚焦后按 Shift+F10，可重置相机、切换固定、定位材质或复制常量。

预览在窗口的 `wgpu` 设备上将 [WESL 材质](../../demos/workbench/src/shaders)渲染到纹理，并直接在界面中采样。[Workbench 源码](../../demos/workbench/src)还演示了如何只在输入改变时刷新该纹理。

Workbench 的 `--window-smoke` 也会测试恢复。它在呈现后销毁自己的 wgpu 设备，然后验证新渲染器能绘制相同视口、重建文本图集并拒绝过期图像 ID。

```sh
cargo run -p zest-workbench --locked -- --capture target/workbench.png
cargo run -p zest-workbench --locked -- --menu --capture target/menu.png
cargo run -p zest-workbench --locked -- --smoke
cargo run -p zest-workbench --locked -- --window-smoke
```

## 自适应野外日志

```sh
cargo run -p zest-adaptive --locked
cargo run -p zest-adaptive --locked -- --width 390 --height 844 --detail
cargo run -p zest-adaptive --locked -- --width 360 --height 720 --edit
```

![野外日志中的可滚动记录列表和插图笔记](../adaptive.png)

这个俄语示例在宽度达到 780 逻辑像素时显示双栏。较窄时点按条目阅读，选择 **Назад**（返回）或按 Esc 返回。缩放窗口后保留滚动位置和未保存的更改。Ctrl+F 聚焦搜索，Ctrl+N 新建草稿，Ctrl+S 保存至当前会话。**Копировать**（复制）将笔记放入剪贴板。日志只在内存中保存数据。[风景插图](../../demos/adaptive/src/art.rs)使用路径、渐变和 4× MSAA。[测试](../../demos/adaptive/src/tests.rs)无需窗口即可检查触摸输入和键盘导航。

[Android 示例](android.md)复用同一 Rust 视图和原生 Vulkan 表面。Android 宿主处理系统边距、软键盘、剪贴板，并在恢复运行时重建表面。安装 Android SDK、NDK 和 `cargo-apk` 后，运行 `cargo apk build -p zest-android --lib` 即可同时打包 ARM64 和 x86_64。

[实验性 iOS 宿主](ios.md)使用 UIKit、Metal 和相同的 `zest-adaptive` 入口。在 macOS 上安装模拟器目标后运行 `bash demos/adaptive/ios/build-simulator.sh`。iOS 代码已通过交叉编译，实际运行仍需在 Apple 设备上验证。
