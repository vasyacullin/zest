# Zest 组件、输入和 wgpu 集成

[Zest](README.md) · [文档](index.md) · [English](../widgets.md) · [Русский](../ru/widgets.md) · **简体中文** · [Español](../es/widgets.md) · [日本語](../ja/widgets.md) · [Português (Brasil)](../pt-BR/widgets.md)

**本页内容** · [帧的工作方式](#帧的工作方式) · [组件标识与输入](#组件标识与输入) · [布局与自定义组件](#布局与自定义组件) · [编辑器、图像和后台任务](#编辑器图像和后台任务) · [列表与无窗口测试](#列表与无窗口测试) · [嵌入 wgpu 应用](#嵌入-wgpu-应用) · [网格和控件样式](#网格和控件样式) · [面板、图像和效果](#面板图像和效果) · [窗口装饰和桌面服务](#窗口装饰和桌面服务)

启用 `desktop` 可创建原生窗口。仅在 CPU 上生成帧时使用 `widgets`，嵌入现有渲染器时使用 `widgets,gpu`。根据示例需要添加 `images`、`shell` 等可选功能。请参阅 [Cargo 功能表](reference.md#选择功能集)。

## 帧的工作方式

[多窗口](#多窗口)

数据归应用所有。每个窗口都有一个持久的 `Context`，负责输入、标识、布局、文本缓存和动画。`Ui` 仅在一次界面声明期间存在。`Frame` 拥有布局快照、有序的绘制命令和可见的 CPU 纹理，因此在下次声明结束后仍可使用。

```no_run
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

使用 `run_with(WindowOptions::new("Title"), context, view)` 自定义初始尺寸、最小尺寸、图形后端和根面板。要设置原生窗口图标，请将 `options.icon` 设为 `Some(zest::desktop::WindowIcon::from_rgba(pixels, width, height)?)`，传入紧密排列、未预乘 Alpha 的 RGBA8 像素。Windows 也会将它用于任务栏。使用应用级图标的平台从应用包或启动器元数据读取图标。

`ui.close()` 请求正常退出。`ui.minimize()` 最小化桌面窗口或将 Android 任务移入后台。嵌入式宿主可从 `Frame` 读取这两个请求。标志只在一帧内有效，关闭请求优先。桌面事件循环空闲时休眠。处理动画或定时反馈时，用 `ui.request_repaint_after(duration)` 请求稍后的帧。

每次构建只运行一次视图。只要组件应当存在，就要保证执行它的声明。例如，先求出按钮的响应，再与其他条件组合。`a || ui.button(...).clicked()` 可能因短路求值而在这一帧跳过按钮。应用数据的变化会影响同一闭包后续声明的界面。内置编辑操作会请求下一帧来刷新先前声明的同级组件。自定义逻辑需要同样行为时，调用 `ui.request_repaint()`。

### 多窗口

在主线程调用一次 `run_windows`。每个 `DesktopWindow` 都有自己的上下文、GPU 设备和重绘计划。应用数据需要显式共享。例如，一个窗口中的按钮可以唤醒另一个空闲窗口。

> **复制 Rust 示例。** 以 `# `（井号和空格）开头的行用于 rustdoc 测试。将主要逻辑复制到已有函数中时，沿用自己的错误处理方式。请保留 `#[derive(...)]` 等 Rust 属性。

```no_run
use std::cell::Cell;
use zest::prelude::*;

let count = Cell::new(0_u32);
let preview = Context::new();
let signal = preview.repaint_signal();
let edit = DesktopWindow::new(WindowOptions::new("Tools"), Context::new(), |ui| {
    if ui.button("Add item").clicked() {
        count.set(count.get() + 1);
        signal.request();
    }
});
let view = DesktopWindow::new(WindowOptions::new("Preview"), preview, |ui| {
    ui.label(format!("Items  {}", count.get()));
});
run_windows([edit, view])?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

关闭任一窗口后，另一个窗口继续运行。`RepaintSignal` 持有弱引用，上下文销毁后调用其 `request()` 会返回 false。`DesktopWindow::with_gpu` 还会将 `&mut FrameRenderer` 传给回调。[材质预览](../../demos/workbench/src/gpu.rs)使用这个回调渲染到纹理。用 `gpu.renderer().id()` 作为 GPU 对象的缓存键。`RendererId` 一旦改变，即使仍在使用同一 GPU 适配器，也必须重建管线并重新注册纹理。

当 wgpu 报告设备丢失时，窗口运行器保留应用和组件状态，替换渲染器，然后在新设备上重建界面。该帧已处理的输入只消费一次。替换后的渲染器必须先成功呈现一帧，才能再次尝试恢复。应用代码返回的错误会传给调用方，包括没有丢失设备时的验证错误。

## 组件标识与输入

[菜单和快捷键](#菜单和快捷键) · [嵌套菜单](#嵌套菜单) · [指针和触控](#指针和触控) · [系统栏和屏幕键盘](#系统栏和屏幕键盘) · [拖入文件](#拖入文件)

静态控件的标识来自调用位置和所在的标识路径。在循环和从多处调用的辅助函数中，用 `add_keyed` 或 `push_id` 传入稳定的业务标识。修改标签不会重置焦点。同一父节点下的重复 ID 会导致节点匹配失败。移除节点会丢弃其保留的交互状态。移除前取得的 `SemanticTarget` 不能操作之后使用同一键的新实例。

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let entries = [(51, "Olive"), (72, "Lemon")];
let mut selected = 51;
let frame = ctx.frame(Size::new(420.0, 220.0), |ui| {
    for (id, name) in entries {
        let row = Button::new(name).selected(selected == id);
        if ui.add_keyed(id, row).clicked() {
            selected = id;
        }
    }
})?;
assert!(frame.stats.textures > 0);
# Ok::<(), zest::widgets::UiError>(())
```

- `clicked()` 涵盖指针释放、键盘激活和语义激活。多个操作同时到达时，`activations()` 会保留各自的来源。
- `changed()` 表示绑定值发生变化。`submitted()` 表示在单行编辑框中按下了 Enter。`input_rejected()` 表示触及大小限制。
- `has_focus()`、`hovered()`、`pressed()` 和 `rect` 反映上次处理输入时的几何信息。用 `frame.layout.bounds(&id)` 获取新计算出的矩形。
- `ui.enabled(false, |ui| ...)` 禁用整个分支。`ui.modal` 创建窗口级对话框。打开期间每帧都要声明，省略声明后即可恢复原有焦点。每个窗口可打开一个高层模态对话框。在对话框内检查 `ui.pressed_outside()`，就能用点击背景的方式关闭它。对话框中的组合框有自己的嵌套焦点范围。
- 用 Tab 和 Shift+Tab 在控件间移动。滑块支持方向键、Page Up、Page Down、Home 和 End。平台层负责纯文本剪贴板操作和 IME 候选窗口定位。

### 菜单和快捷键

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut preset = 1;
let mut saved = None;
let save = Shortcut::command('S');
let mut view = |ui: &mut Ui<'_>| {
    ui.combo_box("Quality", &mut preset, ["Draft", "Normal", "Print"]);
    let button = ui.primary_button("Save");
    ui.tooltip(&button, save.to_string());
    if ui.take_shortcut(save) || button.clicked() {
        saved = Some(preset);
    }
};
let viewport = Size::new(380.0, 240.0);
ctx.frame(viewport, &mut view)?;
assert!(ctx.handle_event(Event::Shortcut(save)));
ctx.frame(viewport, view)?;
assert_eq!(saved, Some(1));
# Ok::<(), UiError>(())
```

`ComboBox::new` 接收选中项的索引和各项标签。用 `.placeholder(...)` 设置未选中时的占位文本。展开列表后用方向键移动，Enter 选择，Escape 关闭。悬停时的提示框显示在常规面板裁剪区域之上。

使用 `menu_button` 提供操作菜单，用 `context_menu` 给已有的响应添加上下文菜单。两者都只返回一次所选操作。每帧都要将菜单和所属控件一起声明。右键单击会定位最近的已注册祖先节点。菜单键或 Shift+F10 从焦点控件开始查找。上下键循环移动，Home 和 End 跳到首个和末个可用项。点击菜单外部会消耗此次按下事件并关闭菜单。

```rust
use zest::{prelude::*, widgets::testing::{Harness, Query}};

let mut app = Harness::new(Context::new(), FrameInput::new(360., 260.), 0u32, |count, ui| {
    let actions = || [
        MenuItem::new("Add", 1),
        MenuItem::new("Reset", 0).enabled(*count != 0),
    ];
    let selected = ui.menu_button("Edit", actions());
    let counter = ui.button(format!("Count {count}"));
    let context = ui.context_menu(&counter, actions());
    match selected.or(context) {
        Some(0) => *count = 0,
        Some(step) => *count += step,
        None => {}
    }
})?;
app.find(Query::new().named("Count 0"))?.context_menu()?;
app.key(Key::Enter)?;
assert_eq!(app.state, 1);
# Ok::<(), zest::widgets::testing::TestError>(())
```

更改标签、顺序、提示或可用状态会关闭菜单并丢弃待处理的选择。切换目标后标签可能不变时，使用 `MenuItem::key(document_id)`。`hint` 只显示快捷键，绑定需另行设置。上下文菜单关闭时不会消耗菜单项的惰性迭代器。

`Shortcut::command` 按字母和数字键的物理位置匹配，Windows 和 Linux 使用 Ctrl，macOS 使用 Command。切换到西里尔字母布局也能沿用相同键位。用 `.shift()` 添加 Shift，用 `Shortcut::function(6)` 指定 F6。活动作用域只消费一次匹配的快捷键。编辑器保留自己的剪贴板、选择和撤销快捷键。IME 组合输入期间会屏蔽应用快捷键。

### 嵌套菜单

将 `MenuItem` 树传给 `ui.menu_bar` 可创建横向菜单栏，传给 `ui.vertical_menu` 可创建常驻纵向列表，传给 `ui.menu_button` 或 `ui.context_menu` 可创建弹出菜单。只有叶子项携带操作。菜单只在声明处返回一次 `Some(action)`。操作可以借用应用数据，无需实现 `Clone`。

```rust
use zest::{prelude::*, widgets::testing::{Harness, Query}};

fn commands() -> [MenuItem<&'static str>; 2] {
    [
        MenuItem::submenu("File", [
            MenuItem::submenu("Export", [
                MenuItem::new("PNG", "png"),
                MenuItem::new("SVG", "svg"),
            ]),
            MenuItem::separator(),
            MenuItem::new("Save", "save").enabled(false),
        ]),
        MenuItem::new("Guides", "guides").checked(true),
    ]
}

let mut app = Harness::new(Context::new(), FrameInput::new(860., 480.), None, |chosen, ui| {
    let top = ui.menu_bar(commands());
    let side = ui.panel(Panel::column().width(180.), |ui| ui.vertical_menu(commands()));
    if let Some(action) = top.or(side) {
        *chosen = Some(action);
    }
})?;
let bar = app.find(Query::new().role(SemanticRole::MenuBar))?.target().id().clone();
app.find(Query::new().within(&bar).named("File"))?.focus()?;
for key in [Key::Down, Key::Right, Key::Down, Key::Enter] {
    app.key(key)?;
}
assert_eq!(app.state, Some("svg"));
# Ok::<(), zest::widgets::testing::TestError>(())
```

| 输入 | 结果 |
| --- | --- |
| F10 | 聚焦菜单栏中第一个可用的标题。 |
| 在菜单栏按左 / 右键 | 聚焦上一个或下一个标题。 |
| 在标题上按下 / 上键 | 打开第一个或最后一个可用的子项。 |
| 在纵向列表中按上 / 下键 | 循环浏览可用命令。 |
| 在分支上按右键 | 展开分支并聚焦第一条可用命令。 |
| Enter、空格、点击或轻触 | 展开分支，或执行叶子项的操作并关闭菜单。 |
| 在子菜单中按左键 / Escape | 返回上一级，焦点回到父项。 |
| 在已展开的菜单栏上移动指针 | 无需点击即可切换分支。 |

子菜单在父项旁打开，靠近边缘时会翻向内侧。空间不足时，单个面板显示当前层级和返回行。较长的面板可独立滚动。键盘导航会跳过空分支、分隔线和禁用行。`.checked(bool)` 显示的值由应用持有。对动态目标（包括嵌套命令）使用 `.key(...)`。参见[交互示例](demos.md#多级菜单)。

### 指针和触控

宿主通过 `Event` 传递以逻辑像素为单位的位置。触摸屏使用 `Event::Touch { id, phase, position }`，并为每个触点保持稳定的 ID。先发送 `TouchPhase::Start`，再发送移动事件，最后发送 `End` 或 `Cancel`。桌面运行器已经转换了这些事件。请勿再合成一次鼠标点击。

首个触点控制手势。轻触在松开时激活。移动超过 6 个逻辑像素后会取消轻触，即使滚动已到边界。横向拖动滑块会修改数值，纵向拖动会滚动其祖先容器。交互式画布、标签页和滚动条滑块直接接收拖动。

平移会一直使用最初的滚动视口，即使行已经卸载。剩余位移向父级传递，直到模态边界。额外触点会被忽略，但在 `CanvasView` 上可用第二根手指进行捏合缩放和平移。

失去焦点时发送 `Event::Focus(false)`，应用挂起时发送 `Event::Cancel`。失焦会取消手势和 IME 组合输入，同时阻止键盘输入。当窗口重新激活时发送 `Event::Focus(true)`。只有原组件实例仍可见、已启用且当前模态范围允许时，Zest 才会将焦点还给它。使用相同键的新实例不会继承输入。

### 系统栏和屏幕键盘

让 `FrameInput` 和所有指针事件都使用完整窗口的逻辑坐标。将 `Context::safe_area` 设为各边保留的逻辑像素数。Android 会自动处理。键盘覆盖导航栏时，取两者底部内边距的较大值。如果宿主已调整表面大小来排除某个栏，该边留为零。

`ui.viewport()` 返回可用尺寸。`ui.content_rect()` 还会给出可用区域在窗口中的起点。非零边距会裁剪根节点，使其能在保持 ID 不变的情况下滚动到焦点字段。弹出层也使用这个可用矩形。帧布局和 GPU 输出仍覆盖整个窗口。

```rust
use zest::prelude::*;
let mut ctx = Context::new();
ctx.safe_area = Edges { top: 24., bottom: 288., ..Edges::default() };
let frame = ctx.frame(FrameInput::new(390., 844.), |ui| {
    assert_eq!(ui.content_rect(), Rect::from_xywh(0., 24., 390., 532.));
    ui.label("Above the keyboard");
})?;
assert_eq!(frame.layout.viewport(), Size::new(390., 844.));
# Ok::<(), UiError>(())
```

### 拖入文件

`Event::HoveredFile`、`HoveredFileCancelled` 和 `DroppedFile` 传递系统文件拖放事件。调用 `ui.hovered_files()` 提供反馈，并在活动作用域中调用一次 `ui.take_dropped_files()` 获取路径。打开拖入的文件前检查类型和大小。即使键盘焦点仍在源应用，这些窗口级事件也可能到达。

## 布局与自定义组件

[颜色与自定义滑块](#颜色与自定义滑块) · [编辑渐变](#编辑渐变) · [图层效果](#图层效果) · [文档导航](#文档导航) · [动画](#动画)

面板使用逻辑像素和 Flexbox。行会在交叉轴上居中子项，列会拉伸子项。用 `.grow()` 占用剩余空间，`.wrap()` 允许换行，`.scroll()` 创建带裁剪的滚动视口，`.absolute(x, y)` 让元素脱离正常布局流。两个轴都支持滚动条。内部滚动到边界时，滚轮剩余的位移传给父级。在桌面窗口中，按住 Shift 滚动滚轮可横向滚动。

用 `Label::new(title).ellipsize()` 创建可缩短的单行标签。整形后的文本会适应分配的宽度，不会拆分字素簇。语义树中保留完整名称。`response.truncated()` 报告上一个已完成帧的截断情况，`ctx.displayed_label(&response.id)` 返回布局后实际绘制的字符串。可据此在提示框中显示完整标题，或在测试中检查窄屏布局。

```rust
use zest::prelude::*;

struct Gain<'a>(&'a mut f32);

impl Widget for Gain<'_> {
    fn ui(self, ui: &mut Ui<'_>) -> Response {
        ui.column(|ui| {
            ui.caption(format!("Gain  {:.1} dB", self.0));
            ui.add(Slider::new(self.0, -24.0..=6.0).named("Gain").step(0.5))
        })
    }
}

