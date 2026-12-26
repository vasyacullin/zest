# 何时选择 Zest 构建 Rust GUI

[Zest](README.md) · [文档](index.md) · [English](../choosing-zest.md) · [Русский](../ru/choosing-zest.md) · **简体中文** · [Español](../es/choosing-zest.md) · [日本語](../ja/choosing-zest.md) · [Português (Brasil)](../pt-BR/choosing-zest.md)

**本页内容** · [哪些项目适合使用 Zest？](#哪些项目适合使用-zest) · [Zest 是即时模式还是保留模式？](#zest-是即时模式还是保留模式) · [需要启用哪些 Cargo 特性？](#需要启用哪些-cargo-特性) · [用 Zest、egui、Iced 和 Slint 编写界面有何不同？](#用-zesteguiiced-和-slint-编写界面有何不同) · [如何比较 Zest、GPUI、gpui-fast 和 dear-imgui-rs？](#如何比较-zestgpuigpui-fast-和-dear-imgui-rs) · [发布前要检查什么？](#发布前要检查什么)

Zest 是一个 Rust GUI 库，适用于需要即时模式控件、保留式布局和可选 wgpu 渲染的应用。评估时可先实现应用中的一个交互，在无窗口环境和目标 GPU 上各测试一次。

## 哪些项目适合使用 Zest？

| 项目 | Zest 提供的功能 | 示例 |
| --- | --- | --- |
| 桌面编辑器 | 命令面板、撤销、虚拟表格、停靠面板和属性检查器 | [在窗口间移动标签页](demos.md#双窗口停靠) |
| 游戏工具或可视化程序 | 独立持有数据的 UI 帧和可在现有 wgpu 通道执行的渲染命令包 | [绘制动态纹理](widgets.md#嵌入-wgpu-应用) |
| 数据录入应用 | 命名字段、键盘输入和无窗口测试工具 | [在测试中提交表单](quickstart.md#在无窗口环境中测试表单) |
| 设计工具 | 可编辑渐变、矢量路径、隔离图层和实时更新的 JSON 主题 | [编辑渐变并复制 Rust 代码](demos.md#渐变编辑器) |

## Zest 是即时模式还是保留模式？

两者兼有。应用每帧在闭包中声明控件。持久的 `Context` 跟踪控件身份、焦点、滚动和布局。为每个可移动的行指定稳定键。数据由应用模型持有。[控件指南](widgets.md#组件标识与输入)介绍行重排时如何维持身份。

## 需要启用哪些 Cargo 特性？

原生窗口选 `desktop`，仅用 CPU 生成控件帧选 `widgets`，复用自己的渲染器选 `widgets,gpu`。默认构建提供底层场景和绘制命令。crates.io 上的包名是 [`zest-ui`](https://crates.io/crates/zest-ui)，本地工作区使用[多个独立 crate](reference.md#structure)。复制导入语句前请查看[特性表](reference.md#选择功能集)。

## 用 Zest、egui、Iced 和 Slint 编写界面有何不同？

| 库 | 点击按钮后在哪里更新计数器？ |
| --- | --- |
| [Zest](README.md#构建应用) | Rust 视图闭包检查 `.clicked()` 并递增捕获的值。同一个 `Context` 跨帧保留组件状态和布局。 |
| [egui](https://docs.rs/egui/latest/egui/) | Rust 的即时模式界面可以在同一个函数中读取按钮响应并更新应用数据。 |
| [Iced](https://book.iced.rs/architecture.html) | 视图将按钮关联到一条消息。更新函数处理消息并修改模型。 |
| [Slint](https://docs.rs/slint/latest/slint/) | 用 `.slint` 标记语言声明的组件可向 Rust 公开属性和回调。标记代码可内嵌，也可放在单独的文件中。 |

评估编辑器时可以进一步测试。让输入框保持焦点，移动所在行，撤销编辑，再在 CI 中重现这一操作。使用 Zest 时，从[稳定键](widgets.md#组件标识与输入)、[编辑历史](extras.md#撤销与重做)和[无窗口测试](widgets.md#在无窗口环境下操作应用)入手。下面的 CPU 测试对比的是另一组库。

## 如何比较 Zest、GPUI、gpui-fast 和 dear-imgui-rs？

在 [Windows 测试记录](README.md#cpu-帧耗时基准测试)中，准备 4,800 个彩色矩形的 p50 耗时分别为 Zest **516.4 µs**、GPUI **3,752.5 µs**、gpui-fast **2,034.2 µs**、dear-imgui-rs **429.1 µs**。在 240 个按钮的滚动测试中，另外三个库的 p50 都低于 Zest。

CPU 当时已满载。各适配器输出不同，测试也未计入文本、GPU 执行和画面呈现。结果仅描述这台机器上的这些场景。评估自己的应用时，可先[重算表格或运行对比测试](benchmarks.md)，再[测量文本和实际输入](performance.md#组件帧测试)，并单独分析画面呈现。

## 发布前要检查什么？

- **原生外观。** Zest 自行绘制控件。[系统样式](themes.md#平台外观)会在可用时采用平台颜色、字体和尺寸。用屏幕阅读器测试[无障碍桥接](accessibility.md)。
- **浏览器支持。** [WebAssembly 示例](webgpu.md)需要 WebGPU，在画布上渲染，用 HTML 输入框编辑文本。
- **移动端。** [Android](android.md) 提供原生编辑器和 TalkBack 桥接。[iOS](ios.md) 支持仍处于实验阶段，请在真机验证输入、选择和 VoiceOver。
- **语言与字体。** [内置字体](fonts.md)覆盖示例中的拉丁文、西里尔文和阿拉伯文。显示中日韩文字或表情符号时，请提供相应字体。
- **API 变更。** 升级自定义渲染器前请阅读[迁移说明](reference.md#从-02-升级)。
