# 检查 Zest 窗口并回放输入

[Zest](README.md) · [文档](index.md) · [English](../devtools.md) · [Русский](../ru/devtools.md) · **简体中文** · [Español](../es/devtools.md) · [日本語](../ja/devtools.md) · [Português (Brasil)](../pt-BR/devtools.md)

在使用原生宿主的应用中按 **F12**。自定义宿主可以转发 `Event::Shortcut(Shortcut::function(12))` 或设置 `ctx.inspector_mut().open = true`。各帧复用同一上下文。

- 启用 **Pick widget** 并将指针悬停在控件上以显示轮廓，面板会自动避让。点击可查看 ECS 标识符、样式、边界和焦点，按 Esc 取消。拾取器会拦截点击并在另一侧重新打开。轮廓会跟随当前变换和裁剪。也可以直接在场景树中选择节点。
- 启用 **Show repaint regions** 查看控件增删、布局偏移、滚动、样式变化和重绘失效。检查器保留上一帧绘制列表，逐控件比较绘制命令，包括动画和滚动条。原地更新纹理时，即使命令不变，像素也可能变化。高亮区域表示界面变化，GPU 呈现是独立步骤。
- 启用 **Texture atlas** 查看图集每一页正在使用的文本槽位。宿主根据上一帧保留的位图重建预览，无需从 GPU 回读。嵌入式宿主可通过 `ctx.inspector_mut().pages` 提供 `FrameRenderer::atlas_pages(frame)`。

## 录制操作

选择 **Record until F12**，执行操作后再次按 **F12**。**Replay** 会按原始时间间隔把操作发到当前窗口，命令和编辑可能再次执行。请先恢复初始视图或使用测试模型。F12 取消回放。视口变化或窗口失焦也会停止回放。**Discard** 释放记录。

`Context::start_recording` 开始在内存中录制。每个完成的帧按顺序保存输入快照和此前事件。仅录制所需的操作，记录中可能包含输入的文本和拖放文件的路径。

> **复制 Rust 示例。** 以 `# `（井号和空格）开头的行用于 rustdoc 测试。将主要逻辑复制到已有函数中时，沿用自己的错误处理方式。请保留 `#[derive(...)]` 等 Rust 属性。

```rust
use zest::prelude::*;

fn view(ui: &mut Ui<'_>) {
    ui.button("Continue");
}

let mut ctx = Context::new();
ctx.start_recording();
ctx.frame(FrameInput::new(640., 480.), view)?;
ctx.handle_event(Event::Shortcut(Shortcut::function(12)));
ctx.frame(FrameInput::new(640., 480.), view)?;
let recording = ctx.stop_recording().unwrap();

let mut replay = Context::new();
recording.replay(&mut replay, view)?;
assert!(replay.inspector().open);
# Ok::<(), UiError>(())
```

重建初始应用状态、字体和资源。录制不包含文件内容或外部服务。回放会重新执行视图，对有副作用的操作请使用测试模型。`replay_harness` 驱动 `zest::widgets::testing::Harness`。[诊断测试](../../crates/zest-widgets/tests/diagnostics.rs)涵盖录制、拾取和重绘区域。

## 解读图表

检查器最多保留 120 个样本。原生桌面宿主报告帧构建时间、按可用并行度归一化的当前进程 CPU 使用率和常驻内存（MiB）。GPU 百分比估算 Zest 观测到的 GPU 耗时占实际经过时间的比例。其他应用和不相关的 GPU 工作不在统计内。有些适配器不支持时间戳查询，缺失的计数器保持不可用。自定义宿主可设置 `ctx.inspector_mut().performance` 的字段。

要单独分析 GPU，启用 `FrameRenderer::profile_gpu(true)`。返回值表示设备能否采集时间戳。轮询设备后读取 `renderer.renderer().gpu_timings()`。结果异步返回，计入样本前请检查序列号。若有测量，`upload_ms` 表示实例缓冲区复制时间，`draw_ms` 表示界面绘制区间。参阅[性能检查](performance.md)。

## WESL 材质

启用入口库的 `shaders` 特性。提供名为 `material` 的 WESL 函数，接收归一化 UV 坐标和四个 uniform 参数。在负责显示图像的渲染器上创建一次材质。

```rust
# #[cfg(feature = "shaders")] {
use zest::{gpu::{FrameRenderer, Material}, prelude::*};

fn create(gpu: &mut FrameRenderer) -> Result<Material, zest::gpu::RenderError> {
    Material::new(gpu, r#"
        fn material(uv: vec2<f32>, params: vec4<f32>) -> vec4<f32> {
            return vec4(params.x, uv.y, uv.x, 1.0);
        }
    "#, 256, 128)
}
# }
```

`material.render(&gpu, [0.25, 0., 0., 0.])?` 返回使用该设备纹理的图像控件。用 `ui.add(image)` 提交它。再次渲染会更新同一纹理。独立图像使用独立材质。组件退出使用时调用 `material.remove(&mut gpu)?`。设备更换后重新创建材质。参阅 [GPU 图像测试](../../crates/zest-gpu/tests/material.rs)。