let mut ctx = Context::new();
let mut gain = -3.0;
ctx.frame(Size::new(380.0, 180.0), |ui| {
    let card = Panel::column().padding(12.0).radius(10.0)
        .shadow(Shadow::new(18., Color::BLACK.alpha(72).linear()).offset(0., 5.))
        .background(ui.theme().colors.surface);
    ui.panel(card, |ui| { ui.add(Gain(&mut gain)); });
})?;
# Ok::<(), zest::widgets::UiError>(())
```

`Panel::shadow` 在面板背景后方投射圆角轮廓的阴影。只有祖先节点会裁剪阴影。阴影不影响布局、滚动或命中测试。模糊半径是滤波器权重降至零时的距离，单位为逻辑像素。自定义画布上在填充前调用 `painter.shadow(bounds, radius, shadow)`。着色器用一个实例在普通图形所在的同一批次内计算滤波效果，无需中间纹理。

当复合组件本身需要角色、焦点或激活行为时，使用 `ui.region`。点击嵌套控件时，由该控件接收点击。

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut pinned = false;
ctx.frame(Size::new(380.0, 180.0), |ui| {
    let props = SemanticProperties::default().named("Brushes").test_id("brushes");
    let (row, _) = ui.region(
        "brushes", Panel::row().gap(12.0), SemanticRole::Row, props,
        |ui, _| {
            ui.label("Brushes");
            ui.checkbox(&mut pinned, "Pin");
        },
    );
    if row.clicked() {
        ui.label("Selected brushes");
    }
})?;
# Ok::<(), UiError>(())
```

