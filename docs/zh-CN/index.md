# 面向 Rust 开发者的 Zest UI 文档

[Zest](README.md) · [English](../index.md) · [Русский](../ru/index.md) · **简体中文** · [Español](../es/index.md) · [日本語](../ja/index.md) · [Português (Brasil)](../pt-BR/index.md)

创建桌面应用，为现有的 wgpu 渲染器添加控件，或在无窗口测试中运行视图。本指南适用于 Zest 0.3.0 和 Rust 1.95 及以上版本。安装 [`zest-ui`](https://crates.io/crates/zest-ui)，导入时使用 `zest`。

## 从这里开始

| 目标 | 第一步 | 接下来 |
| --- | --- | --- |
| 查看运行中的应用 | [Gallery、Studio 和 Material Lab](demos.md) | [运行浏览器示例](webgpu.md) |
| 创建第一个窗口 | [计数器](README.md#构建应用) | [表单和无窗口测试](quickstart.md#创建窗口) |
| 选择 Rust GUI 库 | [适合使用 Zest 的场景](choosing-zest.md) | [CPU 对比与原始数据](benchmarks.md) |
| 升级或减少依赖 | [安装与迁移](reference.md#创建应用) | [Cargo 特性表](reference.md#选择功能集) |

## 构建和调试界面

- [控件和布局](widgets.md)涉及稳定键、焦点、键盘和触摸输入、菜单、Flexbox、Grid 和虚拟列表。
- [编辑器组件](extras.md)介绍命令、撤销、数据表格、代码补全和跨窗口停靠。
- [主题](themes.md)介绍系统外观、JSON 文件、热重载和可视化编辑。
- [矢量绘图](paths.md)涵盖贝塞尔路径、渐变、隔离图层和裁剪。
- [检查器和回放](devtools.md)介绍如何选择控件、检查纹理图集和回放输入记录。
- [无障碍](accessibility.md)涵盖 AccessKit、TalkBack 和 VoiceOver。发布前请检查[字体覆盖范围与许可证](fonts.md)。
- [性能](performance.md)介绍如何测量帧耗时、文本缓存、滚动和 GPU 工作量。

## 集成到宿主应用

- [桌面窗口](widgets.md#多窗口) · [菜单、托盘与通知](widgets.md#窗口装饰和桌面服务) · [无窗口测试](widgets.md#在无窗口环境下操作应用)
- [嵌入 wgpu](widgets.md#嵌入-wgpu-应用) · [自定义 WESL 材质](devtools.md#wesl-材质) · [嵌入式菜单 API](reference.md#选择菜单-api)
- [Android](android.md) · [iOS（实验性）](ios.md) · [WebAssembly 和 WebGPU](webgpu.md)

## 查阅 API 或参与开发

- [技术参考](reference.md) · [docs.rs 上的 Rust API](https://docs.rs/zest-ui/latest/zest/) · [源代码](../../src/lib.rs)
- [开发清单](checklist.md) · [检查](reference.md#更多示例和检查) · [发布 crate](publishing.md) · [许可证](../../LICENSE)

选择指南顶部的语言即可打开同一页的译文。示例保留 Rust 标识符和演示界面上的原始标签，方便查找源码。
