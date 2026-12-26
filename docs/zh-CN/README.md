# Zest 🍋 面向桌面、移动端和 WebGPU 的 Rust GUI 库

[English](../../README.md) · [Русский](../ru/README.md) · **简体中文** · [Español](../es/README.md) · [日本語](../ja/README.md) · [Português (Brasil)](../pt-BR/README.md)

**Zest**（在 crates.io 上名为 `zest-ui`）将 Rust 即时模式控件、保留式布局和 [wgpu 渲染器](../../crates/zest-gpu)结合起来。用闭包描述视图，在 Rust 中管理应用数据。Zest 会在帧之间保留焦点、滚动位置和布局。

[快速入门](quickstart.md) · [文档](index.md) · [crates.io](https://crates.io/crates/zest-ui) · [docs.rs API 参考](https://docs.rs/zest-ui/latest/zest/) · [何时选择 Zest](choosing-zest.md)

<p align="center">
  <a href="../gallery.png"><img src="../gallery.png" width="49%" alt="Zest 组件库中的交互式波形和控件"></a>
  <a href="../workbench.png"><img src="../workbench.png" width="49%" alt="Material Lab 中的实时 3D 预览、表格和检查器"></a>
  <br>
  <a href="../studio-theme.png"><img src="../studio-theme.png" width="49%" alt="Studio 主题编辑器实时预览控件样式"></a>
  <a href="../adaptive.png"><img src="../adaptive.png" width="49%" alt="带笔记列表和插图的野外日志"></a>
</p>

## 用 Zest 可以开发什么？

- **带停靠面板的编辑器。** 将[可编辑表格、撤销和面板停靠](extras.md)与[实时 3D 视口](demos.md#material-lab)结合使用。按 F12 检查控件或[录制并回放输入](devtools.md#录制操作)。
- **wgpu 应用的叠加界面。** 复用现有设备和队列，在[应用的渲染通道中绘制界面](widgets.md#嵌入-wgpu-应用)。用 [WESL 着色器](devtools.md#wesl-材质)创建自定义材质。
- **可在 CI 中测试的表单。** 复用同一视图，[无需窗口或 GPU 即可输入文字、点击并验证结果](quickstart.md#在无窗口环境中测试表单)。

## 运行示例

安装 **Rust 1.95 或更高版本**。克隆 Zest，在仓库根目录启动组件库示例。

```sh
git clone https://github.com/vasyacullin/zest.git
cd zest
cargo run -p zest-gallery --locked
```

打开 **Gradients**，移动色标，选择 **Copy Rust**，再将生成的填充代码粘贴到[渐变面板](quickstart.md#渐变)中。点击 **Source** 查看页面源码。Intel Mac 上如遇 Metal 编译错误，请参阅 [macOS 说明](quickstart.md#intel-mac-上的-metal)。

| 命令 | 操作 |
| --- | --- |
| `cargo run -p zest-gallery --locked -- --page menus` | 用键盘或触摸操作[多级菜单](demos.md#多级菜单)。 |
| `cargo run -p zest-gallery --locked -- --page gradients` | [编辑并导出](demos.md#渐变编辑器)线性、径向或圆锥渐变。 |
| `cargo run -p zest-gallery --locked -- --page layers` | 在矢量风景中[让重叠图形一起淡出](demos.md#图层混合器)。 |
| `cargo run -p zest-gallery --example studio --features studio --locked` | 在 [Studio](demos.md#studio) 中试用代码补全和主题预览。 |
| `cargo run -p zest-gallery --example dock_windows --locked` | [跨窗口拖动标签页](demos.md#双窗口停靠)，然后恢复布局。 |
| `cargo run -p zest-workbench --locked` | 在 10 万种材质中搜索，实时预览 3D 编辑效果。 |
| `cargo run -p zest-adaptive --locked` | 调整日志窗口大小，切换桌面和[手机](../android.png)布局。 |

## 构建应用

在仓库外运行 `cargo new hello-zest`，然后执行 `cd hello-zest`。在 `Cargo.toml` 已有的 `[dependencies]` 下添加依赖。包名为 `zest-ui`，导入时使用 `zest`。

```toml
zest = { package = "zest-ui", version = "0.3.0", features = ["desktop"] }
```

用以下计数器代码替换 `src/main.rs` 的内容，然后运行 `cargo run`。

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

点击 **Add one**，界面应显示 **Count 1**。省略 `.with_native_theme(true)` 可保留自己的[主题](themes.md#平台外观)。在平台支持时，Zest 用系统颜色、字体和尺寸绘制控件。

Cargo 特性 `desktop` 包含 `widgets`，并通过 prelude 重新导出 [`#[derive(Inspect)]`](extras.md#检查数据与编辑代码)。参阅[本地构建](reference.md#创建应用)、[Cargo 特性](reference.md#选择功能集)以及从 [0.2](reference.md#从-02-升级) 或 [0.1](reference.md#从-01-升级) 升级的说明。

## 各平台示例

| 平台 | 操作 |
| --- | --- |
| [Windows、macOS 和 Linux](demos.md#studio) | 用 `-- --theme` 启动 Studio 的主题编辑器，或用 `-- --classic` 加载 Zest 默认主题。 |
| [Android](android.md#原生编辑器与-talkback) | 构建带原生文本选择和 TalkBack 的日志。添加 `-NativeTheme` 即可跟随系统配色和字体缩放。 |
| [WebAssembly 和 WebGPU](webgpu.md) | 在 [Ink study](../webgpu.png) 中混色、导出 CSS，用 `?theme=system` 跟随浏览器配色。 |
| [iOS（实验性）](ios.md) | 在 macOS 上为模拟器构建。文本选择和 VoiceOver 仍需真机验证。 |

## CPU 帧耗时基准测试

在下面两个画布场景中，Zest 准备一帧的 CPU 耗时中位数低于 GPUI 和 gpui-fast。按钮场景的结果因工作负载而异。五个场景中 p50 最低的都是 dear-imgui-rs。请参阅[如何比较这些库](choosing-zest.md#如何比较-zestgpuigpui-fast-和-dear-imgui-rs)。

前两个场景在画布上绘制网格，后三个场景排列 240 个可点击色块。每格为 CPU 准备一帧所需时间的 **p50 / p95，单位为微秒**。越小越快。

| CPU 帧耗时，µs（p50 / p95） | Zest | GPUI | gpui-fast | dear-imgui-rs |
| --- | ---: | ---: | ---: | ---: |
| 画布，1,200 个矩形 | 240.4 / 270.1 | 861.2 / 909.3 | 499.4 / 529.7 | 115.4 / 127.2 |
| 画布，4,800 个矩形 | 516.4 / 935.4 | 3752.5 / 3901.3 | 2034.2 / 2138.2 | 429.1 / 468.9 |
| 240 个按钮，更换颜色 | 1662.2 / 1934.4 | 1755.3 / 1906.3 | 1584.6 / 1704.6 | 147.0 / 160.9 |
| 240 个按钮，改变宽度 | 2228.4 / 2553.8 | 2244.9 / 2400.7 | 2144.2 / 2276.2 | 146.2 / 159.8 |
| 240 个按钮，滚动一行 | 1883.0 / 2201.1 | 1814.1 / 1923.8 | 1692.3 / 1813.6 | 147.6 / 159.5 |

测试使用 Rust 1.100.1（x64 MSVC）构建 Zest 0.3.0、GPUI 0.3.0、gpui-fast 0.1.24 和 dear-imgui-rs 0.24.0 的发布版，在 Intel Core i7-6950X 和 Windows 11 Pro（版本 26220，高性能模式）上运行。每个场景为 800 × 600 像素，缩放比例 100%。每轮预热 80 帧后测量 500 帧，对每个百分位取八轮的中位数。

**主机负载会影响结果。** 四个程序依次运行在同一逻辑处理器上（CPU 10，优先级 Above Normal），同时还有其他编译任务。主机 CPU 平均使用率为 100%，请谨慎解读微小差异。

适配器会校验矩形的位置、尺寸和颜色是否一致。各库的 CPU 输出不同，既有绘制列表，也有三角形数据。测量不包括文本、GPU 渲染和画面呈现，无法据此预测 FPS。

[测试方法与命令](benchmarks.md) · [80,000 帧原始耗时](../../benchmarks/windows-x64.csv) · [Zest 文本和输入测试](performance.md#组件帧测试)

## 指南

- [按任务浏览指南](index.md) · [控件](widgets.md) · [示例与快捷键](demos.md) · [检查器与回放](devtools.md)
- [主题](themes.md) · [矢量绘图](paths.md) · [编辑器工具](extras.md) · [无障碍](accessibility.md)
- [嵌入式窗口](../../crates/zest-immediate) · [Web DOM 适配器](../../crates/zest-web) · [开发清单](checklist.md)

## 分享示例

无需打开窗口即可将渐变编辑器保存为 PNG。[组件库截图命令](demos.md#组件库)也可指定主题文件。分享截图时附上 Rust 片段或 JSON 预设以及复现命令。[报告问题](https://github.com/vasyacullin/zest/issues/new)时请提供操作系统、GPU、Zest 版本和最小示例。

```sh
cargo run -p zest-gallery --locked -- --page gradients --scale 2 --capture target/gradients.png
```

[Apache-2.0](../../LICENSE) · [字体许可证](fonts.md)
