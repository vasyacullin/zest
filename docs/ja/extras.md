# Zest のエディター部品、データグリッド、ドッキング

[Zest](README.md) · [ドキュメント](index.md) · [English](../extras.md) · [Русский](../ru/extras.md) · [简体中文](../zh-CN/extras.md) · [Español](../es/extras.md) · **日本語** · [Português (Brasil)](../pt-BR/extras.md)

**このページの内容** · [ボタン、ショートカット、検索で同じ操作を使う](#ボタンショートカット検索で同じ操作を使う) · [元に戻す操作とやり直し](#元に戻す操作とやり直し) · [仮想テーブルとツリー](#仮想テーブルとツリー) · [ペインの分割とドッキング](#ペインの分割とドッキング) · [編集可能なグリッドと日付](#編集可能なグリッドと日付) · [データの検査とコード編集](#データの検査とコード編集) · [リッチテキスト、通知、ドラッグ＆ドロップ](#リッチテキスト通知ドラッグドロップ)

`zest` の `extras` 機能を有効にします。`widgets` が含まれ、ヘッドレステストでも使えます。ネイティブウィンドウには `desktop` も追加します。各コントローラーは表示するデータを所有するアプリの構造体に一緒に保持します。

## ボタン、ショートカット、検索で同じ操作を使う

コマンドは型付き操作、ラベル、任意のショートカット、検索語、フォーカスの役割を保持します。レジストリは操作の重複と、適用範囲が重なる同一ショートカットを拒否します。`set_enabled` はショートカット、ボタン、メニュー、パレットに一括で反映されます。

> **Rust のサンプルをコピーするとき**　`# `（シャープと空白）で始まる行は rustdoc のテスト用です。既存の関数には処理本体をコピーし、エラー処理は自分のコードに合わせてください。`#[derive(...)]` などの Rust 属性はそのまま残します。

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

`Command::menu_item` に元の所有者の ID を渡すと、フォーカスがメニューに移っても、その範囲に限定したコマンドを使えます。[Material Lab のビューポートメニュー](../../demos/workbench/src/app.rs)を参照してください。

パレットは検索欄に移る前のフォーカスを記憶します。無効化や削除された対象のコマンドは使えなくなります。上下キーまたは Page Up、Page Down で選び、Enter で実行、Esc で閉じます。外側のクリックでも閉じます。ビューでは毎フレーム `show` を呼びます。

## 元に戻す操作とやり直し

準備済みの編集には `History::execute` を使います。ドラッグ中は変更を即座に反映し、離したときに一度だけ `record` を呼べます。トランザクションの両メソッドはエラー時に入力を保つ必要があります。失敗した操作は元のスタックに残ります。新たな編集を記録すると以前のやり直し履歴を破棄します。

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

## 仮想テーブルとツリー

テーブルはインデックスからキーを得る関数を受け取り、マウント済みの行にだけセルを作ります。並べ替え後も文字列表現が一意なキーを使います。ヘッダーは固定です。並べ替え要求には列と方向が含まれ、アプリ側でインデックスの並べ替えや次ページの取得ができます。選択はキーに対応し、セル内の子コントロールは自身で入力を処理できます。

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

ツリーは根の深さを 0 とする先行順です。親が欠けたりキーが重複したりすると検証に失敗します。`replace` は反映前に新しい構造を調べます。`reveal` は祖先を展開し、指定したキーを選択してそこまでスクロールします。第 2 引数でキーボードフォーカスを移すかを決めます。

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

## ペインの分割とドッキング

`SplitPane::new(Axis::Row, 0.3)` は左右に分け、左側に 30% を割り当てます。`Axis::Column` は上下に分けます。`show` のコールバックは `Side` と実際の論理サイズを受け取ります。内容を保護するには `min_lengths` を設定します。ドラッグか矢印キーでサイズを変え、ダブルクリックで元に戻します。

`Dock` はウィンドウ内の分割とタブグループを管理します。各タブに一意で安定した ID を付け、その文字列表現をラベルに使います。コールバックは各ペインのアクティブなタブだけで実行されるため、永続的な編集データは外に保持します。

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

タブバーへドラッグすると挿入、中央で合流、端でペインを分割します。Esc でキャンセルします。コードからは `select`、`move_tab`、`split_tab`、`close` を使います。ペインの最後のタブを取り除くと空の枝が畳まれます。ワークスペース全体には最低 1 つのタブが必要です。

[Material Lab](../../demos/workbench/src/app.rs) はこれらを GPU のライブプレビュー、データモデル、キーボード操作のコマンドパレットと組み合わせています。

### ワークスペースの保存

ドッキング配置はアプリのデータと別に保存します。タブの ID には Serde のシリアライズとデシリアライズに対応する永続的な値を使います。レイアウトには分割ツリー、サイズ、ペイン ID、タブ順、選択状態が含まれます。

```rust
use zest::extras::{Dock, Edge};

let mut dock = Dock::new(["Map", "History"])?;
let inspector = dock.split(dock.first_pane(), Edge::Right, 0.30, ["Inspector"])?;
let saved = dock.save_layout()?;
let restored = Dock::<String>::load_layout(&saved)?;
assert_eq!(restored.active(inspector).map(String::as_str), Some("Inspector"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

使用中のワークスペースを置き換える前に一時変数へ読み込みます。`load_layout` はバージョン、ツリー、比率、識別子、アクティブなインデックスを確認します。新しいセッションでは中断したドラッグを引き継ぎません。

ネイティブウィンドウ間でタブを共有するには `DockWindows<T>` を作り、ウィンドウごとに一意の `u64` キーでドックを一つ登録します。各クロージャで共有し、それぞれ `show(ui, key, ui.viewport(), render)` を呼びます。ネイティブホストがクライアント領域の物理原点と倍率を提供します。ドロップ時は DPI の異なる画面間でも各ペインの回転、拡縮、クリップを考慮します。移動は両ビューを起こします。最後のタブを移すと空きウィンドウが閉じます。閉じたウィンドウは `remove(key)` で除きます。コンポジターが全体座標を隠す場合、ドラッグは同一ウィンドウ内に限られます。[2 ウィンドウの例](demos.md#2-つのウィンドウ間でのドッキング)と[複数ウィンドウのテスト](../../crates/zest-extras/tests/windows.rs)を参照してください。

## 編集可能なグリッドと日付

`DataGrid` は文字列セルを所有します。編集、ソート、絞り込み、列の移動でも元のインデックスは保たれます。Enter でセルを保存し、Esc で取り消し、セルから離れると編集が確定します。`visible_rows` は表示順で元のインデックスを返します。表は表示中の行だけを作ります。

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

1 日だけ選ぶには `.range()` を、折れ線グラフには `.bars()` を省きます。ポインターか矢印キーでサンプルを選び、`plot.selection()` を読み取ります。非有限値はグラフの切れ目になり、矢印キーはその部分を飛ばします。

## データの検査とコード編集

`widgets` 機能には `Inspect` と `CodeEditor` が含まれます。自動生成したコントロールはフィールド名を安定したキーとして使います。ラベルを変えるには `#[inspect(name = "...")]`、表示から除くには `#[inspect(skip)]` を使います。真偽値、数値、色、文字列、テキストバッファーには組み込みの実装があります。文字列フィールドは表示中、選択と取り消し履歴を保持します。入れ子の構造体にも同じトレイトを実装または導出できます。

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

エディターは行番号と Rust の構文強調を表示します。前方一致の補完候補にはキーワード、文書内の名前、呼び出し側が渡すシンボルを使います。編集と取り消しには通常のテキストバッファーを使います。

## リッチテキスト、通知、ドラッグ＆ドロップ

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

ドラッグ状態とトーストのキューをフレーム間で保持します。対象とドラッグ元を任意の順で登録し、最後に `finish` を一度呼びます。Esc でドラッグをキャンセルします。リッチテキストのリンクは処理先をアプリに返します。トーストはウィンドウ内に表示されます。システム通知には[デスクトップサービス](widgets.md#ウィンドウの外観とデスクトップサービス)を使います。

任意機能 `dialogs` は Windows、macOS、Linux で `zest::extras::FileDialog` と `AsyncFileDialog` を再エクスポートします。例えばボタンのクリック後に `FileDialog::new().pick_folder()` を呼びます。キャンセルすると `None` が返ります。[Studio の例](../../demos/gallery/examples/studio.rs)ではファイルフィルターと明示的な開く操作、保存操作を使います。