`ui.canvas` 接收名称、样式、交互标志和绘制闭包。将绘制需要的数据移入闭包。Zest 在布局完成并应用实际裁剪区域后调用它。用 `CanvasInfo::bounds` 确定局部坐标，从返回的 `Response` 读取指针位置、捕获状态和按键。`Color::rgb` 接收打包的 sRGB。绘制图元时调用 `.linear()`。线条采用圆形端点，圆角矩形支持内描边。参见 [controls.rs](../../demos/gallery/src/controls.rs) 和 [canvas.rs](../../demos/gallery/src/canvas.rs)。

`Panel::radius` 为背景和边框设置圆角。用 `Panel::clip_rounded` 还可以裁剪子内容、指针命中区域和滚动条，并在溢出时启用滚动。`Image::radius` 随适配后图像的可见区域变化。绘制圆形头像时，使用正方形尺寸、`ImageFit::Cover` 和边长一半的半径。自定义画布可对单个图层调用 `Painter::with_rounded_clip`。参见[取色器](../../demos/gallery/src/images.rs)。

以 `Theme::light()`、`Theme::dark()` 或 `Theme::high_contrast()` 为起点。在首帧前设置 `context.theme`。`ui.set_theme` 安排下一帧切换窗口主题，`ui.with_theme` 在当前声明中更改子树的主题。将 `theme.transition` 设为 `Duration::ZERO` 可禁用内置过渡和 `ui.animate`。

