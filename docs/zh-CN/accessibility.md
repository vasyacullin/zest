# Zest 无障碍支持与 AccessKit、TalkBack 和 VoiceOver

[Zest](README.md) · [文档](index.md) · [English](../accessibility.md) · [Русский](../ru/accessibility.md) · **简体中文** · [Español](../es/accessibility.md) · [日本語](../ja/accessibility.md) · [Português (Brasil)](../pt-BR/accessibility.md)

## 移动端无障碍

[Android Activity](android.md) 将 Zest 的活动语义范围映射为 TalkBack 可用的原生控件。文本输入采用支持输入法组合和选择手柄的 Android 编辑器。[实验性 iOS 宿主](ios.md)借助 UIKit 实现编辑和 VoiceOver 支持。两个桥接层都使用 UTF-16 选择偏移量，并在更新间保留控件身份。请为每个字段提供稳定键和清晰的无障碍名称。

## 桌面无障碍

在 `zest` 启用 `accessibility` 即可引入桌面运行器和 [AccessKit](https://github.com/AccessKit/accesskit)。运行器为每个窗口创建[适配器](https://docs.rs/accesskit_winit/latest/accesskit_winit/struct.Adapter.html)。当系统客户端请求树时，Zest 发布当前语义范围、焦点、名称、值、操作和客户区的物理边界。后续更新仅发送更改的节点。未激活的窗口适配器不会生成树映射。

为控件指定有意义的名称，包括纯图标按钮和输入框。复合控件可用 `Ui::region` 声明能获取焦点的角色并提供 `SemanticProperties`。无障碍标识跟随稳定的控件键。移除控件后，发给旧实例的延迟请求无法激活替代项。打开模态窗口时只公开其子树。

```rust
use zest::prelude::*;

fn editor(ui: &mut Ui<'_>, name: &mut TextBuffer) -> bool {
    ui.heading("Project details");
    ui.add(TextEdit::new(name).named("Project name").byte_limit(256));
    ui.add_enabled(
        !name.text().trim().is_empty(),
        Button::new("Save").description("Save the current project").primary(),
    ).clicked()
}
```

适配器支持聚焦和激活、滑块设值和步进、整字段文本替换、可展开控件、上下文菜单和滚动。通过 `Ui::context_menu` 注册的所有者支持 `ShowContextMenu`。打开的操作菜单公开各项的标签、提示和启用状态。替换文本时遵循控件的换行、输入法、字节限制和撤销规则。虚拟列表只公开已挂载的项，包括视口外预加载的部分。

### 文本范围

每个可见的 `TextEdit` 都会公开已提交文本、插入点和带方向的选区。子节点 `TextRun` 描述从显示段落计算的换行、书写方向、词首和物理坐标。像 `👩🏽‍💻` 这样的扩展字素簇视为一个可选字符。空字段和末尾空行也能定位插入点。占位符独立于可编辑值。

`SetTextSelection` 可移动插入点或跨文本段选择。两个端点必须属于同一存活字段。如果应用选择前文本已改变，请求就会过期。输入法控制字段时只公开已提交的值，确认或取消后恢复范围支持。超过 255 个 UTF-8 字节的字素超出 AccessKit 的字符长度表示范围。此时只能访问整字段值，直到文本可表示为止。

仅更新选择时，桥接层复用文本段。只有无障碍客户端处于活跃状态时才测量字素。自定义宿主可查看 `Context::editor_snapshot`，并使用带方向的 `zest::text::Selection` 字节偏移量调用 `Context::select_text`。

### 自定义宿主

`zest::desktop::accessibility` 重新导出匹配的 `accesskit` 类型。每个窗口保留一个 `Bridge`，在 UI 线程运行，传入已完成帧的缩放比例。按顺序向使用方发送更新。收到新的初始树请求或停用时调用 `reset`。`request` 成功表示宿主应构建下一帧并发布更新。

> **复制 Rust 示例。** 以 `# `（井号和空格）开头的行用于 rustdoc 测试。将主要逻辑复制到已有函数中时，沿用自己的错误处理方式。请保留 `#[derive(...)]` 等 Rust 属性。

```rust
use zest::{desktop::accessibility::{Bridge, accesskit}, prelude::*};

let mut ctx = Context::new();
let frame = ctx.frame(FrameInput::new(320., 240.), |ui| {
    ui.button("Apply");
})?;
let mut bridge = Bridge::default();
let first = bridge.update(&ctx, frame.scale, "Preferences");
assert!(first.tree.is_some());
assert!(first.nodes.iter().any(|(_, n)| n.role() == accesskit::Role::Button));
# Ok::<(), UiError>(())
```

### 验证

平台测试将增量更新传给真正的 AccessKit 使用方。三个桌面示例均启用桥接。在 Windows 桌面上，下列冒烟测试会启动日志、查找记录、按选择导航、检查禁用状态并填写新条目。它还会读取文本范围、检查边界、通过 Windows UI Automation 选择每个字段的部分内容、在内存中保存条目并关闭测试窗口。

```powershell
cargo test -p zest-platform --features accessibility --locked
cargo build -p zest-adaptive --locked
.\demos\adaptive\windows-uia.ps1
```

若 Cargo 使用其他构建目录，请通过 `-Executable` 指定可执行文件路径。自动化检查不能覆盖屏幕阅读器的全部使用体验。请在目标系统上检查阅读顺序、名称和键盘操作。
