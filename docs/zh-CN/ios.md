# 构建实验性 Zest iOS 宿主

[Zest](README.md) · [文档](index.md) · [English](../ios.md) · [Русский](../ru/ios.md) · **简体中文** · [Español](../es/ios.md) · [日本語](../ja/ios.md) · [Português (Brasil)](../pt-BR/ios.md)

[野外日志](../../demos/adaptive/src/main.rs)在 iOS 上复用同一个 Rust 视图。库和示例已通过面向 64 位 iPhone 与 Apple Silicon 模拟器的交叉编译检查。用 Xcode SDK 链接最终应用、测试 UIKit 和 Metal 都需要 Mac。尚未验证真机运行和 App Store 发布构建。

## 为模拟器构建

在 macOS 上将开发者目录设为 Xcode，安装较新的 iOS 模拟器运行时。使用 Apple Silicon 时，在仓库根目录运行以下命令。

```sh
rustup target add aarch64-apple-ios-sim
bash demos/adaptive/ios/build-simulator.sh
```

在 Intel Mac 上，目标名称和应用包路径都要改用 `x86_64-apple-ios`。参阅 [Rust iOS 目标指南](https://doc.rust-lang.org/rustc/platform-support/apple-ios.html)。[脚本](../../demos/adaptive/ios/build-simulator.sh)构建调试版二进制文件，复制[应用包设置](../../demos/adaptive/ios/Info.plist)，为本地模拟器应用进行临时签名并输出路径。启动目标模拟器后，用 `xcrun simctl list devices booted` 获取其 UDID，将 `SIMULATOR_UDID` 替换为实际标识符。

```sh
xcrun simctl install SIMULATOR_UDID target/aarch64-apple-ios-sim/debug/ZestJournal.app
xcrun simctl launch SIMULATOR_UDID org.zestui.journal
```

用 `rustup target add aarch64-apple-ios` 添加 Rust 目标后，运行 `cargo check -p zest-adaptive --target aarch64-apple-ios --locked` 检查真机目标的编译。真机构建还需配置描述文件和签名身份。示例要求 iOS 15 或更高版本。

## 真机验证项目

在 `zest` 入口库中启用 `ios` 特性。在主线程调用 `zest::ios::run`，传入 `WindowOptions`、`Context` 和视图。宿主使用单个应用窗口，遵循 winit 的应用生命周期。

- 在横竖屏下分别检查四边。Metal 绘制区域覆盖整个窗口。`ui.viewport()` 会扣除系统边距和由 [UIKit 键盘布局指南](https://developer.apple.com/documentation/uikit/uiview/keyboardlayoutguide)测量的停靠键盘区域。
- 在草稿中输入文本，旋转设备，将应用切入后台再返回。检查光标、可见输入框和保存按钮。聚焦时编辑器在对应逻辑区域上覆盖 UIKit 的 `UITextView`。尝试选择单词、拖动选择手柄并使用系统编辑菜单。加入基本多文种平面以外的字符，测试 UTF-16 与 Rust 字节偏移之间的转换。
- 在应用运行时开启和关闭 VoiceOver。宿主将可见 Zest 节点映射为 UIKit 标签和控件，并提供名称、值和启用状态。轻扫切换元素，激活笔记，打开模态窗口并确认焦点留在其中。编辑器本身就是 UIKit 无障碍元素。选择和 VoiceOver 已通过交叉编译，仍需真机测试。
- 编辑时模拟[内存警告](widgets.md#内存压力)。继续输入，确认草稿和插入点仍保留。
- 在含西里尔字母的笔记上试用 **Копировать**（复制）。[剪贴板](https://developer.apple.com/documentation/uikit/uipasteboard/setdata%28_%3Aforpasteboardtype%3A%29)使用 UTF-8 纯文本。日志更改保存在进程内存中，重启进程后会丢失。