### 颜色与自定义滑块

将 `ColorPicker` 与应用数据一起保存。用 `.opaque()` 隐藏不透明度选项。选择灰色或黑色时，取色器会记住色相。输入尚未完成时，`color()` 保留最后一个有效值。可用 `has_valid_input()` 控制“保存”按钮能否使用。用户选择另一个色样时，用 `set_color` 替换草稿。

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut picker = ColorPicker::new("Ink", Color::rgb(0x8046ec));
let mut value = 0.4;
ctx.frame(Size::new(360., 440.), |ui| {
    if ui.add(&mut picker).changed() {
        let ink = picker.color();
        assert_eq!(Color::from_hex(&ink.to_hex()), Some(ink));
    }
    let ink = picker.color();
    ui.add(Slider::new(&mut value, 0.0..=1.0).named("Strength").paint(move |p, info| {
        let track = info.track(12.);
        if !track.is_empty() {
            p.gradient(LinearGradient::horizontal(
                track, Color::BLACK.linear(), ink.linear()
            ).radius(6.))?;
        }
        p.circle(info.thumb(), 8., info.canvas.theme.colors.text.linear())
    }));
})?;
# Ok::<(), UiError>(())
```

在颜色区域中，用方向键调节饱和度和明度。按住 Shift 可加大步长。Home 和 End 分别将饱和度调到最小和最大，Page Down 选择黑色，Page Up 选择最大明度。色相和不透明度使用普通滑块。`Slider::paint` 只更改外观。它接收限制在范围内的值、比例、布局、状态和指针输入所用的同一坐标轴。

`Color::from_hex` 解析 `#RRGGBB` 和 `#RRGGBBAA`，Alpha 位于末尾。取色器也接受不带 `#` 的输入。`SrgbGradient::new(bounds, corners)` 接收四个用 sRGB 字节表示的颜色，顺序为左上、右上、左下、右下。用 `p.srgb_gradient(...)` 绘制可得到与颜色区域一致的渐变。`p.gradient(...)` 在线性光空间内对两个色标进行插值。

### 编辑渐变

