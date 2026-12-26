# Zest 编辑器组件、数据表格与面板停靠

[Zest](README.md) · [文档](index.md) · [English](../extras.md) · [Русский](../ru/extras.md) · **简体中文** · [Español](../es/extras.md) · [日本語](../ja/extras.md) · [Português (Brasil)](../pt-BR/extras.md)

**本页内容** · [在按钮、快捷键和搜索中共用操作](#在按钮快捷键和搜索中共用操作) · [撤销与重做](#撤销与重做) · [虚拟表格与树](#虚拟表格与树) · [分割面板与停靠](#分割面板与停靠) · [可编辑表格与日期](#可编辑表格与日期) · [检查数据与编辑代码](#检查数据与编辑代码) · [富文本、通知与拖放](#富文本通知与拖放)

在 `zest` 入口库中启用 `extras`。它包含 `widgets`，支持无窗口测试。需要原生窗口时再启用 `desktop`。将每个控制器保存在持有其所显示数据的应用结构体中。

## 在按钮、快捷键和搜索中共用操作

命令保存带类型的操作、标签、可选快捷键、关键词和焦点角色。注册表拒绝重复操作以及作用域重叠的相同快捷键。`set_enabled` 同时影响快捷键、按钮、菜单和命令面板。

> **复制 Rust 示例。** 以 `# `（井号和空格）开头的行用于 rustdoc 测试。将主要逻辑复制到已有函数中时，沿用自己的错误处理方式。请保留 `#[derive(...)]` 等 Rust 属性。

```rust
use zest::{extras::{Command, CommandPalette, CommandRegistry}, prelude::*};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action { ToggleGrid, Reset }
let mut registry = CommandRegistry::new([
    Command::new(Action::ToggleGrid, "Toggle grid")
        .keywords("guides сетка").shortcut(Shortcut::command('G')),
    Command::new(Action::Reset, "Reset view")
        .shortcut(Shortcut::function(4))
        .when_focused(SemanticRole::InteractiveCanvas),
])?;
registry.set_enabled(&Action::Reset, false);
let mut palette = CommandPalette::default();
let mut grid = false;
let mut ctx = Context::new();
let mut show = |ui: &mut Ui<'_>| {
    if ui.take_shortcut(Shortcut::command('K')) {
        palette.open(ui);
    }
    let button = registry.button(ui, &Action::ToggleGrid).unwrap();
    let menu = ui.context_menu(&button, registry.commands().iter()
        .map(|command| command.menu_item(Some(&button.id)))).copied();
    let shortcut = registry.take_shortcut(ui).copied();
    let chosen = palette.show(ui, &registry).copied();
    for action in [button.clicked().then_some(Action::ToggleGrid), menu, shortcut, chosen]
        .into_iter().flatten()
    {
        match action {
            Action::ToggleGrid => grid = !grid,
            Action::Reset => {}
        }
    }
};
let viewport = Size::new(680.0, 520.0);
ctx.frame(viewport, &mut show)?;
ctx.handle_event(Event::Shortcut(Shortcut::command('G')));
ctx.frame(viewport, show)?;
assert!(grid);
# Ok::<(), Box<dyn std::error::Error>>(())
```

将原所有者的 ID 传给 `Command::menu_item`，以便焦点进入菜单后，受焦点范围限制的命令仍可用。参阅 [Material Lab 的视口菜单](../../demos/workbench/src/app.rs)。

命令面板会记住搜索框获取焦点之前的焦点位置。目标被禁用或移除后，其作用域内的命令不再可用。用上下方向键或 Page Up、Page Down 选择，Enter 执行，Esc 关闭。点击外部也会关闭面板。每帧都应在视图中调用 `show`。

## 撤销与重做

已准备好的编辑用 `History::execute`。交互拖动可立即发布更新，在松开时只调用一次 `record`。两个事务方法都必须在出错时保留输入。失败的步骤留在原栈中。记录新编辑会丢弃先前的重做分支。

```rust
use zest::extras::{History, Transaction};

struct SetZoom { from: u8, to: u8 }
impl Transaction<u8> for SetZoom {
    type Error = &'static str;
    fn apply(&mut self, zoom: &mut u8) -> Result<(), Self::Error> {
        if *zoom != self.from { return Err("zoom changed"); }
        *zoom = self.to;
        Ok(())
    }
    fn revert(&mut self, zoom: &mut u8) -> Result<(), Self::Error> {
        if *zoom != self.to { return Err("zoom changed"); }
        *zoom = self.from;
        Ok(())
    }
}

let mut zoom = 100;
let mut history = History::new(64);
history.execute(&mut zoom, SetZoom { from: 100, to: 125 }).unwrap();
assert!(history.undo(&mut zoom).unwrap());
assert_eq!(zoom, 100);
assert!(history.redo(&mut zoom).unwrap());
assert_eq!(zoom, 125);
```

## 虚拟表格与树

表格接收索引到键的映射函数，仅为已挂载行创建单元格。排序后键的字符串形式仍需唯一。表头固定。排序请求带有列和方向，应用可重排索引或获取新页面。选择状态与键绑定。单元格内的子控件可独立处理输入。

```rust
use zest::{extras::{Column, SortDirection, Table}, prelude::*};

let mut ctx = Context::new();
let mut ids = vec![23, 8, 17];
let mut rows = ListLayout::fixed(ids.len(), 42.0).unwrap();
let mut table = Table::new("Materials", [
    Column::new("Number").width(100.0).sortable(),
    Column::new("Name").weight(2.0),
]);
table.select(Some(8));
ctx.frame(Size::new(440.0, 280.0), |ui| {
    let result = table.show(ui, "materials", 220.0, &mut rows, |i| ids[i],
        |ui, id, column| {
            ui.label(if column == 0 { id.to_string() } else { format!("Sample {id}") });
        });
    if let Some(sort) = result.sort_changed {
        ids.sort_unstable();
        if sort.direction == SortDirection::Descending { ids.reverse(); }
        ui.request_repaint();
    }
})?;
assert_eq!(table.selected(), Some(&8));
# Ok::<(), UiError>(())
```

树采用前序遍历，根深度为零。缺少父节点或键重复会导致验证失败。`replace` 在发布前检查新结构。`reveal` 展开祖先，选中指定键并滚动到该节点。第二个参数决定是否移动键盘焦点。

```rust
use zest::{extras::{Tree, TreeItem}, prelude::*};

let mut files = Tree::new("Files", [
    TreeItem::new(10, 0, "Shaders"),
    TreeItem::new(11, 1, "preview.wesl"),
    TreeItem::new(12, 1, "surface.wesl"),
])?;
assert_eq!(files.visible_count(), 1);
assert!(files.reveal(&12, true));
let mut ctx = Context::new();
ctx.frame(Size::new(350.0, 280.0), |ui| {
    files.show(ui, "files", 220.0);
})?;
assert_eq!(files.selected(), Some(&12));
assert_eq!(files.visible_count(), 3);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## 分割面板与停靠

`SplitPane::new(Axis::Row, 0.3)` 将区域左右分隔，左侧占 30%。`Axis::Column` 上下分隔。`show` 的回调接收 `Side` 和实际逻辑尺寸。设置 `min_lengths` 为内容保留足够空间。拖动分隔条或用方向键调整大小，双击重置。

`Dock` 管理窗口内的分割和标签组。为每个标签指定唯一且稳定的 ID，其字符串形式也用作标签名。回调只针对各面板的活动标签执行，因此应在回调之外保存持久编辑数据。

```rust
use zest::{extras::{Dock, Edge}, prelude::*};

let mut dock = Dock::new(["Preview", "Source"])?;
let main = dock.first_pane();
let inspector = dock.split(main, Edge::Right, 0.32, ["Inspector"])?;
let mut ctx = Context::new();
ctx.root = Panel::column().fill();
ctx.frame(Size::new(860.0, 520.0), |ui| {
    dock.show(ui, "workspace", ui.viewport(), |ui, tab, size| {
        ui.heading(*tab);
        ui.caption(format!("{:.0} × {:.0}", size.width, size.height));
    });
})?;
assert_eq!(dock.active(inspector), Some(&"Inspector"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

将标签拖到标签栏以插入，拖到中央以合并，拖到边缘以分割面板。按 Esc 取消。代码中使用 `select`、`move_tab`、`split_tab` 或 `close`。移除面板的最后一个标签时会折叠空分支。整个工作区至少保留一个标签。

[Material Lab](../../demos/workbench/src/app.rs) 展示了这些组件如何与实时 GPU 预览、数据模型和键盘命令面板配合。

### 保存工作区

将停靠布局与应用数据分开保存。为标签选择支持 Serde 序列化和反序列化的持久标识符。布局存储分割树、尺寸、面板 ID、标签顺序和当前选择。

```rust
use zest::extras::{Dock, Edge};

let mut dock = Dock::new(["Map", "History"])?;
let inspector = dock.split(dock.first_pane(), Edge::Right, 0.30, ["Inspector"])?;
let saved = dock.save_layout()?;
let restored = Dock::<String>::load_layout(&saved)?;
assert_eq!(restored.active(inspector).map(String::as_str), Some("Inspector"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

先将布局加载到临时值，再替换运行中的工作区。`load_layout` 会验证版本、树、比例、标识符和活动索引。新会话不会延续未完成的拖动。

若要在原生窗口之间共享标签，创建 `DockWindows<T>`，每个窗口用唯一的 `u64` 键插入一个停靠布局。各窗口闭包共享该对象，分别调用 `show(ui, key, ui.viewport(), render)`。原生宿主提供客户区物理原点和缩放比例。放下标签时考虑各面板的旋转、缩放和裁剪，包括跨不同 DPI 的显示器。移动会唤醒两个视图。移出最后一个标签会关闭空窗口。用 `remove(key)` 移除已关闭窗口。如果合成器隐藏全局坐标，只能在本窗口内拖动。参阅[双窗口示例](demos.md#双窗口停靠)与[多窗口测试](../../crates/zest-extras/tests/windows.rs)。

## 可编辑表格与日期

`DataGrid` 持有字符串单元格。编辑、排序、筛选和移动列都会保留源索引。Enter 保存单元格，Esc 取消，离开单元格时提交编辑。`visible_rows` 按显示顺序返回源索引。表格只构建可见行。

```rust
use zest::{extras::{Column, DataGrid, Date, DatePicker, Plot}, prelude::*};

let mut grid = DataGrid::new("Orders", [Column::new("Stock").sortable(), Column::new("Run")]);
grid.push(["Linen", "120"]);
grid.push(["Hemp", "80"]);
let mut picker = DatePicker::new(Date::from_ymd_opt(2026, 12, 1).unwrap()).range();
let mut plot = Plot::new(vec![120., 80.]).bars();
let mut ctx = Context::new();
ctx.frame(FrameInput::new(720., 850.), |ui| {
    grid.show(ui, "orders", 220.);
    if picker.show(ui, "ship") && let Some((start, end)) = picker.selection() {
        ui.label(format!("{start} to {end}"));
    }
    plot.show(ui, "Copies", 120.);
})?;
# Ok::<(), UiError>(())
```

省略 `.range()` 即选择单日，省略 `.bars()` 即绘制折线图。用指针或方向键选择样本并读取 `plot.selection()`。非有限值产生空缺，方向键会跳过这些位置。

## 检查数据与编辑代码

`widgets` 特性包含 `Inspect` 和 `CodeEditor`。派生的控件使用字段名作为稳定键。用 `#[inspect(name = "...")]` 更改标签，或用 `#[inspect(skip)]` 从检查器中排除字段。内置实现覆盖布尔值、数字、颜色、字符串和文本缓冲区。字符串字段在显示期间保留选区和撤销历史。嵌套结构体可实现或派生相同的 trait。

```rust
use zest::prelude::*;

#[derive(Inspect)]
struct Material {
    color: Color,
    #[inspect(name = "Surface roughness")]
    roughness: f32,
    enabled: bool,
}

fn properties(ui: &mut Ui<'_>, material: &mut Material, source: &mut TextBuffer) {
    if ui.inspect(material) {
        ui.request_repaint();
    }
    ui.add(CodeEditor::new(source).height(280.).completions(["Color", "Material"]));
}
```

编辑器显示行号并高亮 Rust 语法。前缀补全候选来自关键词、文档中的名称和调用方提供的符号。编辑和撤销使用普通文本缓冲区。

## 富文本、通知与拖放

```rust
use std::time::Duration;
use zest::{extras::{DragDrop, RichText, Toast}, prelude::*};

fn view(ui: &mut Ui<'_>, drag: &mut DragDrop<u32, u32>, toast: &mut Toast) {
    let source = ui.button("Invoice 42");
    drag.source(&source, || 42);
    let target = ui.button("Archive");
    drag.target(ui, &target, 1);
    if let Some((folder, item)) = drag.finish(ui) {
        toast.push(format!("Moved {item} to folder {folder}"), Duration::from_secs(3));
    }
    let help = RichText::new()
        .styled("Tip ", Font::new(14., 600), ui.theme().colors.accent)
        .text("Drag an invoice or ").link("open help", "help");
    if help.show(ui, "tip") == Some("help") {
        toast.push("Drop on Archive to move an invoice", Duration::from_secs(4));
    }
    toast.show(ui, "notifications");
}
```

在帧间保留拖动状态和提示消息队列。可按任意顺序注册目标和来源，之后调用一次 `finish`。Esc 取消拖动。富文本链接将目标地址交回应用处理。轻提示只显示在窗口内。要请求系统通知，请用[桌面服务](widgets.md#窗口装饰和桌面服务)。

可选特性 `dialogs` 在 Windows、macOS 和 Linux 上重新导出 `zest::extras::FileDialog` 和 `AsyncFileDialog`。例如点击按钮后调用 `FileDialog::new().pick_folder()`，取消时返回 `None`。[Studio 示例](../../demos/gallery/examples/studio.rs)使用文件过滤器和明确的打开、保存操作。
