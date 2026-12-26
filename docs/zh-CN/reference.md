# Zest Rust API 与 Cargo 功能参考

[Zest](README.md) · [文档](index.md) · [English](../reference.md) · [Русский](../ru/reference.md) · **简体中文** · [Español](../es/reference.md) · [日本語](../ja/reference.md) · [Português (Brasil)](../pt-BR/reference.md)

[入门](#创建应用) · [功能](#选择功能集) · [检查](#更多示例和检查) · [示例](demos.md) · [返回 Zest](README.md)

[布局](#保留式-flexbox-布局) · [语义](#语义检查) · [渲染器](#wgpu-渲染器与-wesl-着色器) · [绘制](#display-lists-and-clipping) · [图像](#image-resources) · [编辑](#unicode-editing-model) · [文本](#paragraph-shaping-and-rasterization) · [场景](#scene-updates)

## 创建应用

[从 0.2 升级](#从-02-升级) · [从 0.1 升级](#从-01-升级)

使用 Rust 1.95 或更高版本和[已发布的库](https://crates.io/crates/zest-ui)。

```toml
[dependencies]
zest = { package = "zest-ui", version = "0.3.0", features = ["desktop"] }
```

如果要使用本地仓库，请改用以下依赖配置。

```toml
[dependencies]
zest = { path = "../zest", features = ["desktop"] }
```

```rust
use zest::prelude::*;

fn main() -> zest::desktop::Result {
    let mut name = TextBuffer::new("Zest");
    let mut greeting = String::new();

    run("Hello", move |ui| {
        ui.heading("Welcome");
        let submitted = ui.text_edit(&mut name, "Your name").submitted();
        let clicked = ui.primary_button("Say hello").clicked();
        if submitted || clicked {
            greeting = format!("Hello, {}!", name.text());
        }
        ui.label(&greeting);
    })
}
```

[组件指南](widgets.md)介绍稳定键、自定义组件、布局、输入、主题、图像、后台任务、虚拟化、无窗口测试，以及如何在现有 `wgpu::RenderPass` 中绘制。[编辑器指南](extras.md)涵盖命令、历史、表格、树和面板停靠。[矢量绘图指南](paths.md)介绍贝塞尔路径、画布变换、渐变、裁剪和多重采样。

要测量重绘、编辑、动画、滚动和文本渲染开销，请参见[帧基准测试和 GPU 检查](performance.md)。[图库源代码](../../demos/gallery/src)全部使用公开 API。

### 从 0.2 升级

组件接口 `menu_button` 和 `context_menu` 仍接受单层菜单。如需多层结构，请传入[嵌套命令](widgets.md#嵌套菜单)。穷举匹配角色时需处理 `SemanticRole::MenuBar`。菜单项可以用 `SemanticValue::Expanded` 报告分支展开状态，用 `SemanticValue::Checked` 报告勾选状态。

自定义渲染器需要处理三条新的[显示列表命令](#display-lists-and-clipping)，以支持多色标渐变和隔离图层。该节还列出了新增的绘制错误和帧统计信息。对于图层中会变化的宿主纹理，请在开启应用渲染通道前[准备各个通道](paths.md#隔离图层)。

### 从 0.1 升级

将依赖升级到 `0.3.0`，并保留 `zest` 导入。如果使用结构体字面量构造 `WindowOptions`，请用 `..WindowOptions::new("My app")` 补全新字段 `native_theme`、`decorations` 和 `caption_colors`。调用 [`with_native_theme(true)`](themes.md#平台外观) 跟随系统外观。穷举匹配 `gpu::Backend` 时现在需要添加 `WebGpu` 分支。

## 选择功能集

[选择菜单 API](#选择菜单-api)

| 主 crate 功能 | 包含内容 |
| --- | --- |
| 默认 | ECS 场景、事件、语义查询、带类型的几何数据、资源和绘制命令 |
| `text` | Unicode 缓冲区、选区、IME 和容量有限的撤销与重做 |
| `text-raster` | 文本功能、显式指定字体、文本整形、导航和 CPU 位图 |
| `layout` | 保留式 Flexbox 和 CSS Grid 布局、裁剪、滚动及考虑变换的命中测试 |
| `layout-text` | 使用整形后的文本测量布局 |
| `widgets` | 即时模式 UI、内置控件、Noto 字体、独立持有数据的 CPU 帧和 [F12 检查器](devtools.md) |
| `paths` | 可复用的贝塞尔路径填充和描边 |
| `theme-files` | 组件、带版本的 JSON 主题、文件监视和可视化主题编辑器 |
| `images` | 为组件解码 PNG、JPEG、WebP 和 SVG |
| `shaders` | 将 WESL 材质渲染到组件纹理 |
| `gpu` | 原生 `wgpu` 渲染器、WESL 着色器、纹理和数据回读 |
| `widgets,gpu` | 用于离屏渲染和嵌入 GPU 应用的 `FrameRenderer` |
| `desktop` | 组件、GPU 桥接、winit 窗口、键盘、指针、触控、剪贴板和 IME |
| `shell` | 桌面功能、原生菜单、托盘图标和通知 |
| `dialogs` | 扩展组件和桌面文件、目录选择器 |
| `android` | 组件、GPU 桥接和 Android 的 [NativeActivity 集成](android.md) |
| `ios` | 组件、GPU 桥接和 iOS 上实验性的 [UIKit 集成](ios.md) |
| `accessibility` | 桌面功能和每个窗口的 [AccessKit 桥接](accessibility.md) |
| `extras` | 组件、命令面板、撤销历史、可编辑表格、日历、富文本、图表、浮动通知、树、分栏和停靠 |
| `desktop,extras` | 带有 Material Lab 编辑器扩展的桌面运行器 |
| `immediate` | 在自定义 winit 循环和 wgpu 通道中嵌入窗口（已发布的包） |
| `web` | 适用于 WebAssembly 的浏览器 DOM 和带键列表适配器（已发布的包） |

构建 Android 应用时，启用 `android` 以包含原生宿主及其 Java 桥接。若项目同时面向桌面和 Android，可一起启用 `desktop,android`。

已发布的包还将工作区的 `zest-immediate` 和 `zest-web` 两个 crate 分别作为 `zest::immediate` 和 `zest::web` 提供。请相应启用 `immediate` 和 `web` 功能。启用 `widgets` 后，prelude 同时导出 `Inspect` trait 和同名的派生宏。

`zest::prelude::Ui` 用于构建组件。`zest::Ui` 是 `Scene::update` 使用的底层场景构建器，键需要显式指定。默认构建不依赖窗口、渲染、文本或布局组件。高层 API 的名称在开发期间仍可能变化。

### 选择菜单 API

对于组件，使用 `MenuItem::submenu` 构建一棵树，再调用 [`ui.menu_bar` 或 `ui.vertical_menu`](widgets.md#嵌套菜单)。同一棵树也能传给按钮，或附加为上下文菜单。

对于嵌入窗口，使用嵌套回调。本地工作区的 crate 名为 `zest_immediate`。使用合并后的包时，启用 `immediate` 功能并导入 `zest::immediate::Ui`。菜单栏会根据窗口宽度换行。纵向分组和子菜单向侧面展开。如果新增列会遮住之前的列，子菜单就会在原位打开。滚动命令列表时，返回行始终可见。

```rust
use zest_immediate::Ui;

// 在应用窗口内每帧调用一次。
fn menus(ui: &Ui, grid: &mut bool) -> bool {
    let mut export_png = false;
    ui.menu_bar(|| {
        ui.menu("File", || {
            ui.menu("Export", || {
                export_png = ui.menu_item("PNG");
            });
        });
    });
    ui.vertical_menu(|| {
        ui.menu("View", || {
            ui.menu_item_toggle_no_shortcut("Grid", grid, true);
        });
    });
    export_png
}
```

按 F10 聚焦菜单栏中首个可见标题。用方向键导航，用 Enter 或空格选择。Escape 关闭最深层的弹出菜单。

自定义事件循环可在 `Context::frame` 前调用 `Io::add_key_event`、`Io::add_mouse_pos_event` 和 `Io::add_mouse_button_event`。已使用 `WinitPlatform` 的宿主应确保每个事件只转发一次。自定义编辑器在有焦点的每一帧调用 `Io::request_text_input`，即可避免菜单导航占用自己的按键。`Io::has_keyboard_input` 还会报告按键重复和输入法提交的文本。

## 更多示例和检查

```sh
cargo run -p zest-headless
cargo run -p zest-text-demo
cargo run -p zest-layout-demo
cargo run -p zest-layout-text-demo
cargo run -p zest-quad -- --layout
cargo run -p zest-quad -- --smoke
cargo test --workspace --all-features --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
```

[发布指南](publishing.md)介绍如何从一次 Git 提交导出并测试两个 crates.io 包。

以下各节介绍可独立使用的 [布局](#保留式-flexbox-布局)、[语义](#语义检查)、[渲染器](#wgpu-渲染器与-wesl-着色器)、[绘制](#display-lists-and-clipping)、[图像](#image-resources)、[编辑](#unicode-editing-model)、[文本栅格化](#paragraph-shaping-and-rasterization)和[场景](#scene-updates) API。`zest-quad` 示例自行实现底层绑定并演示各个子系统。

## 保留式 Flexbox 布局

[尺寸与布局快照](#尺寸与布局快照) · [比较布局快照](#比较布局快照) · [命中测试与语义视图](#命中测试与语义视图) · [滚动到语义目标](#滚动到语义目标) · [裁剪和滚动偏移](#裁剪和滚动偏移) · [规划滚动或显示目标](#规划滚动或显示目标) · [文本测量](#文本测量) · [布局示例中的键盘和指针操作](#布局示例中的键盘和指针操作) · [激活和事件路由](#激活和事件路由) · [延迟命令与绘制失效](#延迟命令与绘制失效) · [启用状态、焦点和模态作用域](#启用状态焦点和模态作用域)

默认使用 Flexbox。要显式定义网格轨道，将 `Style::grid` 设为 `Some(Grid { columns, rows })`，并用 `Style::cell` 指定位置和跨度。两种布局共用文本测量、滚动、变换和命中测试代码。参见[组件示例](widgets.md#网格和控件样式)。

在 `zest` 中启用 `layout` 功能即可使用 `zest::layout`，也可以直接依赖 `zest-layout`。它在内部维护一棵 [Taffy 0.15.1](https://docs.rs/taffy/0.15.1/taffy/) 树，以场景的 `WidgetId` 为键。Taffy 和 ECS 的节点 ID 不对外公开。主 crate 默认不包含此依赖。布局计算无需字体、窗口或 GPU。

```rust
use zest::{Scene, geometry::Size, layout::{LayoutTree, Length, Style}};

let mut scene = Scene::default();
let mut save = None;
scene.update(|ui| save = Some(ui.button("save", "Save"))).unwrap();
let mut layout = LayoutTree::default();
layout.sync(&scene, |_| Style {
    width: Length::Px(100.0),
    height: Length::Px(24.0),
    ..Default::default()
}).unwrap();
let frame = layout.compute(Size::new(400.0, 200.0)).unwrap();
let bounds = frame.snapshot.bounds(&save.unwrap()).unwrap();
assert_eq!(bounds.size.width, 100.0);
```

### 尺寸与布局快照

`Style` 支持行列换行、自动尺寸、像素或百分比尺寸（0.5 表示 50%）、最小尺寸、内边距、间隙、弹性增长与收缩，以及主轴和交叉轴对齐。最小尺寸默认为零。

叶节点使用调用方的 `intrinsic_size` 确定自动内容尺寸，非空容器则测量子节点。文本、字体或其他内容变化时，需提供新的固有尺寸。下文的可选文本适配器可根据字体和可用宽度测量。场景根节点位于一个与视口等大、采用拉伸对齐的内部纵向列中。

`sync` 会遍历整个场景，在更改任何布局节点前执行样式回调。无效样式或回调中的 panic 不会破坏已接受的树和快照。它只更新有变化的样式和子节点列表，按键重排时保留节点，移除未声明的节点。`Scene::update_children` 的局部更新会在下一次完整布局同步时生效。悬停、焦点和标签变化不会使布局失效，除非提供的样式或尺寸也发生了变化。

`compute` 按声明顺序返回未取整的绝对 `Rect<Logical>` 边界，父节点排在子节点之前。Taffy 使用 f32 逻辑像素计算，DPI 换算由绘制或平台代码负责。支持零尺寸视口。无效尺寸会被拒绝，非有限坐标或计算出的负尺寸不会发布。

即使发生编辑或错误，已有的快照克隆也保持不可变。已接受的布局输入尚待计算时，`snapshot()` 返回 None。输入不变会复用同一快照，不调用 Taffy。其他更新则在约束允许时复用 Taffy 保留的缓存。`SyncStats` 统计变化的节点和子节点列表。`ComputeStats` 报告引擎执行情况与固有尺寸测量调用次数，不统计节点访问总数。

### 比较布局快照

`new.changes_since(&old)` 比较已计算的快照，不改变场景、布局引擎或任一快照。`LayoutChanges` 中的 `added` 和 `changed` 按新声明顺序列出 ID，`removed` 则按旧顺序排列。比较保留节点时，包括不可见节点在内，会检查投影后和未滚动时的边界、实际裁剪区域、滚动指标、父节点和对子节点的裁剪策略。

`order_changed` 比较整个声明序列，因此增删节点也会设置该标志。即使布局为空，`viewport_changed` 也可能为 true。`is_empty()` 检查所有列表和标志。

若两个快照共享同一份数据，比较会立即返回空结果。否则会使用已有标识索引遍历两个快照。独立计算得到的相同几何信息也不会产生差异。输入样式、文本、外观和实体代次不参与比较。用相同键重建且布局相同的节点可能被视为相等，因此还要结合场景的重绘失效标记判断。新旧边界仍保留在各自的快照中，可用于决定是否重绘。

此 API 不计算脏矩形、不运行布局、不修改场景标志，也不调度帧。布局预览会标记新增和变化的节点需要绘制。若视口或顺序变化，或有节点被移除，则标记根节点，随后重绘整帧。即使没有更新场景声明，几何变化也会触发重绘失效。几何不变则保持绘制状态干净。裁剪和滚动变化时仍可复用文本及图像缓存。

无窗口的 `zest-layout-demo` 会检查重排后的标识、焦点和悬停、小数边界、快照和缓存复用，以及将布局边界显式转换为四边形的过程。用 `Style::wrap` 开启弹性换行，用 `Style::absolute` 在正常布局流外指定逻辑位置。高层构建器通过 `Panel` 提供两种设置。

### 命中测试与语义视图

`LayoutSnapshot::hit_test(point, |id| accepts(id))` 在快照声明顺序中查找最后一个符合条件的布局框。按同样的顺序绘制即可保持一致的层叠关系。命中范围会裁剪到视口，使用逻辑坐标和半开矩形边界。空框会被忽略，非有限坐标和视口外的点会被拒绝。调用方可用谓词排除容器、禁用节点或不可交互节点。

处理位置输入前请使用最新计算的几何信息。旧快照不可变，无法自行检测场景编辑。命中测试考虑所有祖先蒙版和节点自身的裁剪半径。在有自定义变换的画布内选取对象时，还需要应用相应的逆变换。

`layout.semantic_view(&semantic_snapshot)` 在 `zest::layout` 中创建不可变的 `SemanticView`，按 `WidgetId` 关联已发布的观测结果。克隆保留同样的布局和语义数据。`nodes()` 遵循语义声明顺序。`node(id)`、`find(query)` 和 `find_all(query)` 提供 `SemanticViewNode`，其中包含语义节点和可选的 `&LayoutBox`。可以区分几何信息缺失与已知布局框位于视口外或祖先裁剪区域外的情况。通过几何信息仍可访问投影后和滚动前的边界、裁剪以及滚动指标。

`visible_bounds()` 和 `is_visible()` 检查边框矩形在视口和祖先裁剪后是否仍有正的逻辑面积。`find_visible(query)` 先应用这个过滤条件，再要求匹配项唯一。`find_visible_target` 绑定该匹配项被观测到的语义代次。几何信息缺失、为空或被完全裁剪的节点会被排除。禁用或被模态范围阻挡的节点仍保留，除非语义查询将其滤除。

用 `input_allowed(true)` 指定输入条件。`hit_test(point, |node| accepts(node))` 与布局采用相同的逆绘制顺序和半开裁剪边界，将语义节点传给谓词，跳过仅有布局的节点。矩形可见性判断不检查遮挡或物理像素的最小尺寸。自定义覆盖层和变换仍由应用处理。

处理输入前，需配对来自同一已同步场景的、相互兼容的最新快照。合并操作无法证明数据来源，也无法确认布局和样式是否最新。目标代次来自语义观测，因此复用相同布局不会把旧语义绑定更新到重建的节点。执行操作时仍要检查当前场景、所属窗口和可见性策略。

构建或查询视图不会执行布局、整形、上传或状态修改。默认的布局功能仍然独立于字体和 GPU。无窗口和 GPU 冒烟测试会在裁剪和滚动时，将语义命中与可见目标同场景输入和渲染出的像素进行比较。

### 滚动到语义目标

`SemanticView::reveal_target(&target)` 将按最近边缘滚动的建议绑定到观测到的目标和每个需要改变滚动位置的容器实例。`SemanticRevealPlan` 提供目标、原始布局、预测的可见边界以及从内到外排列的 `SemanticScrollAdjustment`，各项使用限制到有效范围的绝对偏移量。几何信息缺失、边界不可达或为空、缺少对应的语义容器，或目标绑定不匹配时返回 None。对禁用或被模态范围阻挡的观测对象仍可制订计划。

应用偏移量前，请用刚同步的几何信息调用 `plan.can_apply(&scene, &current_layout)`。必须使用原始布局快照本身，目标和需修改的容器仍须存活且当前可接收输入。重建或来自其他场景的实例、新布局快照（即使独立计算出的几何信息相同）、已禁用的目标以及当前模态范围之外的容器都无法通过检查。

空计划无需未变动的外层容器具备输入权限。此检查无法保证调用方已同步样式或使用了互相兼容的快照。

调用方把所有已接受的偏移量应用到样式，重新计算布局，并在聚焦或分发操作前检查当前可见性和目标是否可以接受输入。非空计划改变了几何信息后，再次使用前需要获取新计划。规划和验证本身不会触发滚动或设置焦点。

预览中的语义辅助函数通过这一路径显示隐藏目标，随后走共享激活流程，检查当前物理像素和窗口。已经可见的目标保留原有滚动位置。单元测试和 GPU 测试覆盖容器的模态限制、失效绑定、最近边缘滚动，以及无需重新整形和上传文本的选中效果绘制。

### 裁剪和滚动偏移

`Style::clip_children`（默认为 false）在逻辑坐标中将后代的裁剪区域与当前节点的边框矩形求交。它作用于两个轴，并穿过自身不裁剪的后代继续传播。不裁剪的父节点允许溢出，开启裁剪且区域为空的父节点会隐藏后代。每个 `LayoutBox::clip` 都考虑视口和所有启用裁剪的祖先。节点自身的绘制不会因此被限制在自己的边界内。

单独裁剪不会改变 `bounds`。`LayoutSnapshot::visible_bounds(id)`（`LayoutBox` 也提供此方法）返回矩形的可见交集。对空节点、完全被裁剪的节点和未知节点，则返回 None。

设置 `Style::clip_radius` 可将裁剪区域变为圆角。最大半径为原框较短边的一半。`visible_bounds` 在圆角处给出保守的矩形范围。对点进行测试时，使用 `LayoutBox::contains`。

绘制每个节点时，使用与命中测试相同的实际裁剪区域。

```rust
use zest::paint::Quad;

for node in snapshot.boxes() {
    painter.with_clips(node.clip, node.ancestor_clips(), |painter| {
        painter.quad(Quad { bounds: node.bounds, color: [0.1, 0.4, 0.8, 1.0] })
    })?;
}
```

只修改裁剪或滚动会创建新的不可变快照，无需再次运行 Taffy 或测量文本（`ComputeStats::performed == false`）。设置未变时会复用同一快照。几何和样式变化仍使用常规布局缓存。旧快照保留原来的裁剪区域和位置。绘制容器自身的背景时使用其指定半径。绘制滚动条等覆盖层时使用 `&node.rounded_clips`，以包含容器自身的蒙版。

`Style::scroll_offset: Point<Logical>` 为启用裁剪的容器请求非负、有限的内容偏移。后代向偏移的反方向移动，容器自身的边框和裁剪区域保持不动。支持两个轴。`clip_children` 为 false 时偏移不生效。

`LayoutSnapshot::scroll(id)`（也可读取 `LayoutBox::scroll` 字段）返回 `ScrollMetrics { offset, max_offset }`，包含限制到有效范围后实际应用的位置和最大允许位置。过大的有限值会被安全处理。无效请求会在发生任何修改前使整次同步被拒绝。

滚动范围包括后代在正方向的溢出和末端内边距。溢出会穿过不裁剪的后代，但止于启用裁剪的子节点边框。嵌套滚动容器根据未滚动的布局分别计算范围。调整大小或内容变化时会重新计算范围，并将请求的位置重新限制到有效区间。空容器没有滚动范围。原点之前的负方向溢出不可达。

组件层利用这些范围路由滚轮和触摸平移。需要滚动文本时请在外面包一层容器，叶节点自己的位图不算滚动内容。

`LayoutBox::layout_bounds` 保存未滚动的绝对几何信息。`bounds` 含有所有祖先滚动后投影出的位置。绘制、裁剪、可见边界和命中测试都使用同一投影。尺寸和文本测量结果不变。核心场景独立于几何信息。在滚动或恢复焦点时，应依据当前快照更新输入资格，必要时取消手势。

### 规划滚动或显示目标

`LayoutSnapshot::reveal_plan(id)` 计算只读的 `RevealPlan`，按由内到外的顺序列出需要改变的祖先及其绝对 `ScrollAdjustment { widget, offset }` 值。将它们应用到对应节点的样式，然后重新同步和计算。`visible_bounds` 预测所有变更生效后的可见部分，并考虑视口。小目标按能容纳它的最近边缘对齐。大目标会填满滚动视口，若已经覆盖整个视口则保持不动。

内层裁剪只将可见部分传给外层，避免外层不必要的移动。已可见的目标可能返回空列表。未知、为空或完全不可达的目标返回 None。规划不会修改场景和快照、运行 Taffy 或测量文本。请使用最新快照并检查场景中的操作资格。计划不携带实体代次或输入及模态权限。

`LayoutSnapshot::scroll_plan(target, delta, boundary)` 在目标及其启用裁剪的祖先之间传递有符号的逻辑偏移增量。正分量会增大偏移量。调用前，请将标准化后的滚轮内容位移取反。每个滚动视口只消耗可用的移动量，并在各轴上独立将剩余量向外传递。

`ScrollPlan::adjustments` 包含由内到外排列的绝对 `ScrollAdjustment` 偏移量。将其应用到样式并重新同步和计算。`remaining` 保存整个链条未使用的位移。不裁剪的节点直接传递位移。从容器开始时会包含该容器，并跳过兄弟分支。

可选边界是停止传递的目标或其祖先（包含端点），如当前模态根节点。如果边界未知、与目标无关，或增量不是有限值，计划会被拒绝且不做任何修改。请求为零或整条链都无法再滚动时，调整列表为空。

规划使用最新的不可变快照，不计算布局或测量文本，也不检查场景中的输入资格或实体代次。应用前要通过当前命中测试和场景权限选择起点。应用可以丢弃剩余位移或将其转发给其他处理者。如果边界用于限制输入，例如模态对话框，应丢弃剩余位移。

`ScrollbarGeometry::new(track, Axis::{Row, Column}, viewport_extent, metrics, min_thumb)` 为自定义绘制和输入提供统一的逻辑轨道与滑块几何信息。Row 表示水平，Column 表示垂直。轨道为空、无效或没有溢出时隐藏滚动条。过大的有限偏移会被限制，滑块最小尺寸也不会超过轨道。即使指标是很大的有限值，比例尺寸和拖动映射也能避免数值溢出。

`hit_test` 使用半开边界。`grab_offset` 记录按在滑块上的位置，防止拖动时跳变。`drag_offset` 会限制捕获后移出轨道的指针位置。`page_offset` 根据按下位置在滑块之前或之后移动一个视口。如果轨道短到滑块没有移动空间，会保留偏移而不执行除法。此工具不持有场景组件或捕获状态。几何或范围变化时，调用方需取消拖动。

### 文本测量

启用主 crate 的 `layout-text` 功能（或 `zest-layout/text`），即可将整形后的文本用于 Flexbox 叶节点测量。创建 `TextContent::new(raster.shape(text, families, ShapeOptions { font_size, scale })?)`，然后调用 `layout.sync_with_text(&scene, |id| (style, optional_text_content))`。非空容器不能包含待测量的文本。没有文本的叶节点仍使用 `Style::intrinsic_size` 作为回退值。普通的 `sync` 会清除可测量的文本内容。

文本测量接收 Taffy 扣除内边距后的已知内容尺寸和可用宽度。对于 min-content 和 max-content 请求，会根据实际断行规则进行测量。宽度确定后会重新排版，宽度为零时也一样。已知尺寸保持固定。视口变窄或变宽时会复用同一份整形结果，因此段落高度和后续兄弟节点的位置可以调整，无需栅格化字形。

克隆 `TextContent` 会保留标识和已有测量缓存。文本、字体或回退字体、字号或 DPI 变化后，应为替代内容重新整形。新标识会使节点和依赖它的尺寸失效。只改颜色则无需重新整形。若测量失败，不发布快照，重试前会清空占位测量缓存。`SyncStats::content_changed` 将内容替换与样式变化分开统计。

`zest-layout-text-demo` 内嵌已有的授权示例字体，检查 Unicode 和从右向左文本的换行、内边距、兄弟节点移动、内容替换和缓存复用。CI 工作流会运行该示例。单独使用 `layout` 功能不会引入字体或整形依赖。`widgets` 功能可自动绘制文本，并独立缓存整形结果和可见位图。

### 布局示例中的键盘和指针操作

`cargo run -p zest-quad -- --layout` 打开响应式文本预览。调整大小时，标签会重新换行，后面的标记会根据场景布局边界移动。渲染复用测量时的文本整形结果，每个标签保留一个段落和一张图像。宽度不变时，调整颜色和位置会复用这些图像。宽度、内容或 DPI 变化时会重建图像并回收旧纹理。

GPU 恢复后可重新上传 CPU 保留的段落，无需重复整形。预览会按视口裁剪，限制列宽以方便阅读，在内容宽度不足一个物理像素时省略文本，并支持空视口。

悬停会高亮标签或标记，按下鼠标主键会使它获得焦点。在同一节点上松开可切换选中状态（绿色下划线或标记）。移出时按压暂时失效，捕获不会转移，移回后重新生效。按下空白处清除焦点。

Tab 和 Shift+Tab 按声明顺序循环访问可交互的有效节点，列的滚动视口会滚动到隐藏的目标。跳过禁用、被模态范围阻挡或因裁剪而不可达的节点。松开 Enter 或空格时切换选中状态。按键重复和合成按键无法激活节点。不支持的修饰键会取消尚未完成的按压。

**F2** 切换正文标签的启用状态。禁用的标签会变暗，拒绝指针或键盘激活，Tab 导航会跳过它，但会保留选中状态。重新启用后会对静止指针重新执行命中测试，不恢复原来的焦点或按下状态。

**F3** 将输入限制在正文标签内，并用琥珀色标出其上边缘。其他节点变暗且不接受点击，Tab 和 Shift+Tab 始终在此范围内移动。Esc 或 F3 关闭该范围，若原焦点仍可见且可用则恢复焦点。用 F2 禁用此标签也会关闭该范围。这些快捷键忽略合成事件和按键重复。

**F4** 将列裁剪到固定的 96.25 逻辑像素边框高度，再按一次允许溢出。文本和标记的布局边界及纹理保持不变。绘制、指针命中、Tab 和焦点恢复都使用相同的祖先有效裁剪区域。可见部分的宽或高不足一个物理像素时不可操作。更改裁剪会取消待处理手势，并在处理后续输入前重新检测静止指针。

键盘导航会先应用滚动显示计划，再检查新焦点节点是否可见。这在两个方向都有效，也适用于模态范围内焦点 ID 不变但需要调整滚动的情况。对已可见或覆盖整个视口的目标反复执行显示操作不会改变快照。鼠标输入仍要求当前边界可见，且宽高至少各有一个物理像素。

启用 F4 裁剪时，滚轮会滚动指针下的列。每行增量对应 36 个逻辑像素，触控板像素值会除以窗口的 DPI 缩放系数。按住 Shift 时，纯垂直增量会转为水平增量。不支持的修饰键和非有限增量会被忽略。位置限制在两端，到达边界后未产生移动的操作会复用快照。

滚轮事件从最上层可接收输入的框开始，使用 `scroll_plan` 路由，容器内边距和滚动条轨道也算在内。模态作用域在根节点截断这条链，因此不能滚动的模态叶节点不会带动外层容器滚动。禁用或失焦的列拒绝滚动。零增量或非有限增量会被忽略，不会取消正在进行的滚动条拖动。

滚动会重新检测静止指针并取消手势。焦点节点完全隐藏时会清除焦点。调整大小会重新限制位置，关闭 F4 则重置位置。仍可复用文本段落和 GPU 图像。

被裁剪的列在右内边距中绘制一条垂直滚动条。拖动滑块可移动内容，点击轨道可翻一页（按住不会重复）。滑块和轨道输入优先于场景命中，不会激活下方节点或让其获得焦点。指针移出轨道后仍保持捕获直到松开。移出窗口后能否收到捕获事件取决于平台。

尺寸或 DPI 变化、节点协调、失焦、窗口被遮挡、禁用根节点、进入模态范围、滚轮滚动或键盘命令都会取消拖动。内容不变的重绘会保持拖动。按 Esc 会先取消拖动，再处理关闭作用域或窗口的操作。

没有溢出、列已禁用或太小，以及有模态范围打开时，覆盖层会隐藏。此预览覆盖层用于演示几何和输入，不提供场景滚动条组件或无障碍实现。它只更改四边形，无需上传文本。

如果目标无法露出至少一个物理像素的宽度和高度，则会被跳过。处理指针、键盘和滚轮输入前会刷新几何信息。调整大小时会重新检测静止指针。DPI 改变时丢弃过期的指针坐标。带键节点只要仍可见，就会保留焦点。窗口失焦会清除悬停、焦点和修饰键状态，并重置尚未完成的手势。

几何、DPI、遮挡变化和 Tab 切换都会取消待处理手势而不触发激活。按键重排会保留焦点和选中状态，移除节点则清除它们。这些变化会更新场景标志和绘制，不使布局、段落或文本图像失效。在同一目标内重复移动不会请求重绘。

**F6** 允许列拦截子节点的激活，并将列的上边缘标为橙色。点击、Enter 和空格仍会显示按下与焦点反馈，但不执行选中操作。再按 F6 恢复正常激活。F3 模态范围会从事件路径中排除外层列，因此该范围内的激活仍然有效。

**F7** 允许列在子节点成功激活后把焦点移到页脚，并用青色标出下边缘。焦点变化前仍会先对原先激活的节点应用选中操作。若激活被阻止，或模态事件路径不包含该列，则不会安排此次焦点变化。再按 F7 恢复正常焦点行为。

默认示例仍负责文本和 IME 编辑。没有打开模态范围且未拖动滚动条时，Esc 会关闭布局窗口。位图预算仍然有效。布局冒烟测试使用受控的输入回放验证状态和高亮像素，并忽略实时指针与 Tab 输入以保证截图可复现。原生键盘和窗口焦点，以及窗口外松开事件的投递仍需在相应平台上验证。

### 激活和事件路由

`zest::input::ActivationState` 提供预览所用的、不依赖窗口的手势控制器。每个场景和主指针组合保留一个控制器，传入允许操作的命中目标或焦点节点，并且只处理一次返回的 `InputResult::activated`。`WidgetState::pressed()` 复用已有标志组件，在不改变 ECS 原型的情况下标记需要重绘。捕获会记录场景标识和实体代次，因此删除后用同一键重建的节点不能完成前一个实例的手势。

场景或焦点变化后调用 `reconcile`，几何信息或可操作性变化后调用 `cancel`，窗口失去输入控制权时调用 `reset`。取消会保留仍按住的输入标志，直到松开。重置会清除这些标志。丢弃或切换控制器前，用其所属场景执行重置。这是逻辑捕获，窗口后端须负责投递窗口外的释放事件。控制器不会锁定光标。

`zest::event` 提供类型化的同步事件路由，无需窗口、布局或 GPU。`Scene::dispatch_event(target, &mut payload, handler)` 将 `EventContext` 和可变的事件数据传给每个节点的处理器。先从最外层祖先到父节点进行捕获，投递到目标一次，再从父节点向最外层祖先冒泡。`dispatch_focused_event` 选择当前焦点节点。只用于标识的 `push_id` 作用域会被跳过。

当前模态根节点是包含在内的边界，不调用范围外的处理器。对于未知、禁用或被模态范围阻挡的目标，返回 `None`，不调用处理器也不修改事件数据。

返回 `EventControl::Continue`、`StopPropagation`、`PreventDefault` 或 `Consume`（停止传播并阻止默认操作）。仅停止传播仍允许执行默认操作，即使捕获在投递到目标前就已停止。阻止默认操作的决定对后续处理器持续有效，`EventContext::default_prevented` 会报告之前是否已阻止。`DispatchResult` 报告访问次数、是否投递到目标、是否停止传播及是否阻止默认操作。仅当结果是 `Some(result)` 且满足 `!result.default_prevented` 时，才执行应用或组件的默认操作。布局预览对指针和键盘的选择操作都使用此路径。

处理器可以在不可变借用场景的同时修改应用状态和类型化事件数据。将节点协调或焦点变更记录为待执行操作，分发结束后再应用。嵌套事件分发各自维护传播和默认操作状态。`EventContext::scene()` 提供正在路由的场景，供只读查询和绑定命令使用。

每次分发都读取当前层级结构。键被重建后会指向新节点。应另行验证排队或过期的输入。`ActivationState` 检查手势的实体代次，按位置选取则需要最新几何信息。路由本身不会自动激活、聚焦、捕获输入或标记重绘。

`EventHandlers<E, S>::new(&scene)` 保存组件的类型化回调，每个组件在每个阶段各有一个回调。`set(&scene, id, phase, callback)` 建立或替换这一绑定。回调接收 `EventContext`、`&mut E` 和表示应用状态的 `&mut S`。可以拥有捕获的数据，无需满足 Send 或 Sync 约束，但捕获的生命周期必须是 `'static`。临时应用状态通过 `S` 传递。

`dispatch(&scene, target, &mut event, &mut state)` 和 `dispatch_focused` 使用相同的场景路由和事件控制规则。没有回调的节点会继续传递。`visits` 统计路由经过的节点及阶段，并非回调的调用次数。预览通过此 API 注册父节点拦截器。无窗口示例注册一个按钮操作，用来更新应用状态并阻止默认操作。

注册表属于创建时的场景。按键重排或更改标签时，绑定会保留确切的实体代次。删除后重建的节点不会继承旧回调。请显式调用 `set` 为新节点绑定回调。禁用或被模态范围阻挡的节点保留绑定，但不接收事件。

`prune(&scene)` 在协调后移除过期回调并返回移除数量。即使没有清理，投递时也会跳过它们。`len` 仍将未移除的过期条目计入长度。`remove(id, phase)`、替换和 `clear` 会释放回调所拥有的捕获数据。

其他场景不能进行绑定或分发。传入其他场景进行清理不会改变注册表。分发时注册表被可变借用，需在分发结束后再修改绑定和场景。不同的注册表可以分别处理不同事件类型。同一注册表不支持递归分发。

### 延迟命令与绘制失效

`zest::commands::SceneCommands::new(&scene)` 收集场景编辑，留待事件分发后应用。传入场景和目标 ID，将 `focus`、`set_enabled`、`push_modal` 或 `invalidate_paint` 加入队列。未知目标或来自其他场景的目标会返回 false，不会入队。入队时绑定确切的实体代次。按键重排或更改标签时保留绑定。已删除或重建的节点会被跳过。

`clear_focus()` 和 `pop_modal()` 是场景级操作，针对当前焦点和栈执行，不保存目标。这些方法只负责入队。调用 `apply(&mut scene)` 按插入顺序执行。前面的命令可以改变后续命令的可执行性，例如先启用再聚焦，先压栈再弹栈。应用命令时遵循当时的焦点、可用性和模态规则。

`apply` 返回 `Some(CommandStats { applied, skipped, changed })` 并清空所属场景的队列。已接受但无实际效果的命令计为已应用，过期或被拒绝的命令计为已跳过。`changed` 也统计禁用祖先下的局部可用性变化。传入其他场景时返回 None，并保留整个队列。`len`、`is_empty` 和 `clear` 用于检查或丢弃待执行操作。

队列按顺序执行，不具备事务性。它不会重建声明、执行布局、命中测试或渲染。应用后，应在下一次依赖相关数据的输入前协调输入控制器，刷新几何和操作资格。示例会在事件分发和原有默认选择操作完成后，应用 F7 冒泡处理器请求的焦点变化，然后刷新输入。入队独立于默认操作是否被阻止。处理器必须明确决定默认操作被阻止后，自己的请求是否仍应执行。

`Scene::needs_paint()` 报告场景中待处理的外观或结构变化。`paint_invalidation()` 返回一个不消耗待处理工作的 `PaintInvalidation` 快照。`widgets` 按声明的前序遍历顺序列出当前需要重绘的节点，包括已禁用或被模态范围阻挡的节点。`structure_changed` 记录添加、删除和重排。纯标识作用域会被省略。

即使移除了最后一个根节点、`widgets` 为空，`structure_changed` 仍会指出存在待处理工作，以便清除旧帧。这是粗粒度信号，尚未实现脏矩形计算和自动提取显示列表。

`take_paint_invalidation()` 返回待处理工作，仅清除绘制标志和结构变化信号。焦点、悬停、按下状态和输入所有权会保留。后续变化单独累积。这只是在 CPU 端取走工作，并不代表 GPU 已确认完成。如果在渲染前取走工作，请在失败或挂起时保留返回值以便重试。

另一种做法是先查看，等完整帧成功渲染且期间没有其他场景编辑后再取走。布局示例采用此方式。跳帧、挂起、需要调整大小以及冒烟测试中只清屏的帧都会保留待处理工作。

应用自己持有的视觉状态发生变化时，在事件分发后调用 `invalidate_paint(id)`。重复标记会合并。未知 ID 返回 false。已知节点即使不能接受输入也可标记。预览会标记原选中项、新选中项和父节点的拦截指示。标记或取走绘制工作不会影响布局、段落、GPU 图像或 ECS 原型。

初步查询会扫描节点，收集或取走工作时遍历整个层级。即使场景没有待绘标志，窗口重新露出、外部样式或布局变化、调整大小和设备恢复也可能需要重绘。调用方仍需负责安排重绘并选择重绘区域。

### 启用状态、焦点和模态作用域

`Scene::set_enabled(id, enabled)` 修改保留的局部设置。实际值 `WidgetState::enabled()` 会考虑已禁用的祖先。即使子节点本身启用，也不能覆盖容器的禁用状态。用 `Scene::locally_enabled` 读取局部设置。新子节点继承实际可用状态，局部更新时也一样。重排和标签更改保留局部设置，删除则会重置。

传播可用状态时只遍历受影响的子树，标记外观变化的节点需要重绘，并立即清除悬停、焦点、按下和捕获标志。即使在下一次输入前重新启用，也无法恢复旧手势。这些标志共用现有的 ECS 组件，不影响布局或原型。`focus` 和 `set_hovered(true)` 拒绝已禁用的目标。可用状态改变后，调用方要更新自己的命中目标。

`Scene::focus_next(FocusDirection::{Forward, Backward}, predicate)` 按声明的前序遍历顺序循环访问已启用、可聚焦的控件，跳过静态或禁用的子树。谓词指定应用的额外条件，例如是否处于当前视口内。原焦点被排除时，从首个或末个候选项开始。无候选项时清除焦点。方法返回焦点是否发生变化。预览也使用这套遍历逻辑。

`Scene::push_modal(root)` 和 `pop_modal()` 管理模态输入作用域栈。只有最内层的 `modal_root()` 及其后代可以接收输入。`input_allowed(id)` 还会检查实际可用性，命中测试时应使用它。显式聚焦、悬停、激活和 Tab 遍历都遵循同一边界。作用域根节点可以是容器或单个按钮。嵌套根节点必须位于当前范围内。无效入栈或对空栈出栈会返回 false，不做修改。

打开时会保留范围内仍有效的焦点，否则选择第一个已启用的按钮。空作用域会限制输入，但没有组件获得焦点。关闭时，只有原来的 ECS 实体代次在外层作用域中仍然有效且可用，才会恢复保存的焦点。否则焦点保持为空。

移除或禁用根节点会关闭该作用域以及所有嵌套作用域，并恢复打开被关闭的最外层作用域之前的焦点。重新启用或重建根节点不会自动重新打开这些范围。重排会保留仍有效的作用域。

每次成功切换作用域都会取消所有进行中的手势，包括新范围内的手势，清除不再允许的悬停状态，并将场景标记为需要重绘。文本和布局缓存、启用设置与 ECS 原型保持不变。作用域变化后，在读取缓存的捕获状态前调用 `ActivationState::reconcile`。

此 API 负责输入边界。应用负责绘制覆盖层和门户、筛选可见性、处理外部点击和窗口生命周期。预览在点击范围外时保留焦点，窗口失焦时保留作用域，并根据当前几何清除恢复后被裁剪的焦点。组件层的 `Ui::modal` 提供居中的可滚动对话框和焦点恢复。

## 语义检查

[语义变化与目标生命周期](#语义变化与目标生命周期)

`Scene::semantic_snapshot()` 将层级、名称、角色和交互状态复制到不可变的 `zest::semantics::SemanticSnapshot` 中。克隆共享快照持有的数据。节点协调后仍可读取旧的观测结果，无需借用场景。`nodes()` 按声明前序遍历，`roots()` 保持根节点顺序，`node(id)` 使用与布局和事件相同的稳定 `WidgetId` 进行查找。纯标识作用域会被省略。

`SemanticNode` 提供父子关系、语义名称、可选描述和测试 ID、角色以及可选的类型化值。内置控件可提供勾选、选中、展开、数值范围和已提交文本等值。名称默认来自场景标签，容器的初始名称为空。

状态会报告实际启用状态、焦点、悬停、按下和是否允许输入，最后一项包含当前模态边界。绘制与捕获的内部记录不包含在内，读取快照不会消耗待处理的绘制工作。

`snapshot.find(SemanticQuery::new().role(SemanticRole::Button).named("Save"))` 要求有且只有一个匹配。无匹配时返回 `FindError::NotFound`，有多个匹配时返回 `FindError::Ambiguous`，并按声明顺序列出所有匹配 ID。`find_all(query)` 返回所有匹配结果。查询过滤条件 `role`、`named`、`test_id`、`id`、`value`、`within`、`enabled` 和 `input_allowed` 以逻辑与组合。名称必须完全匹配，包括大小写和 Unicode 字符。`within(id)` 包含该节点及其后代。未知作用域没有匹配结果。除非显式过滤，禁用或被模态范围阻挡的节点仍可被观测到。

`Ui::set_semantics(&id, SemanticProperties::default().named("Save document") .described("Writes the open document").test_id("save"))` 为已经声明的节点提供声明元数据。ID 未知或节点尚未声明时返回 false。语义名称可独立于绘制出的标签描述图标按钮。`None` 使用标签作为回退值。显式设置的空名称仍为空。描述和测试 ID 可选，空字符串与未设置是两种不同状态。

测试 ID 不改变 `WidgetId`，也不改变事件和焦点所用的标识。不同可复用组件可以有重复的测试 ID。将 `test_id` 与 `within` 或其他过滤条件组合，避免匹配不唯一的错误。

```rust
use zest::{
    Scene,
    semantics::{SemanticProperties, SemanticQuery},
};

let mut scene = Scene::default();
scene.update(|ui| {
    for panel in ["draft", "published"] {
        let id = ui.container(panel, |ui| {
            let save = ui.button("save", "Save");
            ui.set_semantics(&save, SemanticProperties::default().test_id("save"));
        });
        ui.set_semantics(&id, SemanticProperties::default().test_id(panel));
    }
}).unwrap();

let tree = scene.semantic_snapshot();
let saves = SemanticQuery::new().test_id("save");
assert_eq!(tree.find_all(saves).len(), 2);

let draft = tree.find(SemanticQuery::new().test_id("draft")).unwrap();
let button = tree.find(saves.within(&draft.id)).unwrap();
assert_eq!(button.parent.as_ref(), Some(&draft.id));
```

元数据的生命周期与声明一致。重新声明时省略元数据或显式设置默认属性，都会恢复默认值。局部更新会保留根节点和未触及分支的元数据。重复赋值会替换全部属性，声明失败则保留已接受的元数据。

只有元数据发生变化时，`UpdateStats::updated` 会计入这次更新，绘制标志、布局、段落和图像缓存以及 ECS 原型都不变。当前快照显示新属性，旧快照保留原观测结果。

布局预览使用 `layout.root`、`layout.title`、`layout.body` 和 `layout.footer` 测试 ID，并为页脚设置单独的语义名称和描述。GPU 冒烟测试会验证改变这些属性后，绘制快照仍是原先那一份，像素也完全相同。

### 语义变化与目标生命周期

`current.changes_since(&previous)` 生成 `SemanticChanges`。`added`、`changed` 和 `replaced` 按当前声明前序排列，`removed` 则沿用旧顺序。角色、元数据、父子关系或观测状态的差异都会被视为节点变化。如果路径相同但实体代次或场景发生了变化，即使节点数据完全一致，也只会出现在 `replaced` 中。其他列表互不重叠。内部实例标记用于区分这些情况，无需在节点、查询诊断或快照的 Debug 输出中公开 ECS 句柄。

`order_changed` 比较完整的节点序列，包括增删。`roots_changed` 比较根节点 ID 及其顺序。`modal_changed` 比较最内层模态根的路径和实例，也包括空作用域。`is_empty()` 检查所有列表和标志。共享存储的快照会立即得到空差异，`same_snapshot` 检查是否共用存储。对未变的数据和实例进行独立观测，也会得到空差异。其他情况下会使用现有索引遍历两个列表。

这里只比较两个端点。观测之间短暂的焦点和按下变化，以及未发布的模态栈深度不会被计入。几何及绘制记录独立处理。因此，重建的组件可能需要替换语义节点，同时仍复用相同的布局和绘制。使用方从相应快照读取新旧节点数据并确定更新顺序。比较本身不会发布平台更新，也不会消耗场景失效标志。

`snapshot.target(id)` 和 `find_target(query)` 创建不透明的 `SemanticTarget`，绑定到观测到的场景和实体代次，即使从旧快照获取也是如此。未知 ID 返回 None，唯一匹配的查询错误与 `find` 一致。`Scene::semantic_target(id)` 可以直接绑定当前已知的 ID，无需完整快照。目标支持 Clone、Eq 和 Hash，只通过 `id()` 公开路径。

`is_live(&scene)` 检查实例是否仍存在。`input_allowed(&scene)` 还检查当前启用状态和模态作用域是否允许输入。重排、重命名和状态变化不会解除绑定。删除后重建节点或切换到其他场景时，即使发布的数据相同也会拒绝旧绑定。查询过滤条件描述的是原始观测，执行操作时不会重新运行。

`target.focus(&mut scene)` 遵循当前 Scene 的焦点规则，若被拒绝则保持原焦点。`target.dispatch_event(&scene, &mut event, handler)` 使用当前捕获、目标和冒泡路径及其控制规则。绑定过期或不可操作时，不调用处理器且保留事件数据。`EventHandlers::dispatch_target` 为已注册处理器提供相同的实例保护。默认操作仍由调用方执行。

`SceneCommands::focus_target(&scene, &target)` 在入队时验证观测到的实例，在应用时重新检查其代次和操作资格。可以在启用命令生效之前为禁用节点入队。绑定会检查场景归属和可用性；当前几何、可见性、窗口归属及手势取消仍由应用决定。

预览将逻辑激活作为 `ActivationSource::Semantic` 分发，照常检查按钮可见性和窗口焦点。它会取消尚未完成的手势，保留仍处于按下状态的输入标记，聚焦目标，然后依次执行共享处理器、默认选择操作和延迟效果。无效绑定不会干扰当前手势。之后的松开事件也无法完成已取消的手势。

F6 拦截、模态边界和 F7 延迟聚焦同样适用于这条路径。通过可控的冒烟测试就能检查库的行为约定，无需合成鼠标或键盘的按下与松开事件。

快照会复制场景，查询会遍历快照中的节点。可选的[桌面 AccessKit 桥接层](accessibility.md)会发布当前作用域和[可编辑文本范围](accessibility.md#文本范围)，并接收原生操作。查询结果中的 ID 标识路径，用于输入或排队操作时必须重新检查当前是否可操作。

分发输入或绑定场景命令前，请查询最新数据，并结合当前布局和可见性判断。无窗口和 GPU 冒烟测试在检查现有输入路径的同时，还验证语义查询、不可变观测记录、手势状态，以及模态边界和禁用状态对操作资格的影响。

## wgpu 渲染器与 WESL 着色器

[创建或嵌入渲染器](#创建或嵌入渲染器) · [底层窗口示例](#底层窗口示例) · [选择图形后端](#选择图形后端) · [帧统计信息](#帧统计信息) · [Pixel checks and capture](#pixel-checks-and-capture)

`gpu` 功能公开 `zest::gpu`，并重新导出配套的 [wgpu 30.0.1](https://docs.rs/wgpu/30.0.1/wgpu/)。Zest 始终使用 `wgpu` 的公开 API。原生依赖图中的 `wgpu-hal` 是传递依赖。所有库 crate 都禁止使用不安全的 Rust 代码。Android [示例入口](../../demos/android/src/lib.rs)导出 `android_main`，并借用一次 JNI Activity 指针，以取得拥有所有权的全局引用。

在 [src/shaders](../../crates/zest-gpu/src/shaders) 中编写着色器。`quad.wesl` 从 `coverage.wesl`、`clip.wesl`、`gradient.wesl` 和 `shadow.wesl` 导入形状、裁剪、渐变和阴影函数。[build.rs](../../crates/zest-gpu/build.rs) 在构建主机上运行 [WESL 链接器](https://docs.rs/wesl/0.4.0/wesl/struct.Wesl.html#method.build_artifact)并跟踪导入的文件。Cargo 将链接后的 WGSL 放入 `OUT_DIR`。`wgpu` 通过 `ShaderSource::Wgsl` 接收产物。Naga 测试会解析和验证结果，检查顶点与片元入口。应用随附编译好的源代码，运行时无需依赖 WESL。

### 创建或嵌入渲染器

`Renderer::new` 绑定窗口。`Renderer::headless` 为离屏工作选择设备。`Renderer::from_device` 接受已有的设备、队列和目标格式，保留宿主应用的回调。`bundle_list` 和 `FrameRenderer::bundle` 录制可重复使用的原生 `wgpu::RenderBundle` 值。

视口应从附件的左上角开始，物理尺寸与录制时一致。遮罩和多色标渐变使用片元的像素位置。要将图层放在较大的目标中，可以按目标尺寸录制并平移画笔，也可以合成一张独立纹理。[嵌入测试](../../demos/gallery/src/gpu_checks.rs)在宿主背景上绘制，采样宿主不断变化的纹理，并重放保存的命令包。

对于直接绘制的图像，保存的命令包在重放时读取纹理。对于模糊处理之前的场景内容和[隔离图层](paths.md#隔离图层)，`bundle_list` 与 `FrameRenderer::bundle` 在录制时就提交离屏工作。`Renderer::prepare_bundle_list` 和 `FrameRenderer::prepare_bundle` 返回 `PreparedBundle`，让宿主控制提交时机。在宿主的编码器上生成实时输入后、开启输出通道前调用 `encode`。在该通道内执行返回的命令包。[宿主示例](widgets.md#嵌入-wgpu-应用)使用单采样附件。

`Renderer::from_device_with_samples` 接受宿主渲染通道的采样数（1 或 4）。独立窗口和截图通过 `RendererOptions::sample_count` 配置。设为四个样本会启用 MSAA，并使用内部解析目标。默认的单采样无需额外的颜色附件。

### 底层窗口示例

`zest-quad` 使用自己的 winit 事件循环来测试各个子系统。示例绘制重叠的四边形、棋盘格纹理和带矩形裁剪的文本，悬停时左侧四边形会变色。窗口大小和 DPI 变化会更新表面与几何信息。通常使用事件驱动的 `Wait` 循环。仅当拖选文本可以越过视口边缘继续滚动时，计时器才会运行。其他空闲状态不请求新帧。

单击文本框开始编辑，单击框外释放文本焦点。在 Windows 和 Linux 上使用 Ctrl。在 macOS 上，标为 Ctrl/Cmd 的快捷键使用 Cmd，标为 Ctrl/Option 的使用 Option。

| 按键 | 文本框中的操作 |
| --- | --- |
| `← / →` | 在 LTR 和 RTL 文本中按视觉顺序移动。 |
| `↑ / ↓` | 在短行或折行间移动时保持目标水平位置。 |
| `Shift + ← / → / ↑ / ↓` | 扩展选区。 |
| `Home / End` | 移到显示行的逻辑开头或末尾。在 macOS 上也可用 Cmd+←/→。 |
| `Ctrl/Cmd + Home / End` | 移到文档开头或末尾。在 macOS 上也可用 Cmd+↑/↓。 |
| `Ctrl/Option + ← / →` | 按视觉词边界移动。按住 Shift 扩展选区。不按 Shift 时，已有选区先折叠到指定方向的视觉边缘。 |
| `PageUp / PageDown` | 沿显示行移动约一个视口高度，保持列位置并随光标滚动。Shift 扩展选区。从首行或末行继续向外移动会到达文档边界。与 Ctrl、Alt 或 Cmd 的组合会被拦截，但不执行操作。 |
| `Enter` | 插入换行符。 |
| `Backspace / Delete` | 删除一个字素。 |
| `Ctrl/Option + Backspace / Delete` | 按文本逻辑顺序删除选区或前一个、后一个词，整次操作可一步撤销。 |
| `Ctrl/Cmd + A` | 全选。 |
| `Ctrl/Cmd + Z` | 撤销。 |
| `Ctrl/Cmd + Shift + Z / Ctrl/Cmd + Y` | 重做。 |

单击会通过布局命中测试定位光标。按住 Shift 单击可将选区精确扩展到该处。双击选中一个 Unicode 单词，或一段标点或空白。三击选中一行显示文本，包含存在的换行符。双击或三击后拖动会按整个单词或整行扩展选区，跨越最初选中的单词或行时仍保留其完整内容。

示例将相邻两次按下间隔不超过 500 毫秒、距首次按下位置不超过 4 个逻辑像素的左键点击归为一组。第四次按下会另起一组。这些阈值固定，不受系统偏好设置影响。移动超出范围、键盘输入、输入法组合、滚动、焦点或生命周期变化、重新构建布局或指针取消都会中断连续点击。点击之间的原生 IME 启用或禁用通知不会中断。

按住左键拖动可从固定锚点扩展选区，包括跨字素、折行和 RTL 片段。拖出文本视口时会向该边缘滚动，直至松开或到达文档边界。松开按键、离开窗口、失去焦点、DPI 或生命周期变化以及开始组合输入都会结束拖动。

滚轮滚动指针下的字段，不改变选区，也不获取文本焦点。只有垂直增量时，Shift+滚轮会水平滚动。一行按 36 个逻辑像素计算。触控板的物理像素增量根据窗口 DPI 转换。偏移量限制在内容范围内。

拖动时用滚轮滚动，选区的活动端会跟随位置不变的指针，锚点保持不动。手动滚动位置在重绘后保留。后续输入、导航或组合文本变化会再次让光标可见。光标不闪烁，所以空闲时无需渲染。Escape 取消当前组合输入，否则退出。

文本框有焦点且 IME 未在组合输入时，Ctrl/Cmd+C、X 和 V 用于复制、剪切和粘贴纯文本。空选区的复制、剪切和空内容的粘贴不会产生效果。剪贴板错误会输出到 stderr，编辑器保持打开。关闭窗口或按 Esc 即可退出。

Linux 需要 Vulkan 驱动与加载器，以及 X11 或 Wayland。CI 会安装其工作流中列出的原生开发库。Windows 需要能正常工作的 DX12 或 Vulkan 驱动。

### 选择图形后端

`RendererOptions::default()` 使用 `Backend::Auto`。Windows 先试 DX12 再试 Vulkan，Linux 用 Vulkan，Apple 平台用 Metal。初始化失败时，Auto 会尝试下一个 API。`renderer.backend()` 返回所选 API，`renderer.backend_failures()` 保留先前的错误及其发生的初始化阶段。若显式指定的后端不可用或目标平台不支持，则返回错误，不回退。

底层 `Renderer` 在构造时选择后端。其 `device_lost_reason()` 将 [wgpu 设备丢失](https://docs.rs/wgpu/30.0.1/wgpu/enum.DeviceLostReason.html)与验证错误分开报告。原生窗口运行器会使用原选项重建设备并保留 UI 状态。参见[管理渲染器生命周期](widgets.md#多窗口)。示例可通过 `--backend` 选择相同的后端。

```sh
cargo run -p zest-quad -- --backend dx12 --smoke
cargo run -p zest-quad -- --backend vulkan --smoke
```

在 Rust 中，将 `RendererOptions { backend: Backend::Vulkan, ..Default::default() }` 传给 `Renderer::with_options`。渲染器选择 sRGB 的 RGBA8 或 BGRA8 表面，以 FIFO 模式呈现。尺寸为零时，表面保持挂起，直到大小调整为非零。窗口渲染路径通过 `Arc` 持有窗口，只在创建线程上操作表面。

### 帧统计信息

每个可见图元需要 `zest::gpu::FrameStats::INSTANCE_BYTES` 的实例数据，目前为 88 字节，包含离轴位移。顶点着色器将矩形展开为两个三角形，将三角形实例展开为一个可见三角形。纯色图形、线条、渐变、路径三角形、圆角矩形和图像可以共享一次绘制调用。采样纹理变化、图层边界或背景操作会开始新批次。两块纯色之间的图像与它们只需一次绘制，且保留绘制顺序。

小型文本位图共享有容量上限的图集。两个可复用缓冲槽在设备限制内扩容到 2 的幂次。空列表会清空目标，无需分配实例缓冲区。`last_frame_stats()` 中的 CPU 计数器记录图元数、绘制调用数、上传的实例字节数和所选缓冲区容量。

圆角裁剪、变换后的裁剪和[多色标渐变](paths.md#多色标渐变)共享一个可选的片元着色器存储缓冲区。`clip_bytes` 统计每个实例的裁剪索引和遮罩链接。对于每个单独分配的色标数组，`gradient_bytes` 计入一个四字节长度值，每个色标另占 20 字节。即使几何形状不同，克隆也可共享这次上传。

网格中的所有三角形都在物理像素中心计算同一渐变，启用多重采样时也是如此。渲染器按需创建该管线，需要宿主设备提供两个绑定组和一个只读片元存储缓冲区。无需遮罩时，简单形状、图像、`LinearGradient` 和 `SrgbGradient` 可使用不含此表的默认管线。

> 本参考手册的后续内容目前仅提供英文版。

`layer_count` counts visible isolated groups. `layer_bytes` is the size of
their resolved color pixels, excluding blur, alignment and multisampling.
`layer_reuses` counts matching resolved texture slots retained from the
previous frame. `trim_memory()` releases the renderer's retained slots.
`draw_calls` includes offscreen draws and replayed backdrop prefixes.
Each group renders into the enclosing rectangle of its transformed vertices,
rounded out to physical pixels and restricted to the viewport. Groups of the
same size share a multisample attachment. A 512 MiB budget covers resolved
layers, backdrop prefixes and their multisample attachments, charging each
texture in 64 KiB increments. Oversized plans fail before target allocation.

### Pixel checks and capture

`--smoke` presents 20 frames, requests a window resize, tests zero-size
suspend/resume, then reads offscreen renders back from the GPU. Eighteen
pixel samples check fractional DPI, bounds/orientation, padded row copies, sRGB
encoding and opaque/premultiplied-alpha blending (two byte tolerance). Additional
checks render 129 quads in one draw, test clipped gradients and shared triangle
edges at four device scales, nested clips and reversed painter order,
grow/reuse buffers, and check every pixel in a clear-only capture. The first two
onscreen frames test empty slots before their first vertex buffer allocation.

Image checks cover padded RGBA upload, UV crop/orientation, clipping, tint/alpha,
material order, adjacent batching, stale/foreign handles and fence retirement.
Smoke uses a 4 KiB texture upload ring, uploads 64 retained images through repeated
wraps, verifies every image in a later grid, and checks oversized dedicated
staging followed by another ring upload. To save
the demo display list rendered offscreen as PPM:

```sh
cargo run -p zest-quad -- --smoke --capture target/quad-smoke.ppm
```

Text checks shape Latin/Cyrillic/Arabic with explicit fallback fonts, upload
white coverage textures, and compare every readback pixel to the CPU coverage
blended on black in linear space (two byte tolerance after sRGB encoding).
They cover DPI 1/1.25/1.5, clipping and texture retirement. This verifies the
CPU-to-GPU path; it does not replace independent reference shaping goldens.

Editor smoke replays the same binding used for real keyboard/IME events, checks
selection/caret/preedit pixels, verifies that selection changes do not upload
text again, and exercises IME clear/commit/undo, focus cancellation, caret/drag
scrolling, wheel normalization at fractional DPI, clipped drag highlight pixels,
candidate-area bounds and texture retirement. Pointer tests use controlled elapsed
time for stationary-edge autoscroll, limit its step after a stall, and verify it
stops at document boundaries or capture cancellation. Native IME candidate
windows and actual keyboard layouts still require manual platform testing;
event replay does not establish their behavior.
Navigation checks cover vertical goal columns, visual movement in mixed bidi
text, Shift extension, ligature/grapheme boundaries, empty documents and soft-wrap
affinity. Page tests also cover tiny/extreme viewport heights, fractional DPI,
short lines, trailing empty lines and progression through narrow wrapped bidi
text. GPU checks verify the caret moves between visual lines even when its byte
offset is unchanged, page scrolling retains its viewport-relative height, Shift
page selection paints correctly and navigation reuses the same bitmap/image.
Controlled-time pointer tests and GPU replay exercise double/triple-click
selection, whole-word drag reversal, RTL, newline copy and highlight pixels
without accessing the system clipboard or sleeping between synthetic presses.

`Renderer::capture` and `capture_list` provide synchronous packed sRGB RGBA8 readback for tests and
screenshots. Ordinary rendering never reads pixels back. Validation and device
loss errors from a standalone device are surfaced as `RenderError`. Recreate
the renderer after a terminal device error. Host-owned devices keep their own
error handlers. Platform validation layers and loader diagnostics depend on
the system configuration.

## Display lists and clipping

[Cache a display list](#cache-a-display-list) · [Clip geometry and renderer upgrades](#clip-geometry-and-renderer-upgrades)

`zest::paint` is available without the GPU feature. `DisplayList` is an immutable
paint snapshot; `Painter` validates geometry/colors/UVs, preserves declaration order,
intersects nested clips and omits fully clipped or transparent primitives:

```rust
use zest::{geometry::Rect, paint::{DisplayList, Quad}};

let list = DisplayList::build(|p| {
    p.quad(Quad {
        bounds: Rect::from_xywh(0.0, 0.0, 100.0, 80.0),
        color: [1.0, 0.0, 0.0, 1.0],
    })?;
    p.with_clip(Rect::from_xywh(20.0, 20.0, 40.0, 40.0), |p| {
        p.quad(Quad {
            bounds: Rect::from_xywh(0.0, 0.0, 100.0, 80.0),
            color: [0.0, 0.0, 1.0, 0.5],
        })
    })
}).expect("valid paint data");
assert_eq!(list.len(), 2);
```

Pass the snapshot to `Renderer::render_list` or `capture_list`. Single-quad
`render`/`capture` calls and the `zest::gpu::Quad` import remain available.

### Cache a display list

`DisplayListCache<K>` retains one CPU snapshot under an application-owned key.
`get_or_try_build(key, builder)` returns an `Arc<DisplayList>`; equal keys skip the
builder and share command buffers. Changed keys publish a new snapshot only on
success. Errors are returned, rather than substituting old paint; errors/panics
leave the previous entry available under its previous key. `get(&key)` reads only
a matching entry, and `clear()` releases cache ownership. Previously returned Arcs
remain immutable CPU snapshots. Keys need `PartialEq`, with no Clone/Default bound;
builder errors may use any type.

The caller must include every paint input in the key, or clear the cache when it
changes. This includes resource identities and device recovery. The cache owns no
GPU images and does not schedule/acknowledge frames; keeping an old Arc does not
keep its referenced textures alive. Scene invalidation, layout comparison and GPU
resource validation remain separate contracts.

The layout window uses this cache with geometry identity, visible interaction
flags, selection/modal decoration, tint, scrollbar geometry/appearance and text
image identities/bitmap bounds. Dirty/capture bookkeeping is excluded, so retrying
or acknowledging a frame can reuse its commands. Clearing/restoring GPU images
replaces cached image handles while retaining CPU paragraphs. GPU smoke compares
cached/direct commands and pixels across interaction, clipping and scrolling.

### Clip geometry and renderer upgrades

Nonfinite clips are errors; empty/negative clip extents hide their child scope.
Invalid quad input is rejected even when clipped out. A returned clip-scope error
rolls back its commands, and a failed list builder exposes no partial snapshot.
Child painters preserve the parent's clip without a mutable global clip stack.
Clipping trims axis-aligned rectangles and adjusts image UVs on the CPU.
`Painter::rounded_rect`, `gradient`, `fill_gradient`, `shadow`, `line` and
`circle` keep their original geometry when partly clipped. The shader computes
antialiasing coverage in physical pixels.
`Painter::triangle`, `triangle_gradient`, `fill_triangles` and
`fill_triangles_gradient` clip both winding orders. The
optional `paths` feature adds `PathMesh`, `Painter::mesh` and
`Painter::mesh_gradient`. See [vector drawing](paths.md).
`Painter::with_rounded_clip` applies a shared antialiased mask to every
primitive in a scope. Nested masks intersect without creating new draw calls.
Custom renderers should pair `DisplayList::primitives()` with
`DisplayList::rounded_clips()`. Each span indexes the original primitive
order. Iterate spans in reverse to visit enclosing masks before their children.

When updating a custom renderer from 0.2.0, handle `Primitive::GradientFill`
and `Primitive::GradientTriangle` by looking up each command's gradient
index in the same snapshot's `DisplayList::gradients()`. A
`Primitive::Layer { layer, count }` at index `i` groups the next `count`
commands, including any nested layer markers and transforms. Draw that
range over transparent black and composite it at `i`, then continue at
`i + 1 + count`. Apply masks indexed at the marker to the composite once.
Exhaustive error matches also need `PaintError::InvalidGradient` and
`PaintError::InvalidLayer`. Include `gradient_bytes`, `layer_count`,
`layer_bytes` and `layer_reuses` when constructing `gpu::FrameStats`, or use
`..Default::default()`.

## Image resources

[Texture uploads and retirement](#texture-uploads-and-retirement)

With the `gpu` feature, `Renderer::upload_rgba8(width, height, bytes)` accepts
top-to-bottom straight-alpha sRGB RGBA8 data and returns an `ImageId`. Use
`Painter::image(Image::new(id, bounds))` to include it in a display list.
`Image::uv` is a normalized rectangle within [0, 1]. The `tint` is straight-alpha
linear RGBA. Sampling defaults to nearest with clamp-to-edge at mip level zero.
Use [linear filtering](widgets.md#图像) for smooth scaling. The shader
decodes sRGB through the texture format and respects the premultiplied flag.
Enable `images` for `ImageData::decode` and `ImageData::load`. For raw pixels,
use `ImageData::from_rgba8`
and `ui.image(&data)` for CPU images, or `Renderer::register_texture` and
`Image::from_texture` for an existing same-device texture. The widget API
supports contain, cover, stretch and tint. `ui.image_id` also makes the same
data available to a custom canvas. Visible clones share their uploaded texture.

### Texture uploads and retirement

On a standalone renderer, `upload_rgba8` uses a reusable staging ring with
aligned row pitches. The default capacity is 4 MiB. Set
`RendererOptions::upload_ring_capacity` to another power of two of at least
256 bytes within the adapter limit. Completion callbacks reclaim submitted
ranges. Ring exhaustion waits for completion, and an upload larger than the
ring uses a dedicated buffer. `wgpu` manages usage transitions and coherency.

Automatic widget textures and embedded renderers use `Queue::write_texture`.
`FrameRenderer` packs text into 512 × 512 RGBA pages with a default 4 MiB
budget. See the [embedding guide](widgets.md#嵌入-wgpu-应用)
for controls, overflow and the lifetime of recorded bundles.
These writes take effect on the next queue submission. `upload_stats()`
reports direct queue uploads, ring uploads, bytes, pending ranges, wraps,
waits and dedicated allocations. The internal white texture is excluded.
`coherent` is always `None`. Ring capacity limits shared staging storage only.

`remove_image(id)` invalidates the handle immediately and queues native resources
for retirement after their last upload/draw submission completes. Later rendering,
captures and uploads collect completed entries; `wait_idle()` drains retirement
after waiting, and shutdown releases all owned resources. `image_stats()` counts
live user images and retired entries, excluding the internal white texture.
Stale handles, handles from another arena/renderer, and wrong resource kinds
cannot alias an image after slot reuse. Display lists with stale/foreign handles
fail before GPU submission and do not make the renderer terminal. Recreating a
renderer requires reuploading images; old IDs belong to its old resource arena.

The underlying `zest::resource::{ResourceArena, ResourceId}` is also available in
headless builds. It provides typed, arena-local generational identities; its
owner controls actual destruction. Resource marker types prevent mixing kinds
at compile time; exhausted generations retire slots instead of wrapping.

## Unicode editing model

[Selection and navigation](#selection-and-navigation) · [Composition, history and clipboard](#composition-history-and-clipboard)

Enable the facade's `text` feature to use `zest::text`, or depend directly on
`zest-text`. Its default editing model has no window, font, ECS or GPU dependencies. The deterministic
console demo (`cargo run -p zest-text-demo`) checks editing and composition;
it does not open a text editor window.

```rust
use zest::text::{Selection, TextBuffer};

let mut text = TextBuffer::new("Привет 👩🏽‍💻");
text.backspace().unwrap(); // 一次删除整个表情符号
assert_eq!(text.text(), "Привет ");
text.set_preedit("にほん", Some(Selection::caret("にほん".len()))).unwrap();
assert_eq!(text.text(), "Привет "); // 已提交的文本保持不变
assert_eq!(text.display_text(), "Привет にほん");
text.commit_preedit("日本");
text.undo().unwrap(); // 一次操作撤销本次提交的全部内容
assert_eq!(text.text(), "Привет ");
```

### Selection and navigation

`Selection` stores anchor/head as UTF-8 byte offsets and preserves direction.
Document selections must lie on extended grapheme boundaries. Movement and
deletion use [unicode-segmentation](https://docs.rs/unicode-segmentation/1.13.3/unicode_segmentation/)
to keep combining marks, emoji sequences and CRLF together. New carets snap
forward to a grapheme boundary after an edit merges adjacent clusters. Movement
is in logical string order. The optional paragraph layer provides visual bidi
movement, line navigation and layout hit testing for interactive editors. Text and line
endings are preserved verbatim.

`Movement::PreviousWord` / `NextWord` and `delete_previous_word()` /
`delete_next_word()` use Unicode word segments in logical string order. Backward
steps reach the previous segment's start; forward steps reach the next segment's
end, skipping intervening whitespace. Punctuation and emoji remain navigable
segments. Segmentation keeps full-document context for apostrophes and numbers,
and endpoints snap outward to extended grapheme boundaries. Existing selections
collapse before unextended motion; deletion replaces the selected range directly
and undo restores its original direction. This is Unicode segmentation, without
locale-specific dictionary or programming-language subword rules.

The paragraph layer adds `Navigation::WordLeft` / `WordRight` using Parley's visual
word boundaries, preserving bidi/wrap affinity and Shift anchors. It skips stops
inside model graphemes and resets the saved vertical goal column. Logical model
steps and visual paragraph steps can differ in mixed-direction text. Word motion
does not change history, rebuild the paragraph or upload another text image.
Word commands are blocked during preedit; an accepted deletion that changes no
text still reveals a manually hidden caret.

`Paragraph::move_selection_page(&selection, PageDirection::Down, height, extend)`
takes a positive finite viewport height in logical pixels; `PageDirection::Up`
moves backward. It uses displayed-line metrics, moves at least one line when
possible and clamps at the first/last line before reaching the document edge on
another outward step. Page and Up/Down moves share the saved horizontal goal,
including through short lines and grapheme normalization. Line lookup uses the
caret's center so small rounding overlaps between fractional-DPI line bounds do
not select a neighboring row. At wrapped bidi boundaries, it resolves the caret
affinity onto the target line to keep vertical navigation progressing. Invalid
heights and foreign snapshot states return
errors without mutation. Page navigation preserves history and the text image;
the demo shifts the viewport by the actual caret displacement, clamps it and
reveals the caret after manual scrolling. IME, focus and synthetic-event guards
also apply to page keys.

### Composition, history and clipboard

Preedit replaces the selected range only in `display_text()`. Its cursor is
relative to the preedit string and may use any UTF-8 scalar boundary. Invalid
document/preedit offsets return an error before mutation. During composition,
document edits, navigation and undo/redo return `CompositionActive`; the host
must commit or cancel first. An empty preedit cancels it. A commit may differ
from the last preedit or arrive without one. `display_selection()` and
`preedit_range()` project document-relative state into display-string byte offsets;
a hidden IME cursor returns None. `TextBuffer::clone()` makes an independent
copy including composition and bounded history, supporting staged edits.

Each actual replacement is one undo step, restoring text and directional
selection. Cursor-only changes and identical replacements retain redo; a new
text edit discards the redo branch. `HistoryLimits` bounds combined undo/redo by
edit count and UTF-8 delta payload bytes (defaults: 128 edits / 1 MiB). It excludes
allocation overhead and document/preedit storage. Oldest edits are evicted;
an edit larger than the budget succeeds but clears history so stale deltas cannot
be replayed. Zero in either limit disables history. `history_stats()` reports
both stacks and their combined payload size.

The `String` model scans grapheme boundaries and shifts text during edits.
It targets short UI fields. `zest-widgets` handles pointer selection and scrolling.
The `desktop` feature adds native winit input and clipboard integration.

The demo routes [winit IME events](https://docs.rs/winit/0.30.13/winit/event/enum.Ime.html),
enables IME only for text focus, and updates the candidate area from the visible
caret in logical window coordinates. It handles the empty preedit preceding a
commit as one text edit. Focus loss, IME disablement and Escape cancel pending
preedit; late commits are ignored until IME is enabled again. Key releases,
synthetic focus key events, shortcut payloads and control text are not inserted.
Ctrl+Alt text remains available for AltGr; Option text remains available on macOS.
Command shortcuts use physical A/Z/Y/C/X/V positions so switching to a Cyrillic
layout does not disable selection, history or clipboard commands; ordinary typing
uses the event's text payload.
The binding stages the model/history and paragraph layout before accepting an
edit. If a raster budget is exceeded, it keeps the last accepted document and
reports the rejection to stderr; an active native composition is reset.

The demo opens [arboard 3.7.0](https://docs.rs/arboard/3.7.0/arboard/struct.Clipboard.html)
lazily on the first clipboard command and retains it until the window closes,
including for Linux clipboard ownership. Image clipboard support is disabled;
the Linux build enables Wayland data control as well as X11 support. Clipboard
availability depends on the desktop session. The core text model and default
facade do not depend on an OS clipboard backend.

Copy preserves selection, navigation, history and the text image. Cut stages the
deletion and paragraph layout, writes the selected text, then accepts the edit;
a failed write or layout check keeps the document and history intact. Paste is
one undo step and converts CRLF and bare CR to LF, preserving tabs and Unicode
sequences. Other control characters are rejected; copying embedded NUL is also
rejected to avoid truncation on native backends. Incoming plain text and the
resulting pasted document are limited to 64 KiB of UTF-8, with paragraph raster
budgets still applying. Clipboard rejections leave the accepted document intact.
Unit tests and the GPU smoke replay use an in-memory provider, including injected
read/write failures, and do not access the host clipboard. Native clipboard
interaction still needs manual verification on each target desktop.

## Paragraph shaping and rasterization

[Fonts and bitmaps](#fonts-and-bitmaps) · [Paragraph navigation and limits](#paragraph-navigation-and-limits)

Enable `zest`'s `text-raster` feature (or `zest-text/raster`) for
`zest::text::raster::{Rasterizer, RasterOptions}`. Parley/Fontique 0.11.1 perform
font selection, Unicode shaping, bidi ordering and line wrapping; Swash 0.2.10
rasterizes monochrome outlines. These dependencies are optional; `text` alone
retains the small editing-only dependency set. No system fonts are discovered.

`Rasterizer::shape` returns immutable `ShapedText` with resolved fonts and glyphs.
`shape.measure(MeasureWidth::Definite(width))` returns logical typographic width,
height and line count; `MinContent` and `MaxContent` use actual line-breaking
passes. Width includes trailing whitespace and excludes ink overhangs. Measurement
reflows a cloned layout, preserving the original shaping; it creates no glyph
masks or RGBA bitmap. Shape options retain font-size/scale limits and the 64 KiB
text limit; measurement does not consume the bitmap dimension/pixel budget.
Shapes retain their font data after the rasterizer is dropped. They are
caller-owned; there is no global shaping cache or automatic font invalidation.
The current shaping API is part of `text-raster`, including its dependencies.

`Rasterizer::shape_weighted` accepts an OpenType weight. `ShapedText::reflow`
returns a reusable `ParagraphLayout` with navigation and selection geometry.
`Rasterizer::rasterize_region` takes a physical origin and size. It renders a
window of that layout, keeping selection identities valid across tile changes.
Large widget paragraphs cache visible 512 × 256 tiles. The complete paragraph
may exceed the per-bitmap limits.

`Rasterizer::paragraph_from_shape(&shape, width)` reflows and rasterizes a saved
shape into a `Paragraph` without font lookup or another shaping pass. Its width
is logical and its fonts/font size/DPI come from the shape (`shape.scale()`).
The receiving rasterizer needs no registered fonts. Raster width, dimension,
pixel and mask budgets remain enforced, so zero width is valid for measurement
but cannot produce a paragraph bitmap. The shape and prior paragraphs stay
unchanged after success or failure; each new paragraph has its own selection
snapshot identity. Retain it while only selection, tint or position changes.

```rust
use zest::text::raster::{RasterOptions, Rasterizer};

let mut raster = Rasterizer::new();
let families = raster.register_font(std::fs::read("assets/fonts/NotoSans.ttf").unwrap()).unwrap();
let bitmap = raster.rasterize("Привет, office!", &[families[0].as_str()],
    RasterOptions { font_size: 24.0, width: 400.0, scale: 1.5 }).unwrap();
// 启用 gpu 功能后可调用 renderer.upload_rgba8(bitmap.width, bitmap.height, &bitmap.rgba8)
```

### Fonts and bitmaps

Register application-owned font bytes and supply an ordered list of registered
families for fallback. Missing characters produce tofu glyphs and increment
`metrics.missing_glyphs`. The demo/test fonts cover Latin/Cyrillic and Arabic,
not general CJK or emoji. Their source revision, SHA-256 hashes, copyrights and
SIL OFL 1.1 licenses are in [assets/fonts](fonts.md). The
`default-fonts` feature of `zest-widgets` includes both. `zest-text` itself uses
explicitly registered fonts. Distributions should retain the font licenses.

`RasterizedText` contains a white straight-alpha RGBA8 bitmap, physical bitmap
origin and dimensions, scale and logical typographic metrics. Ink bounds include
negative overhangs and accents beyond those metrics. To place a bitmap at logical
paragraph origin `(x, y)`, use image origin `(x + origin_x/scale, y + origin_y/scale)`
and size `(width/scale, height/scale)`; image tint supplies linear text color.
Coverage is alpha, so it is not sRGB encoded before upload. Normal GPU rendering
requires no readback.

Reuse one rasterizer per coarse UI context and retain the resulting bitmap/GPU
image until text, fonts, wrapping width or DPI changes. The demo reuses its image
across redraws and replaces it when text or DPI changes. The widget layer caches
shapes and reflowed paragraphs, then uploads visible text bitmaps. The GPU atlas
stores small bitmaps as units, so two different labels can contain duplicate
glyphs. The [CPU glyph cache](widgets.md#字形蒙版) reuses masks across
different labels. Rendering uses grayscale outlines. Color emoji and rich text decorations
remain outside this path.

### Paragraph navigation and limits

`Rasterizer::paragraph` returns an immutable `Paragraph` retaining that same
layout plus its bitmap. `caret`, `selection_rects` and `hit_test` use logical
coordinates relative to the paragraph origin. UTF-8 offsets are validated;
scalar offsets inside a shaped cluster resolve to cluster geometry. Hit testing
snaps forward to a grapheme boundary accepted by `TextBuffer`. These byte-only
methods canonicalize bidi/soft-wrap affinity. Interactive editing uses
`Paragraph::layout_selection` or `selection_at` to create a `LayoutSelection`,
then `move_selection` with `Navigation`, or `move_selection_page` with a viewport
height and `PageDirection`, plus an extension flag. The state retains both
endpoint affinities and the horizontal goal for repeated vertical moves.
`selection_caret` and `selection_geometry` use that retained visual state;
`extend_selection` preserves the pointer anchor's affinity. `selection()` gives
grapheme-aligned model byte offsets. `same_position()` compares visual endpoints,
not the saved vertical goal column.

`selection_at_granularity(x, y, SelectionGranularity::Word)` selects the pointed
Unicode word segment; `Line` selects a displayed row including its hard line
break, and `Grapheme` places a caret. Range endpoints snap outward to extended
grapheme boundaries. `extend_selection_granularity` takes the original selection
from the press, coordinates and the same granularity on every drag update; it
keeps that complete initial word/line when crossing it. Whitespace, punctuation,
wrapped lines, empty paragraphs and final empty lines have defined selections.
These operations share the paragraph snapshot/coordinate validation and leave
the text, history and bitmap untouched. The demo handles click timing in its
pointer binding; the text library does not read a system clock.

Layout selections belong to one immutable snapshot. Using them with another
paragraph returns `ForeignSelection`; rebuild them from model offsets after text,
font, wrapping width or DPI changes. The demo clears cached navigation on a layout
rebuild or model edit, and blocks navigation while IME preedit is active.
The demo projects the editing model's display selection into these snapshots,
paints selection behind text and preedit underlines/caret above it, and clips
everything to the field viewport. Selection-only changes reuse the same bitmap
and GPU image.
`Paragraph::content_size()` includes trailing whitespace, bitmap ink and the
line-end carets in the positive scroll extents from the paragraph origin, allowing
the viewport to reach whitespace and a final empty line. Negative ink overhangs
remain available through the bitmap's origin/dimensions.

Each call accepts at most 64 KiB of text. Registered input font bytes total at
most 16 MiB. Output is limited to 4096 pixels per dimension and 4 Mi pixels;
retained intermediate glyph masks have a separate 4 MiB limit. These limits do
not bound the libraries' internal caches or all temporary allocations. Font size
must be positive and at most 256 logical units, physical font size 1–512 pixels,
scale positive and at most 8, and physical wrapping width 1–4096 pixels for the
whole-bitmap paragraph constructor. Invalid
options, unknown fonts and budget failures return errors. Use trusted font assets.

## Scene updates

`Scene::update` declares the complete scene. `Scene::update_children` declares all
children of an existing container, recursively, without rebuilding its ancestors
or sibling branches:

```rust
use zest::Scene;

let mut scene = Scene::default();
let mut panel = None;
scene.update(|ui| {
    panel = Some(ui.container("panel", |ui| {
        ui.button("save", "Save");
    }));
    ui.button("status", "Ready");
}).expect("unique widget keys");

scene.update_children(&panel.unwrap(), |ui| {
    ui.button("save", "Save changes");
}).expect("valid panel and unique widget keys");
assert_eq!(scene.stats().nodes, 3); // 保留 status 节点
```

The partial builder starts inside the target container's identity path. Repeat
only scopes declared inside it; do not redeclare the target. Omitted descendants
are removed, so an empty builder clears the container. Retained widgets keep
their ECS entities and interaction state; removing a widget clears its focus.
Removing a modal root also closes its nested scopes, restores saved focus when
available and refreshes scene-wide input eligibility/paint. Unknown targets,
leaves used as targets, duplicate IDs and declarations
outside the target subtree are rejected before scene mutation.

`roots()` and `children(&id)` expose declaration order without exposing ECS types.
Child lookup returns `None` for an unknown ID and an empty slice for an existing
empty node. The retained hierarchy lets partial reconciliation walk only the
old and new descendants of the chosen container. Updates remain synchronous
and explicit; there is no automatic dependency tracking. The optional layout
tree is synchronized separately.

## Coordinates

`zest::geometry` separates logical window pixels, physical device pixels and
canvas document coordinates at compile time:

```rust
use zest::geometry::{Logical, Point, Rect, ScaleFactor};

let scale = ScaleFactor::new(1.25).expect("valid DPI scale");
let bounds = Rect::<Logical>::from_xywh(0.0, 0.0, 100.0, 40.0);
assert!(bounds.contains(Point::<Logical>::new(10.0, 5.0)));
let physical = bounds.to_physical(scale);
assert_eq!(physical.size.width, 125.0);
```

Coordinates use `f64`. DPI conversion preserves fractional pixels; platform
adapters will choose the rounding policy for integer surface sizes. Scale factors
must be finite and positive. `CanvasTransform` maps document coordinates to
logical pixels independently of DPI.
Rectangle containment includes minimum edges and excludes maximum edges;
intersection returns `None` for empty, touching or disjoint bounds. Bounds with
nonfinite coordinates, sizes or maximum edges are treated as empty.

## Reconciliation baseline

```sh
cargo bench -p zest-core --bench reconciliation --locked
cargo bench -p zest-core --bench reconciliation --locked -- --smoke
```

The full benchmark runs 1,000 and 10,000 keyed buttons under one container. It
measures unchanged declarations, keyed reversal, one changed label and alternating
insertion/removal. Each scenario warms up for 10 updates, then reports nearest-rank
p50/p95/p99 over 100 samples. Timing includes the immediate builder, string and ID
allocation, duplicate validation and ECS reconciliation; key preparation and
correctness checks run outside the timed section. This measures complete scene
updates even when one label changes, rather than partial rebuild performance.

Every iteration checks mutation counts, retained focus/hover, node count and stable
archetype count. The smoke mode uses 100 buttons, two warmup updates and four
samples to exercise these checks in CI; its percentiles are not performance data.
The harness uses the standard library and adds no dependencies. Record the CPU,
OS, Rust version and power/build settings alongside results when comparing runs.
`FullSidebar` and `PartialSidebar` also compare the same one-button panel beside
the large list: both change its label on every update, using a complete scene
declaration or `update_children`, respectively. The partial path retains the
large list and validates the panel's identity, label and hierarchy after each
sample. Partial updates still rebuild the entire selected subtree; changing one
button in a flat list requires declaring that list's other children.

These timings cover CPU reconciliation only. The [widget frame benchmark](performance.md)
also measures layout, text, animation and paint. Measure presentation,
allocation counts and idle wakeups separately. CI has no timing gate.

CI is configured for formatting, Clippy, tests, the headless/text demos and benchmark
smoke checks on Windows, Linux and macOS. Linux additionally runs the quad/pixel
smoke under Xvfb with Mesa software Vulkan. A separate Linux job tests minimum
Rust 1.95. CI also cross-checks the Android ARM64 entry point. Local GPU checks
cover Windows on DX12 and Vulkan, Ubuntu 24.04 under WSL with Mesa software
Vulkan on X11 (Xvfb) and Wayland (Weston), and the Android 15 x86_64 emulator.
Antialiased edge pixels can vary slightly between backends. A real macOS/Metal
run and physical mobile hardware still need separate verification.

## Structure

- `zest` re-exports the public modules selected by Cargo features.
- `zest-core` owns the scene, input state, events, semantics and resources.
- `zest-layout` retains Flexbox trees and immutable logical snapshots.
- `zest-text` handles Unicode editing, explicit fonts, shaping and rasterization.
- `zest-paint` builds ordered, clipped, renderer-independent display lists.
- `zest-widgets` builds controls, themes, virtual lists, custom canvases and frames.
- `zest-gpu` renders WESL-based pipelines with the safe `wgpu` API.
- `zest-platform` runs native windows, translates input and exposes optional desktop accessibility.
- `zest-extras` adds application commands, history and virtualized editor controls.
- `demos` contains the gallery, workbench, adaptive journal and low-level examples.
- Local `examples` checkouts are reference material outside the workspace.

## License

Source code is licensed under [Apache-2.0](../../LICENSE). Bundled Noto fonts retain
their [SIL OFL 1.1 licenses](fonts.md).