`ui.gradient_panel` 为面板应用[多色标渐变](paths.md#多色标渐变)。渐变替换原背景并沿用面板的圆角半径、边框、阴影和变换。画布上使用 `p.fill_gradient(bounds, radius, &fill)`。

```rust
use zest::prelude::*;

let fill = Gradient::angled(35_f32.to_radians(), [
    (0., Color::rgb(0x283782)),
    (0.4, Color::rgb(0x11d6d1)),
    (1., Color::rgb(0xffec99)),
]);
let mut editor = GradientEditor::new("Sky", fill)?;
let mut picker = ColorPicker::new("Stop", editor.selected_color());
let mut ctx = Context::new();
ctx.frame(FrameInput::new(440., 580.), |ui| {
    let selection = (editor.selected(), editor.gradient().stops().len());
    ui.add(&mut editor);
    if selection != (editor.selected(), editor.gradient().stops().len())
        || picker.color() != editor.selected_color()
    {
        picker.set_color(editor.selected_color());
    }
    if ui.add(&mut picker).changed() {
        editor.set_selected_color(picker.color());
    }
    let panel = Panel::column().height(120.).radius(14.);
    ui.gradient_panel(panel, editor.gradient(), |_| {});
})?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

将两个编辑器都保存在应用状态中。无论填充类型如何，色带都从左到右显示色标。点按标记选中色标，拖动标记或点按空白处移动它。按住 Shift 点击会添加取样颜色。

Page Up 和 Page Down 选择相邻色标。方向键每次移动 1%，按住 Shift 时移动 10%。Home 和 End 将其移至两端。Enter 在最宽的间隔中插入色标。色标超过两个时可按 Delete 删除。滑块的语义范围为 0 到 100。

`Response::changed()` 报告对色带的编辑，包括色标顺序变化。读取 `selected()` 可单独跟踪选择。[Gallery 示例](../../demos/gallery/src/gradients.rs)提供触控按钮，用于循环选择、插入和删除色标，还能把填充导出为 Rust 表达式。

### 图层效果

`Ui::layer_panel` 将面板的阴影、背景、子项、焦点环和滚动条作为整体合成。整个面板可以一起淡出，合成前文字与面板自身背景之间的对比度保持不变。

```rust
use zest::prelude::*;

fn preview(ui: &mut Ui<'_>, opacity: f32) {
    let effect = Layer::opacity(opacity).saturation(0.4);
    let panel = Panel::column().background(Color::WHITE).padding(12.);
    ui.layer_panel(panel, effect, |ui| {
        ui.label("Preview");
        ui.button("Open");
    });
}
```

对带键的面板或控件响应中的 ID 调用 `ui.set_layer(&id, effect)`，可为已有子树应用效果。同一帧内同一个 ID 的最后一次设置生效。仅改变这些设置会保留布局、语义和输入，即使不透明度为零也一样。要禁用输入，使用 `ui.enabled(false, …)`。要移除子树，省略其声明。参见[合成顺序和范围](paths.md#隔离图层)以及[交互示例](demos.md#图层混合器)。

### 文档导航

在应用状态中为每个交互视口保留一个 `CanvasView`。中心位置使用文档坐标。缩放值表示每个文档单位对应的逻辑像素数，DPI 单独换算。[交通线路图](../../demos/gallery/src/map.rs)演示了如何剔除规则网格的不可见部分、选择车站和绘制标签。

```rust
use zest::prelude::*;

fn map(ui: &mut Ui<'_>, camera: &mut CanvasView) {
    let label = ui.canvas_text("Origin", ui.theme().body).unwrap();
    let style = Style { height: Length::Px(280.), ..Default::default() };
    ui.canvas_view("Document grid", style, camera, move |p, info, view| {
        let origin = Point::new(0., 0.);
        let step = Size::new(64., 64.);
        let (cols, rows) = view.visible_cells(origin, step, 1_000, 1_000);
        for y in rows {
            for x in cols.clone() {
                let dot = Point::new(x as f64 * step.width, y as f64 * step.height);
                p.circle(view.transform.map(dot), 2., info.theme.colors.muted.linear())?;
            }
        }
        label.paint(p, view.transform.map(origin), info.theme.colors.text)
    });
}

let mut ctx = Context::new();
let mut camera = CanvasView::default();
camera.set_zoom_range(0.5, 4.);
ctx.frame(FrameInput::new(520., 360.), |ui| map(ui, &mut camera))?;
# Ok::<(), UiError>(())
```

拖动或按方向键平移。按住 Shift 可增大方向键步长。Page Up 和 Page Down 以中心为基准缩放。按住 Ctrl 滚动滚轮（macOS 上为 Command）在指针位置缩放。双指手势可在缩放的同时移动焦点。普通滚轮事件滚动外层面板。嵌入式宿主可直接发送 `Event::Zoom { position, factor }`。

`CanvasProjection::visible` 给出保守估计的文档矩形，适合查询索引。绘制器会执行完整裁剪，包括祖先的圆角。要根据输入选取对象，用响应中的上一帧边界调用 `camera.project(bounds, bounds)`，再应用 `projection.inverse.map(point)`。程序调用 `pan` 时传入逻辑位移。即使达到配置的限制，`zoom_at` 也会让指定锚点下的文档位置保持不动。

每帧在延迟绘制闭包之前准备 `ui.canvas_text`。它返回自然尺寸，并与普通标签共用整形缓存和文本图集。无需增加场景节点即可在多个位置用不同着色绘制相同文本。长文档只需准备可见标签。为重要交互内容提供语义名称和等效控件。

### 动画

`ui.animate(key, target, transition)` 返回当前标量。新键从目标值开始。以后的每次变化都从 `FrameInput::time` 时刻的值继续，反向变化也一样。键属于当前面板和 `push_id` 作用域。为每条动画轨道分配唯一的键。帧成功完成后，所有未声明的轨道都会被丢弃。

```rust
use zest::prelude::*;

fn activity(ui: &mut Ui<'_>, busy: bool) {
    let t = ui.animate("status", if busy { 1. } else { 0. }, Transition::SPRING);
    let colors = ui.theme().colors;
    let tint = colors.muted.mix(colors.accent, t.clamp(0., 1.));
    ui.canvas("", Style { height: Length::Px(32.), ..Default::default() },
        false, move |p, info| {
            let origin = info.bounds.origin;
            let center = Point::new(origin.x + 16., origin.y + 16.);
            p.circle(center, 5. + 4. * t.clamp(0., 1.), tint.linear())
        });
}
```

`Transition::linear` 和 `smooth` 接收持续时间。`cubic_bezier` 接收持续时间和两个控制点。弹簧改变目标时保留速度。`Transition::spring(2.5, 0.72)` 指定以 Hz 为单位的频率和阻尼比。带检查的构造函数对无效输入返回 `None`。弹簧可能越过目标值。若要复用布局，在绘制时使用结果。若要让周围控件移动，将结果传给尺寸设置方法。在过渡稳定前，宿主应按 `Frame::repaint_after` 安排重绘。[曲线编辑器](../../demos/gallery/src/canvas.rs)演示了两种计时方式。

## 编辑器、图像和后台任务

[图像](#图像) · [后台任务](#后台任务)

`TextBuffer` 保留选区、撤销历史和 IME 预编辑文本。`TextEdit` 在声明期间借用该缓冲区。`.multiline(height)` 启用自动换行和内部滚动。`.byte_limit(n)` 限制替换后的大小。超出限制的插入会被整次拒绝。文本整形器对每个段落最多接受 64 KiB 的 UTF-8 文本，包括初始文本。仅改变选区会复用现有位图。大段落重排时保留完整几何信息，只栅格化可见瓦片。

组件默认包含 Noto Sans 和 Noto Sans Arabic。要使用其他字体，请向 `Context::with_fonts(&[font_bytes, fallback_bytes])` 传入可信的字体数据。直接使用 `zest-widgets` 时可关闭默认功能以移除内嵌字体。随库提供的字体覆盖图库中演示的语言。其他文字可能需要额外的回退字体族。

### 图像

```rust
use zest::prelude::*;

let pixels = ImageData::from_rgba8(2, 1, vec![255, 0, 0, 255, 0, 255, 0, 255])?
    .with_filter(ImageFilter::Linear);
let mut ctx = Context::new();
let frame = ctx.frame(Size::new(350.0, 180.0), |ui| {
    ui.row(|ui| {
        ui.add(Image::new(&pixels).width(100.0).alt("Two color swatch"));
        ui.add(Image::new(&pixels).size(70.0, 70.0).fit(ImageFit::Cover).radius(35.));
    });
})?;
assert_eq!(frame.stats.textures, 1);
# Ok::<(), Box<dyn std::error::Error>>(())
```

只创建一次 `ImageData` 并将其保存在应用中。克隆共享字节数据和上传标识。自定义画布可以在声明期间调用 `ui.image_id(&pixels)`，并在绘制回调中把结果传给 `zest::paint::Image::new`。CPU 帧独立于 GPU 持有所需资源。

默认的 `ImageFilter::Nearest` 保留原始纹素。为图像选择 `ImageFilter::Linear` 可让缩放后的图像更平滑。渲染器在过滤前会在线性光空间中将 RGB 乘以 Alpha，避免相邻透明像素影响可见边缘的颜色。

CPU 资源仍使用未预乘 Alpha 的 sRGB。更改过滤器会产生新的上传标识，请在帧间保留返回值。参见 [images.rs](../../demos/gallery/src/images.rs)。

对于同一设备的纹理，`FrameRenderer::register_filtered` 接受 `wgpu::FilterMode`。像素格式和内容由宿主控制。如果纹理的线性 RGB 已预乘 Alpha，使用 `Image::from_texture(id, width, height).premultiplied()`。在自定义画布上为该图像设置 `zest::paint::Image::premultiplied`。着色值始终使用未预乘的颜色。

### 后台任务

进行异步工作时，获取 `ui.repaint_signal()` 并将其移入工作任务。发出应用消息后调用 `signal.request()`。对于可被新请求替代的加载任务，用 `AsyncResource::begin` 获取一次性的生产者。在 UI 线程上，`poll` 无需等待即可发布最新结果。

```no_run
use zest::prelude::*;

let mut file = AsyncResource::<String, std::io::Error>::new();
run("Background file", move |ui| {
    if ui.button("Read file").clicked() {
        let request = file.begin(ui.repaint_signal());
        std::thread::spawn(move || {
            if !request.is_cancelled() {
                request.finish(std::fs::read_to_string("notes.txt"));
            }
        });
    }
    match file.poll() {
        LoadState::Loading => { ui.caption("Reading…"); }
        LoadState::Ready(text) => { ui.label(format!("{} bytes", text.len())); }
        LoadState::Failed(error) => { ui.label(error.to_string()); }
        _ => {}
    }
})?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

执行器由应用选择。新请求会取代之前的生产者。取消操作需要任务配合。未完成的生产者被丢弃时，会唤醒消费者并返回 `LoadState::Cancelled`。

## 列表与无窗口测试

[在无窗口环境下操作应用](#在无窗口环境下操作应用)

`ListLayout::fixed` 的存储开销恒定。`ListLayout::variable` 接收行高，使用前缀和与二分查找。仅为可见范围和两端的预渲染区调用行构建函数。数据和选择状态保存在行之外。

要聚焦或查询屏幕外的记录，先使用 `scroll_to` 挂载它。`reveal` 只滚动到刚好露出该行的位置。`index_at` 将内容位置映射为行。插入记录或行高变化后若要保持视图位置，请保存最新 `ListRange` 中首个可见项的键和像素偏移量。

```rust
use zest::prelude::*;

let keys = [10, 20, 30];
let old = ListLayout::variable([24.0, 40.0, 36.0]).unwrap();
let range = old.range(26.0, 60.0);
let anchor = old.anchor(range.offset, |i| keys[i]).unwrap();
assert_eq!(anchor, ListAnchor { key: 20, offset: 2.0 });
let updated = [5, 10, 20, 30];
let mut list = ListLayout::variable([28.0, 24.0, 40.0, 36.0]).unwrap();
assert!(list.restore(&anchor, |key| updated.iter().position(|k| k == key)));
let mut ctx = Context::new();
ctx.frame(Size::new(300.0, 180.0), |ui| {
    let range = list.show(ui, "list", 60.0, |i| updated[i], |ui, i| {
        ui.label(updated[i].to_string());
    });
    assert_eq!(range.offset, 54.0);
})?;
# Ok::<(), UiError>(())
```

同一个视图也能在测试中运行，无需创建窗口。

```rust
use zest::{prelude::*, semantics::SemanticQuery};

let mut ctx = Context::new();
let mut list = ListLayout::fixed(100_000, 42.0).unwrap();
list.scroll_to(99_999);
let mut selected = None;
let mut view = |ui: &mut Ui<'_>| {
    list.show(ui, "rows", 210.0, |i| i, |ui, i| {
        if ui.selectable(selected == Some(i), format!("Row {i}")).clicked() {
            selected = Some(i);
        }
    });
};
let viewport = Size::new(340.0, 300.0);
ctx.frame(viewport, &mut view)?;
let last = ctx.semantics().find_target(SemanticQuery::new().named("Row 99999"))?;
assert!(ctx.activate(&last));
ctx.frame(viewport, view)?;
assert_eq!(selected, Some(99_999));
# Ok::<(), Box<dyn std::error::Error>>(())
```

对仍有效的语义目标使用 `ctx.focus`、`ctx.set_value`、`ctx.scroll` 和 `ctx.type_text`。查询可按角色、名称、测试 ID、值、可用性和作用域筛选。`ctx.semantic_view()` 将状态与当前边界和裁剪信息结合。此检查 API 无需原生无障碍适配器。

### 在无窗口环境下操作应用

测试工具接收普通应用状态和视图函数。时钟和剪贴板仅供该测试使用。`click` 和 `tap` 向控件可见部分的中心发送实际指针或触摸事件。如果手势会被其他控件接收，操作就会失败。`activate`、`focus`、`type_text`、`select_text`、`replace_text`、`scroll` 和 `set_value` 使用匹配的语义实例。选区偏移量以 UTF-8 字节为单位，必须落在字素边界上。键入文本会替换选区。

```rust
use zest::{prelude::*, widgets::testing::{Harness, Query}};

#[derive(Default)]
struct Form { name: TextBuffer, saved: String }

impl Form {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.text_edit(&mut self.name, "Name");
        if ui.button("Save").clicked() {
            self.saved = self.name.text().into();
        }
    }
}
let mut app = Harness::new(
    Context::new(), FrameInput::new(360., 240.), Form::default(), Form::ui,
)?;
app.find(Query::new().named("Name"))?.replace_text("Tina")?;
app.find(Query::new().named("Name"))?.select_text(zest::text::Selection::new(0, 1))?;
app.find(Query::new().named("Name"))?.type_text("L")?;
app.find_visible(Query::new().named("Save"))?.tap()?;
assert_eq!(app.state.saved, "Lina");
# Ok::<(), zest::widgets::testing::TestError>(())
```

执行操作后，测试工具会继续处理立即重绘请求，直到达到上限。`advance` 控制经过的时间，`resize` 更改视口和 DPI，`step` 则在恰好一帧内处理一批已录制的事件。用 `frame` 查看最近一次的布局和显示列表。`find` 要求唯一匹配，`find_visible` 会先检查保守的矩形边界。点击和触摸还会在实际接触点检查圆角。参见[日记示例的测试场景](../../demos/adaptive/src/tests.rs)。

## 嵌入 wgpu 应用

[字形蒙版](#字形蒙版) · [文本图集](#文本图集) · [内存压力](#内存压力)

使用 `zest::gpu::wgpu` 重新导出的类型。每个设备集成创建一个 `FrameRenderer`，每个视图创建一个 `Context`。需要独立截图时，用 `Renderer::headless(Default::default())?` 搭建渲染桥接。

```rust
use zest::{gpu::{FrameRenderer, Renderer, RenderError, wgpu}, prelude::*};

fn attach(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    format: wgpu::TextureFormat,
) -> Result<(Context, FrameRenderer), RenderError> {
    let mut ctx = Context::new();
    ctx.theme.colors.background = Color::TRANSPARENT;
    let gpu = Renderer::from_device(device, queue, format)?;
    Ok((ctx, FrameRenderer::new(gpu)))
}

fn overlay(
    renderer: &mut FrameRenderer,
    frame: &Frame,
    pass: &mut wgpu::RenderPass<'_>,
) -> Result<(), RenderError> {
    let bundle = renderer.bundle(frame)?;
    pass.execute_bundles([&bundle]);
    Ok(())
}
```

使用只有一个匹配颜色目标、不带深度或模板附件的渲染通道。`from_device` 要求单采样。启用 4× MSAA 时，使用 `Renderer::from_device_with_samples(device, queue, format, 4)` 并在宿主通道中执行多重采样解析。先绘制宿主内容或加载已有附件。执行渲染包会重置通道绑定，后续绘制宿主内容前要重新绑定。未变动的渲染包可以重放。通过 `renderer.register_texture` 和 `Image::from_texture` 注册同一设备上的动态纹理。参见 [GPU 合成测试](../../demos/gallery/src/gpu_checks.rs)。

直接绘制图像时，每次重放都会采样纹理。`bundle` 在录制时处理图层和背景模糊，并立即提交额外的渲染通道。如果图层包含实时摄像头、视频帧或其他宿主动态纹理，只需调用一次 `prepare_bundle`，然后每帧在开启宿主通道前调用 `encode`。宿主可以在同一个命令编码器中生成输入。

```rust
use zest::gpu::{PreparedBundle, wgpu};

fn draw(
    ui: &PreparedBundle,
    encoder: &mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
) {
    let bundle = ui.encode(encoder);
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })],
        ..Default::default()
    });
    pass.execute_bundles([bundle]);
}
```

本例使用单采样目标。只要布局、绘制命令和纹理标识不变，就能复用已准备的渲染包。先完成一帧输出的编码，再刷新该渲染包的中间资源。

宿主通过 `FrameInput` 传入逻辑指针坐标和单调递增的时钟。将 `Event` 交给 `ctx.handle_event` 处理。如果返回 true，请在下一个依赖几何信息的事件到达前重建界面。根据 `Frame` 设置剪贴板、光标和 IME 候选区域。

用 `frame.repaint_after` 设置下一个定时器，用 `ctx.set_repaint_callback` 从工作任务唤醒宿主。渲染器在准备期间将图像写入操作加入队列。宿主提交自己编码的命令、呈现帧并轮询设备。更换设备后，重新建立集成并再次注册 GPU 持有的图像。

### 字形蒙版

文本像素有三个复用层次。CPU 栅格化器跨标签保留字形蒙版，每个段落保留其可见的位图瓦片，GPU 将小型文本位图打包进图集。修改标签时，即使段落要重新整形和绘制，也能复用单个字形的蒙版。

`Context::glyph_cache_stats()` 报告命中数、未命中数、字节数、条目数和实际 CPU 内存预算。在 `Context` 或 `Rasterizer` 上调用 `set_glyph_cache_budget(bytes)` 可更改上限。上限变化时会清空缓存。默认总预算为 1 MiB，由两代缓存共享，每代最多 2048 个条目。超大条目跳过缓存。预算设为零可禁用缓存。

字节数包含蒙版存储和字体变体坐标。字体、哈希表额外开销、布局、临时栅格化缓冲区和帧位图的占用另计。[帧基准测试](performance.md)对比了两种模式。

### 文本图集

`FrameRenderer::new` 预留四页 512 × 512 RGBA 图集的预算，按需分配。`FrameRenderer::with_text_atlas_budget(gpu, bytes)` 向下取整到 1 MiB 的整页。传入零可禁用打包。最大 512 × 128 像素的标签可以共用一页。大型瓦片、溢出的内容和普通图像使用独立纹理。预算仅限制活动图集页。调用 `text_atlas_stats()` 查看条目数、使用中的字节数、已分配字节数和实际预算。

槽位只在末尾追加。重新布局或淘汰条目时可能会替换碎片化的页面，而已录制的渲染包仍引用原有像素。渲染包会一直保留这些资源，直到宿主释放它。显式注册的纹理始终反映宿主的实时内容。在仍有渲染包使用它们时，必须保持纹理有效。

### 内存压力

收到 [winit 内存警告](https://docs.rs/winit/latest/winit/application/trait.ApplicationHandler.html#method.memory_warning)时，窗口宿主丢弃最后一帧并缩减 CPU 和 GPU 缓存。输入和定时器继续工作。下次重绘时会重新生成可见像素。

在嵌入式应用中，先释放不再使用的 `Frame` 和渲染包，再调用 `ctx.trim_memory()` 和 `FrameRenderer` 上的 `renderer.trim_memory()?`。上下文保留字体、整形结果、布局、焦点、选区、预编辑文本和滚动偏移。

渲染器丢弃自动上传的图像、图集页面、MSAA 中间目标和可复用的绘制缓冲区，并释放空闲的上传存储空间，无需等待 GPU。宿主轮询和应用纹理不受影响。保留的快照或渲染包仍然有效，可以继续持有自己的资源。

## 网格和控件样式

Flexbox 面板和 CSS Grid 面板可相互嵌套。传入 `Track::Px`、`Track::Percent`（用小数表示的比例）、`Track::Fr` 或 `Track::Auto` 组成的静态切片。网格线从 1 开始编号。0 表示自动放置。跨度按轨道数计算。

```rust
use zest::prelude::*;

let mut ctx = Context::new();
ctx.frame(FrameInput::new(680., 400.), |ui| {
    let grid = Panel::grid(&[Track::Px(180.), Track::Fr(1.)],
                           &[Track::Auto, Track::Auto]).gap(12.);
    ui.panel(grid, |ui| {
        ui.panel(Panel::column().cell(1, 1).span(2, 1), |ui| {
            ui.heading("Document");
        });
        ui.label("Actions");
        let save = Button::new("Save").primary()
            .bg(Color::rgb(0x0067c0)).rounded(12.).padding(16.)
            .shadow(Shadow::medium()).transition(150);
        if ui.add(save).clicked() {
            ui.request_repaint();
        }
    });
})?;
# Ok::<(), UiError>(())
```

`transition` 接收毫秒数，并遵循主题禁用动画的设置。[组件默认样式](themes.md)也适用于标准按钮辅助方法。

## 面板、图像和效果

使用 `Panel::gradient(top, bottom)` 创建垂直渐变填充。玻璃面板会采样同一渲染目标中先前绘制的内容，再叠加半透明颜色。因此要先绘制面板背后的内容。模糊会增加 GPU 工作量。

```rust
use zest::prelude::*;

let mut ctx = Context::new();
ctx.frame(FrameInput::new(560., 300.), |ui| {
    let colors = ui.theme().colors;
    ui.panel(Panel::column().height(200.).padding(32.)
        .gradient(colors.accent, colors.raised), |ui| {
        ui.panel(Panel::row().radius(10.).padding(12.)
            .glass(9., colors.surface.alpha(160)).rotate(-0.04).scale(0.95), |ui| {
            ui.label("Rotated content");
        });
    });
})?;
# Ok::<(), UiError>(())
```

变换保留元素在布局中原本占用的空间。角度以弧度表示。布局快照在选取和裁剪时会考虑嵌套变换。对单个组件使用 `ui.transformed(widget, affine)`。

启用可选功能 `images` 后，用 `ImageData::decode(bytes)` 解码 PNG、JPEG、WebP 或 UTF-8 编码的 SVG。`ImageData::load(path)` 从文件读取。要以指定分辨率栅格化，使用 `ImageData::from_svg(bytes, scale)`。外部文件引用已禁用。单边最长 16,384 像素，输出总量上限为 33,554,432 像素。将结果保存在 UI 闭包外以跨帧复用纹理。

自定义 WESL 材质和性能分析见[开发者工具](devtools.md)。

## 窗口装饰和桌面服务

保持 `WindowOptions::decorations` 启用即可使用平台窗口边框。在 Windows 上，`caption_colors` 接收背景色和前景色。要自定义标题栏，请设置 `options.decorations = false`，并在占满宽度的面板中调用 `ui.title_bar("Document")`。拖动标题可移动窗口，双击切换最大化状态，在 Windows 上右键点击可打开系统菜单。在 Windows 和 Linux 上可拖动无装饰窗口的边缘或角调整大小。标题栏按钮带有无障碍名称。

可选功能 `shell` 提供 `zest::desktop::shell`。在处理菜单前创建一次 `shell::menu_channel(ctx.repaint_signal())`。在事件循环线程上调用 `shell::tray(tooltip, &image, &items)`，传入由唯一字符串 ID 和标签组成的配对。保留返回的句柄。在视图中通过 `receiver.try_iter()` 取出所有待处理事件，按 `event.id()` 分发。`shell::menu` 还提供独立的原生菜单。可用性取决于宿主桌面环境。`shell::notify(title, body)` 请求发送通知。权限和投递由操作系统管理。参见 [Studio 示例](../../demos/gallery/examples/studio.rs)。
