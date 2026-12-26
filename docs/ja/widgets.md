# Zest のウィジェット、入力、wgpu との統合

[Zest](README.md) · [ドキュメント](index.md) · [English](../widgets.md) · [Русский](../ru/widgets.md) · [简体中文](../zh-CN/widgets.md) · [Español](../es/widgets.md) · **日本語** · [Português (Brasil)](../pt-BR/widgets.md)

**このページの内容** · [フレームの仕組み](#フレームの仕組み) · [識別と入力](#識別と入力) · [レイアウトと独自のウィジェット](#レイアウトと独自のウィジェット) · [エディター、画像、バックグラウンド処理](#エディター画像バックグラウンド処理) · [リストとウィンドウなしのテスト](#リストとウィンドウなしのテスト) · [wgpu アプリへの組み込み](#wgpu-アプリへの組み込み) · [グリッドとコントロールのスタイル](#グリッドとコントロールのスタイル) · [パネル、画像、エフェクト](#パネル画像エフェクト) · [ウィンドウの外観とデスクトップサービス](#ウィンドウの外観とデスクトップサービス)

ネイティブウィンドウには `desktop` を有効にします。CPU だけでフレームを生成する場合は `widgets`、既存のレンダラーに組み込む場合は `widgets,gpu` を使います。サンプルに応じて `images` や `shell` などのオプション機能も追加してください。[Cargo の機能一覧](reference.md#機能の選択)を参照してください。

## フレームの仕組み

[複数のウィンドウ](#複数のウィンドウ)

データはアプリが所有します。ウィンドウごとに永続的な `Context` があり、入力、識別情報、レイアウト、テキストキャッシュ、アニメーションを管理します。`Ui` の寿命は UI の宣言 1 回分です。`Frame` はレイアウトのスナップショット、順序付きの描画命令、表示対象の CPU テクスチャを所有するため、次の宣言が終わっても保持できます。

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

初期サイズ、最小サイズ、バックエンド、ルートパネルは `run_with(WindowOptions::new("Title"), context, view)` で設定します。ネイティブウィンドウのアイコンには `options.icon` に `Some(zest::desktop::WindowIcon::from_rgba(pixels, width, height)?)` を設定し、隙間なく並んだアルファ非乗算の RGBA8 ピクセルを渡します。Windows ではタスクバーにも同じアイコンが使われます。アプリ全体でアイコンを共有するプラットフォームでは、バンドルやランチャーのメタデータが使われます。

`ui.close()` は正常終了を要求します。`ui.minimize()` はデスクトップのウィンドウを最小化するか、Android のタスクをバックグラウンドに移します。組み込み先のホストは両方の要求を `Frame` から読み取れます。フラグは 1 フレームだけ有効で、閉じる操作が優先されます。デスクトップのイベントループはアイドル時に休止します。アニメーションや時間を置いた応答には `ui.request_repaint_after(duration)` で次のフレームを予約します。

ビューは構築ごとに 1 回実行されます。表示するウィジェットの宣言は必ず実行してください。例えばボタンの応答を先に取得してから他の条件と組み合わせます。`a || ui.button(...).clicked()` では短絡評価のためボタンが 1 フレーム消えることがあります。データの変更は同じクロージャーで後から宣言する UI に反映されます。組み込みの編集処理は先に宣言した兄弟要素を更新するために次のフレームを要求します。独自の処理で同じ動作が必要なら `ui.request_repaint()` を呼び出します。

### 複数のウィンドウ

メインスレッドで `run_windows` を 1 回呼び出します。各 `DesktopWindow` は専用のコンテキスト、GPU デバイス、再描画スケジュールを持ちます。アプリのデータは明示的に共有します。例えば、一方のウィンドウのボタンから、待機中のもう一方のウィンドウを起こせます。

> **Rust のサンプルをコピーするとき**　`# `（シャープと空白）で始まる行は rustdoc のテスト用です。既存の関数には処理本体をコピーし、エラー処理は自分のコードに合わせてください。`#[derive(...)]` などの Rust 属性はそのまま残します。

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

どちらかを閉じても他方は動き続けます。`RepaintSignal` は弱参照を保持し、コンテキストがなくなると `request()` は false を返します。`DesktopWindow::with_gpu` はコールバックに `&mut FrameRenderer` も渡します。[マテリアルプレビュー](../../demos/workbench/src/gpu.rs)ではこの仕組みでテクスチャに描画します。GPU オブジェクトのキャッシュキーには `gpu.renderer().id()` を使います。`RendererId` が変わったら、同じ GPU アダプターを使い続ける場合でもパイプラインを作り直し、テクスチャを再登録します。

wgpu がデバイスロストを報告すると、ウィンドウの実行環境はアプリとウィジェットの状態を保ち、レンダラーを交換して新しいデバイス上で UI を再構築します。そのフレームが処理した入力は一度だけ消費されます。再び復旧を試みるには、交換後のレンダラーで一度フレームの表示に成功する必要があります。デバイスロストを伴わない検証エラーなど、アプリのコードが返したエラーは呼び出し元に伝わります。

## 識別と入力

[メニューとショートカット](#メニューとショートカット) · [入れ子のメニュー](#入れ子のメニュー) · [ポインターとタッチ操作](#ポインターとタッチ操作) · [システムバーとソフトウェアキーボード](#システムバーとソフトウェアキーボード) · [ファイルのドロップ](#ファイルのドロップ)

静的なコントロールは呼び出し元のソース位置と周囲の識別子のパスで識別されます。ループ内や複数箇所から呼ばれる補助関数では、データモデルの安定した識別子を `add_keyed` または `push_id` に渡します。ラベルが変わってもフォーカスは維持されます。同じ親の下で ID を重複させるとノードの照合に失敗します。ノードを削除すると、保持していた操作状態も破棄されます。削除前に取得した `SemanticTarget` は、後に同じキーで作成した別のインスタンスには作用しません。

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

- `clicked()` はポインターを離す操作、キーボードからの実行、セマンティックな実行を扱います。複数の操作が同時に届いた場合は `activations()` でそれぞれの発生元を確認できます。
- `changed()` はバインドした値の変更、`submitted()` は単一行エディターでの Enter キー入力、`input_rejected()` はサイズ制限に達したことを示します。
- `has_focus()`、`hovered()`、`pressed()`、`rect` は直近の入力処理時の形状を反映します。新しく計算された矩形は `frame.layout.bounds(&id)` で取得します。
- `ui.enabled(false, |ui| ...)` は分岐全体を無効にします。`ui.modal` はウィンドウ単位のダイアログを作成します。開いている間は毎回宣言し、宣言をやめると以前のフォーカスが復元されます。高レベルのモーダルはウィンドウごとに 1 つ開けます。背景の押下で閉じるにはダイアログ内で `ui.pressed_outside()` を確認します。ダイアログ内のコンボボックスは独自の入れ子のフォーカス範囲を持ちます。
- キーボードでは Tab と Shift+Tab で移動します。スライダーは矢印キー、Page Up、Page Down、Home、End に対応します。プレーンテキストのクリップボード操作と IME 候補の表示位置はプラットフォーム層が処理します。

### メニューとショートカット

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

`ComboBox::new` には選択インデックスとラベルを渡します。未選択時の表示は `.placeholder(...)` で指定します。開いた候補は矢印キーで移動し、Enter で選択、Escape で閉じます。ポインターを重ねると、通常のパネルのクリップ範囲を越えてツールチップが表示されます。

操作の一覧には `menu_button`、既存の応答には `context_menu` を使います。いずれも選択した操作を 1 回だけ返します。各フレームでメニューを所有元と一緒に宣言します。右クリックの対象は登録済みの最も近い祖先です。メニューキーまたは Shift+F10 ではフォーカス中のコントロールから探します。上下キーは循環し、Home と End で最初と最後の有効な項目に移動します。外側をクリックすると押下イベントを消費してメニューを閉じます。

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

ラベル、項目順、ヒント、有効状態を変更するとメニューが閉じ、保留中の選択が破棄されます。対象が変わってもラベルが同じ場合は `MenuItem::key(document_id)` を使います。`hint` はショートカットの表示だけを行い、割り当ては行いません。閉じたコンテキストメニューは項目の遅延イテレーターを消費しません。

`Shortcut::command` は英字と数字の物理的なキー位置を使い、Windows と Linux では Ctrl、macOS では Command と組み合わせます。キリル文字配列でも同じキーを使えます。Shift を加えるには `.shift()`、F6 には `Shortcut::function(6)` を使います。アクティブな範囲が一致するショートカットを一度だけ消費します。エディターはクリップボード、選択、取り消し用の独自のショートカットを維持します。IME の変換中はアプリのキーの組み合わせが抑制されます。

### 入れ子のメニュー

`MenuItem` のツリーを `ui.menu_bar` に渡すと横型バー、`ui.vertical_menu` に渡すと常時表示の縦型リスト、`ui.menu_button` または `ui.context_menu` に渡すとポップアップになります。操作を持つのは末端の項目だけです。メニューは宣言した箇所で `Some(action)` を一度だけ返します。操作はアプリのデータを借用でき、`Clone` の実装は不要です。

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

| 入力 | 結果 |
| --- | --- |
| F10 | バーで最初の有効な見出しにフォーカスする。 |
| バーで左 / 右 | 前または次の見出しにフォーカスする。 |
| 見出しで下 / 上 | 最初または最後の有効な子項目を開く。 |
| 縦型リストで上 / 下 | 有効なコマンドを循環して移動する。 |
| 分岐で右 | 分岐を開き、最初の有効なコマンドにフォーカスする。 |
| Enter、スペース、クリック、タップ | 分岐を開くか、末端の項目を実行してメニューを閉じる。 |
| サブメニューで左 / Escape | 1 階層戻り、親項目にフォーカスを戻す。 |
| 開いたバーの上でポインターを移動 | クリックせずに分岐を切り替える。 |

サブメニューは親項目の横に開き、端に近いときは内側に向きを変えます。スペースが足りない場合は 1 枚のパネルに現在の階層と戻る行を表示します。長いパネルは個別にスクロールします。キーボード操作では空の分岐、区切り、無効な行を飛ばします。`.checked(bool)` が表示する値はアプリが所有します。入れ子のコマンドを含め、対象が動的に変わる場合は `.key(...)` を使います。[対話型サンプル](demos.md#階層メニュー)を参照してください。

### ポインターとタッチ操作

ホストは `Event` に論理ピクセル単位の位置を渡します。タッチスクリーンでは接触点ごとに安定した ID を付けた `Event::Touch { id, phase, position }` を使います。`TouchPhase::Start` を送り、続けて移動イベント、最後に `End` または `Cancel` を送ります。デスクトップの実行環境はすでにイベントを変換します。マウスのクリックを重複して生成しないでください。

最初の接触点がジェスチャーを制御します。タップは指を離したときに発動します。スクロールの端でも、6 論理ピクセルを超えて移動するとタップは解除されます。スライダーを横にドラッグすると値が変わり、縦にドラッグすると祖先がスクロールします。対話型キャンバス、タブ、スクロールバーのつまみにはドラッグが直接届きます。

行がツリーから外れてもパン操作は元のスクロール領域を維持します。残った移動量はモーダル境界まで親に渡ります。追加の接触は無視されますが、`CanvasView` では 2 本目の指でピンチとパンができます。

フォーカスを失ったら `Event::Focus(false)`、サスペンド時には `Event::Cancel` を送ります。フォーカスを失うとジェスチャーと IME 変換が取り消され、キーボード入力も止まります。ウィンドウが再びアクティブになったら `Event::Focus(true)` を送ります。元のインスタンスが表示中かつ有効で、現在のモーダル範囲で許可されている場合に限り、Zest は以前のウィジェットにフォーカスを戻します。同じキーの別インスタンスが入力を引き継ぐことはありません。

### システムバーとソフトウェアキーボード

`FrameInput` とすべてのポインターイベントにはウィンドウ全体の論理座標を使います。各辺で確保する論理ピクセル数を `Context::safe_area` に設定します。Android では自動的に行われます。キーボードがナビゲーションバーに重なる場合、下端は両者のうち大きい方を確保します。ホストがすでにバーを除いてサーフェスのサイズを調整している場合、その辺の値は 0 にします。

`ui.viewport()` は利用可能なサイズを返します。`ui.content_rect()` ではウィンドウ内の原点も取得できます。余白が 0 以外の場合はルートがクリップされ、ID を変えずにフォーカス中の欄までスクロールできます。ポップアップも同じ利用可能領域を使います。フレームのレイアウトと GPU 出力は引き続きウィンドウ全体を覆います。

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

### ファイルのドロップ

`Event::HoveredFile`、`HoveredFileCancelled`、`DroppedFile` は OS のファイルドラッグイベントを伝えます。フィードバックには `ui.hovered_files()` を呼び、アクティブな範囲でパスを受け取るには `ui.take_dropped_files()` を 1 回呼びます。ドロップされたファイルを開く前に種類とサイズを確認します。ウィンドウ単位のイベントなので、元のアプリにキーボードフォーカスがある間にも届くことがあります。

## レイアウトと独自のウィジェット

[色と独自のスライダー](#色と独自のスライダー) · [グラデーションの編集](#グラデーションの編集) · [レイヤーの効果](#レイヤーの効果) · [ドキュメント内の移動](#ドキュメント内の移動) · [アニメーション](#アニメーション)

パネルは論理ピクセルと Flexbox を使います。行は交差軸上で子を中央に揃え、列は子を引き伸ばします。余った領域には `.grow()`、折り返しには `.wrap()`、クリップ付きのスクロール領域には `.scroll()`、通常のフローの外に配置するには `.absolute(x, y)` を使います。スクロールバーは両軸に対応します。内側の端で余ったホイール移動量は親に渡ります。デスクトップでは Shift+ホイールで横にスクロールできます。

幅に合わせて省略できる 1 行ラベルには `Label::new(title).ellipsize()` を使います。シェーピング後のテキストは書記素クラスタを分割せずに割り当て幅に収まります。完全な名前はセマンティックツリーに残ります。`response.truncated()` は完了した直近のフレームで省略されたかを示し、`ctx.displayed_label(&response.id)` はレイアウト後に描画した文字列を返します。ツールチップに完全なタイトルを表示したり、狭いレイアウトをテストしたりするときに役立ちます。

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

`Panel::shadow` はパネルの角丸の輪郭に沿って背景の後ろに影を落とします。影をクリップするのは祖先だけです。影はレイアウト、スクロール、ヒットテストに影響しません。ぼかし半径はフィルターの重みが 0 になるまでの距離を論理ピクセルで表したものです。独自のキャンバスでは塗りの前に `painter.shadow(bounds, radius, shadow)` を呼びます。シェーダーは通常の図形と同じバッチ内の 1 インスタンスでフィルターを計算し、中間テクスチャを使いません。

複合ウィジェット自体に役割、フォーカス、実行操作が必要なら `ui.region` を使います。内側のコントロールをクリックすると、そのコントロールがクリックを受け取ります。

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

`ui.canvas` は名前、スタイル、対話の可否、描画クロージャーを受け取ります。描画に必要なデータはクロージャーに移します。Zest はレイアウトの後、実効クリップを適用した状態で呼び出します。ローカル座標には `CanvasInfo::bounds` を使い、ポインター位置、キャプチャ、キーは戻り値の `Response` から取得します。`Color::rgb` にはパックした sRGB を渡します。描画プリミティブには `.linear()` を呼びます。線の端は丸く、角丸矩形には内側の枠線を描けます。[controls.rs](../../demos/gallery/src/controls.rs) と [canvas.rs](../../demos/gallery/src/canvas.rs) を参照してください。

`Panel::radius` は背景と枠線の角を丸めます。子の内容、ポインターの判定範囲、スクロールバーもクリップするには `Panel::clip_rounded` を使います。内容があふれるとスクロールが有効になります。`Image::radius` はサイズ調整後の画像の表示領域に従います。丸い顔写真には正方形のサイズと `ImageFit::Cover` を組み合わせ、半径を一辺の半分にします。独自のキャンバスではレイヤーごとに `Painter::with_rounded_clip` を呼べます。[カラーピッカー](../../demos/gallery/src/images.rs)を参照してください。

`Theme::light()`、`Theme::dark()`、`Theme::high_contrast()` のいずれかを出発点にします。最初のフレームの前に `context.theme` を設定してください。`ui.set_theme` は次のフレームでウィンドウのテーマを変更するよう予約し、`ui.with_theme` は現在の宣言でサブツリーのテーマを変更します。組み込みのトランジションと `ui.animate` を無効にするには `theme.transition` を `Duration::ZERO` に設定します。

### 色と独自のスライダー

`ColorPicker` はアプリのデータと一緒に保持します。不透明度を隠すには `.opaque()` を使います。カラーピッカーは灰色や黒でも色相を記憶します。入力の途中では `color()` が直近の有効な値を保持し、`has_valid_input()` で保存ボタンの有効状態を制御できます。別の色見本を選んだら `set_color` で編集中の値を置き換えます。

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

色の領域では矢印キーで彩度と明度を調整します。Shift を押しながら操作すると刻み幅が大きくなります。Home と End で彩度の最小と最大、Page Down と Page Up で黒と最大の明度を選びます。色相と不透明度は通常のスライダーです。`Slider::paint` が変更するのは外観だけです。範囲内に収めた値、比率、レイアウト、状態、ポインター入力と同じ軸を受け取ります。

`Color::from_hex` は `#RRGGBB` と `#RRGGBBAA` を読み取ります。アルファは末尾です。カラーピッカーでは `#` のない入力も使えます。`SrgbGradient::new(bounds, corners)` は左上、右上、左下、右下の順に 4 色を sRGB のバイト値で受け取ります。色の領域と同じグラデーションを描くには `p.srgb_gradient(...)` を使います。`p.gradient(...)` は 2 つのカラーストップを線形光空間で補間します。

### グラデーションの編集

`ui.gradient_panel` はパネルに[複数のカラーストップを持つグラデーション](paths.md#複数のカラーストップを持つグラデーション)を適用します。背景を置き換え、既存の角丸半径、枠線、影、変換に従います。キャンバスでは `p.fill_gradient(bounds, radius, &fill)` を使います。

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

両方のエディターをアプリの状態に保持します。どの塗りの種類でも、グラデーションバーはカラーストップを左から右に並べます。マーカーをタップして選択し、ドラッグするか空白をタップして移動します。Shift+クリックでその位置の色を追加します。

Page Up と Page Down で隣のストップを選択します。矢印キーで 1%、Shift を押しながらなら 10% 移動します。Home と End で両端に移動します。Enter で最も広い隙間に挿入し、3 点以上ある場合は Delete で削除できます。スライダーのセマンティックな範囲は 0 から 100 です。

`Response::changed()` はストップの順序変更を含むグラデーションバーの編集を通知します。選択だけを追跡するには `selected()` を読みます。[Gallery のサンプル](../../demos/gallery/src/gradients.rs)ではストップを順に選択、挿入、削除するタッチボタンを追加し、塗りを Rust の式として出力します。

### レイヤーの効果

`Ui::layer_panel` はパネルの影、背景、子要素、フォーカスリング、スクロールバーをまとめて合成します。合成前の文字とパネル自身の背景とのコントラストを保ったまま、パネル全体をフェードできます。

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

キー付きパネルの ID やコントロールの応答 ID で `ui.set_layer(&id, effect)` を呼び、既存のサブツリーに効果を適用します。同じフレームでは ID ごとに最後の設定が有効です。この設定だけの変更なら不透明度が 0 でもレイアウト、セマンティクス、入力が維持されます。入力を無効にするには `ui.enabled(false, …)` を使い、ビューから削除するにはサブツリーの宣言を省きます。[合成順序と範囲](paths.md#独立レイヤー)および[対話型サンプル](demos.md#レイヤーミキサー)を参照してください。

### ドキュメント内の移動

操作可能なビューポートごとに `CanvasView` を 1 つ、アプリの状態として保持します。中心はドキュメント座標で表し、ズームはドキュメントの単位あたりの論理ピクセル数です。DPI は別に変換します。[路線図](../../demos/gallery/src/map.rs)では等間隔のグリッドの表示範囲外を除外し、駅を選択してラベルを描く方法を示しています。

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

ドラッグか矢印キーでパンします。Shift で矢印キーの移動量が増えます。Page Up と Page Down では中心を基準に、Ctrl+ホイール（macOS では Command）ではポインター位置を基準に拡縮します。2 本指なら拡縮しながら中心を移動できます。通常のホイール操作では外側のパネルがスクロールします。組み込み先のホストからは `Event::Zoom { position, factor }` を直接送信できます。

`CanvasProjection::visible` は表示範囲を余裕を持って囲むドキュメント矩形で、インデックスの検索に適しています。描画時には祖先の角丸を含むすべてのクリップを適用します。入力位置から選択するには応答の前回の境界で `camera.project(bounds, bounds)` を呼び、`projection.inverse.map(point)` を適用します。コードからの `pan` は論理座標の移動量を受け取ります。`zoom_at` は設定した上限や下限でも指定アンカーの下のドキュメント位置を固定します。

各フレームで遅延描画クロージャーの前に `ui.canvas_text` を準備します。自然なサイズが返り、通常のラベルと同じシェーピングキャッシュとテキストアトラスを使います。シーンノードを増やさずに複数の位置で色を変えて描画できます。長いドキュメントでは見えるラベルだけを準備します。重要な対話要素にはセマンティックな名前と同等の操作手段を用意します。

### アニメーション

`ui.animate(key, target, transition)` は現在のスカラー値を返します。新しいキーは目標値から始まります。以後の変更は反転も含め、`FrameInput::time` 時点の値から続きます。キーは現在のパネルと `push_id` の範囲に属します。各トラックに一意のキーを割り当てます。フレームが正常に完了すると宣言しなかったトラックは破棄されます。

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

`Transition::linear` と `smooth` は継続時間を受け取ります。`cubic_bezier` には継続時間と 2 つの制御点を渡します。ばねは目標が変わっても速度を維持します。`Transition::spring(2.5, 0.72)` は周波数（Hz）と減衰比を指定します。入力を検証するコンストラクターは不正な値に対して `None` を返します。ばねは目標値を超えることがあります。レイアウトを再利用するなら描画時に結果を使い、周囲のコントロールも動かすならサイズ設定に渡します。遷移が落ち着くまでホストは `Frame::repaint_after` に従います。[カーブエディター](../../demos/gallery/src/canvas.rs)で両方の時間制御を試せます。

## エディター、画像、バックグラウンド処理

[画像](#画像) · [バックグラウンド処理](#バックグラウンド処理)

`TextBuffer` は選択範囲、取り消し履歴、IME の未確定文字列を保持します。`TextEdit` は宣言中だけバッファーを借用します。`.multiline(height)` で折り返しと内部スクロールを有効にし、`.byte_limit(n)` で置換後のサイズを制限します。上限を超える挿入は全体が拒否されます。シェーピングに渡せる UTF-8 テキストは初期値も含めて 1 段落あたり 64 KiB までです。選択範囲だけの変更では既存のビットマップを再利用します。長い段落の再配置では全体の形状を保持し、表示中のタイルだけをラスタライズします。

ウィジェットには既定で Noto Sans と Noto Sans Arabic が含まれます。独自のフォントを使うには、信頼できるフォントデータを `Context::with_fonts(&[font_bytes, fallback_bytes])` に渡します。`zest-widgets` を直接使う場合は既定の機能を無効にして組み込みフォントを省けます。同梱のフォントはギャラリーで使う言語に対応しています。他の文字体系にはフォールバック用のファミリーを追加してください。

### 画像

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

`ImageData` は一度だけ作成し、アプリで保持します。クローンはバイト列とアップロード識別子を共有します。独自のキャンバスでは宣言中に `ui.image_id(&pixels)` を呼び、描画コールバック内でその結果を `zest::paint::Image::new` に渡せます。CPU フレームは GPU とは独立して画像を保持します。

既定の `ImageFilter::Nearest` は元のテクセルを維持します。拡縮した画像を滑らかにするには画像に `ImageFilter::Linear` を指定します。レンダラーはフィルター処理の前に線形光空間で RGB にアルファを乗算するため、隣の透明ピクセルの色が可視部分の縁に混ざりません。

CPU 側の画像はアルファ非乗算の sRGB のままです。フィルターを変えるとアップロード識別子が新しくなるため、戻り値はフレーム間で保持します。[images.rs](../../demos/gallery/src/images.rs) を参照してください。

同じデバイス上のテクスチャには、`FrameRenderer::register_filtered` に `wgpu::FilterMode` を渡せます。ピクセル形式と内容はホストが管理します。線形 RGB 値にアルファがすでに乗算されたテクスチャには `Image::from_texture(id, width, height).premultiplied()` を使います。独自のキャンバスでは、その画像に `zest::paint::Image::premultiplied` を設定します。色付けに使う色は常にアルファ非乗算です。

### バックグラウンド処理

非同期処理では `ui.repaint_signal()` を取得してワーカーに移します。アプリのメッセージを送ったら `signal.request()` を呼びます。後続の要求で置き換えられる読み込みでは `AsyncResource::begin` で 1 回限りの送信側を取得します。UI スレッドでは `poll` が待機せずに最新の結果を公開します。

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

エグゼキューターはアプリが選びます。新しい要求が以前の送信側に取って代わります。キャンセルは協調的に行います。完了前の送信側を破棄すると、受信側が `LoadState::Cancelled` で起こされます。

## リストとウィンドウなしのテスト

[ウィンドウなしでアプリを操作する](#ウィンドウなしでアプリを操作する)

`ListLayout::fixed` の記憶領域は一定です。`ListLayout::variable` は行の高さを受け取り、累積和を二分探索します。行の構築関数が呼ばれるのは表示範囲と前後の余分な範囲だけです。データと選択状態は行の外に保持します。

画面外のレコードを検索したりフォーカスしたりする前に `scroll_to` でツリーに追加します。`reveal` は行が見える最小限の距離だけ移動します。`index_at` はコンテンツ内の位置を行に変換します。挿入や高さの変更後も表示位置を維持するには、最新の `ListRange` から最初に見えるキーとピクセル単位のオフセットを保存します。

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

同じビューをウィンドウを作らずにテストできます。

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

有効なセマンティックターゲットに対して `ctx.focus`、`ctx.set_value`、`ctx.scroll`、`ctx.type_text` を使います。クエリは役割、名前、テスト ID、値、利用可否、範囲で絞り込めます。`ctx.semantic_view()` は状態と現在の境界およびクリップを組み合わせます。この検査 API はネイティブのアクセシビリティアダプターなしでも使えます。

### ウィンドウなしでアプリを操作する

テスト環境には通常のアプリの状態とビュー関数を渡します。時計とクリップボードはテスト専用です。`click` と `tap` はコントロールの表示部分の中央に実際のポインターイベントまたはタッチイベントを送ります。別のコントロールがジェスチャーを受け取る場合は失敗します。`activate`、`focus`、`type_text`、`select_text`、`replace_text`、`scroll`、`set_value` は一致したセマンティックなインスタンスを使います。選択のオフセットは書記素境界上の UTF-8 バイト位置です。文字を入力すると選択範囲が置き換わります。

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

操作後は上限まで即時再描画を処理します。`advance` は経過時間を制御し、`resize` はビューポートと DPI を変更し、`step` は記録済みの 1 バッチのイベントをちょうど 1 フレームで処理します。直近のレイアウトと表示リストは `frame` で確認します。`find` では一致が 1 件だけ必要です。`find_visible` は最初に広めの矩形境界で判定します。クリックとタップでは実際の接触位置で角丸も確認します。[日誌のテストシナリオ](../../demos/adaptive/src/tests.rs)を参照してください。

## wgpu アプリへの組み込み

[グリフマスク](#グリフマスク) · [テキストアトラス](#テキストアトラス) · [メモリ不足への対応](#メモリ不足への対応)

`zest::gpu::wgpu` で再公開されている型を使います。デバイスとの統合ごとに `FrameRenderer` を 1 つ、ビューごとに `Context` を 1 つ作成します。単独で画像を取得する場合は `Renderer::headless(Default::default())?` で橋渡し部分を構築します。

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

一致するカラーターゲットを 1 つ持ち、深度・ステンシルアタッチメントのないパスを使います。`from_device` は 1 サンプルを想定します。4× MSAA では `Renderer::from_device_with_samples(device, queue, format, 4)` を使い、ホストのパスでリゾルブします。ホストの内容を先に描くか、既存のアタッチメントを読み込みます。バンドルを実行するとパスのバインディングがリセットされます。次にホストが描画する前に再設定してください。変更のないバンドルは再生できます。同じデバイスで更新されるテクスチャは `renderer.register_texture` と `Image::from_texture` で登録します。[GPU 合成テスト](../../demos/gallery/src/gpu_checks.rs)を参照してください。

画像を直接描く場合、再生のたびにテクスチャをサンプリングします。`bundle` は記録時にレイヤーと背景ぼかしを処理し、追加のパスをすぐに送信します。レイヤー内でカメラ映像、動画フレームなどホストの更新されるテクスチャを使うには、`prepare_bundle` を一度実行し、毎フレーム、ホストのパスを開始する前に `encode` を呼びます。ホストは同じコマンドエンコーダー内で入力を生成できます。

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

この例はシングルサンプルのターゲットを使います。レイアウト、描画命令、テクスチャの識別子が変わらない間は準備済みのバンドルを再利用します。バンドルの中間リソースを更新する前に、そのフレームの出力のエンコードを完了してください。

ホストは `FrameInput` にポインターの論理座標と単調増加する時刻を渡します。`Event` は `ctx.handle_event` で処理します。true が返ったら、次に形状に依存するイベントが来る前に UI を再構築します。`Frame` を基にクリップボード、カーソル、IME 候補の領域を設定します。

次のタイマーには `frame.repaint_after`、ワーカーからホストを起こすには `ctx.set_repaint_callback` を使います。レンダラーは準備時に画像の書き込みをキューに入れます。ホストは自身のエンコーダーで記録したコマンドを送信し、画面に表示してデバイスをポーリングします。デバイスを交換したら統合を作り直し、GPU の画像を再登録します。

### グリフマスク

テキストのピクセルは 3 段階で再利用されます。CPU のラスタライザーはラベルをまたいでグリフマスクを記憶します。各段落は表示中のビットマップタイルを保持します。GPU は小さなテキストビットマップをアトラスに詰めます。ラベルの変更で段落のシェーピングと描画をやり直す場合も、個々のグリフマスクは再利用できます。

`Context::glyph_cache_stats()` はヒット数、ミス数、バイト数、エントリ数、CPU 側の実効メモリ上限を返します。`Context` または `Rasterizer` の `set_glyph_cache_budget(bytes)` で上限を設定でき、上限が変わるとキャッシュは消去されます。既定ではそれぞれ最大 2048 件の 2 世代で 1 MiB を共有します。大きすぎるエントリはキャッシュを通りません。上限 0 で無効になります。

バイト数にはマスクの記憶領域とフォントのバリエーション座標が含まれます。フォント、ハッシュテーブルのオーバーヘッド、レイアウト、ラスタライズの一時バッファー、フレームのビットマップは別の消費量です。[フレームのベンチマーク](performance.md)で有効時と無効時を比較できます。

### テキストアトラス

`FrameRenderer::new` は 512 × 512 の RGBA ページ 4 枚分を上限とし、必要に応じて割り当てます。`FrameRenderer::with_text_atlas_budget(gpu, bytes)` では 1 MiB のページ単位に切り捨てます。0 を渡すとパッキングを無効にできます。512 × 128 ピクセルまでのラベルはページを共有できます。大きなタイル、収まらなかった内容、通常の画像には独立したテクスチャを使います。上限は使用中のアトラスページだけに適用されます。エントリ数、使用中と割り当て済みのバイト数、実効上限は `text_atlas_stats()` で確認します。

スロットは末尾にだけ追加されます。記録済みのバンドルが元のピクセルを参照していても、レイアウトの再計算やエントリの追い出し時に断片化したページが置き換わる場合があります。ホストがバンドルを解放するまで、そのリソースは維持されます。明示的に登録したテクスチャはホストの最新の内容を反映します。いずれかのバンドルが参照している間は有効に保ってください。

### メモリ不足への対応

ウィンドウホストは [winit のメモリ警告](https://docs.rs/winit/latest/winit/application/trait.ApplicationHandler.html#method.memory_warning)を受け取ると、最後のフレームを破棄し、CPU と GPU のキャッシュを縮小します。入力とタイマーは動作を続けます。次の再描画で表示ピクセルが再生成されます。

組み込み先では不要な `Frame` とレンダーバンドルを解放してから、`ctx.trim_memory()` と `FrameRenderer` の `renderer.trim_memory()?` を呼びます。コンテキストはフォント、シェーピング結果、レイアウト、フォーカス、選択範囲、未確定文字列、スクロール位置を保持します。

レンダラーは自動アップロードした画像、アトラスページ、中間 MSAA ターゲット、再利用用の描画バッファーを破棄します。空いているアップロード領域は GPU を待たずに解放します。ホストのポーリングやアプリのテクスチャには影響しません。保持したスナップショットやバンドルは引き続き有効で、自身のリソースを保持できます。

## グリッドとコントロールのスタイル

Flexbox と CSS Grid のパネルは入れ子にできます。`Track::Px`、`Track::Percent`（割合を小数で指定）、`Track::Fr`、`Track::Auto` の静的なスライスを渡します。グリッド線の番号は 1 から始まります。0 は自動配置です。スパンはトラック数で指定します。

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

`transition` はミリ秒を受け取り、テーマでモーションが無効な場合はその設定に従います。[コンポーネントの既定値](themes.md)は標準のボタン用ヘルパーにも適用されます。

## パネル、画像、エフェクト

縦方向の塗りには `Panel::gradient(top, bottom)` を使います。ガラス調のパネルは同じ描画ターゲットに描画済みの内容をサンプリングし、半透明の色を重ねます。背後にある内容を先に描いてください。ぼかしには追加の GPU 処理が必要です。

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

変換しても元のレイアウト上の占有領域は変わりません。角度はラジアンで指定します。レイアウトのスナップショットは選択とクリップのときに入れ子の変換を考慮します。単一のウィジェットには `ui.transformed(widget, affine)` を使います。

オプションの `images` を有効にすると、`ImageData::decode(bytes)` で PNG、JPEG、WebP、UTF-8 の SVG をデコードできます。`ImageData::load(path)` はファイルを読み込みます。指定した解像度でラスタライズするには `ImageData::from_svg(bytes, scale)` を使います。外部ファイル参照は無効です。各辺は最大 16,384 ピクセル、出力全体は 33,554,432 ピクセルまでです。フレームをまたいでテクスチャを再利用できるよう、結果を UI クロージャーの外に保持します。

独自の WESL マテリアルとプロファイリングについては[開発者ツール](devtools.md)を参照してください。

## ウィンドウの外観とデスクトップサービス

システムのウィンドウ枠を使うには `WindowOptions::decorations` を有効のままにします。Windows では `caption_colors` に背景色と前景色を渡せます。タイトルバーをカスタマイズするには `options.decorations = false` を設定し、幅いっぱいのパネルで `ui.title_bar("Document")` を呼びます。タイトルのドラッグでウィンドウを移動し、ダブルクリックで最大化と復元を切り替えます。Windows では右クリックでシステムメニューが開きます。Windows と Linux では枠のないウィンドウの辺や角をドラッグしてサイズを変更できます。タイトルバーのボタンにはアクセシブルな名前があります。

オプションの `shell` で `zest::desktop::shell` が使えます。メニュー処理の前に `shell::menu_channel(ctx.repaint_signal())` を一度作成します。イベントループのスレッドで、一意な文字列 ID とラベルの組を渡して `shell::tray(tooltip, &image, &items)` を呼びます。返されたハンドルは保持してください。ビューで `receiver.try_iter()` からイベントをすべて取り出し、`event.id()` に応じて振り分けます。`shell::menu` は単独のネイティブメニューも提供します。利用可否はホストのデスクトップ環境によります。`shell::notify(title, body)` は通知を要求します。許可と配信は OS が管理します。[Studio のサンプル](../../demos/gallery/examples/studio.rs)を参照してください。
