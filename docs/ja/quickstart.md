# Zest で最初の Rust アプリを作る

[Zest](README.md) · [ドキュメント](index.md) · [English](../quickstart.md) · [Русский](../quickstart-ru.md) · [简体中文](../zh-CN/quickstart.md) · [Español](../es/quickstart.md) · **日本語** · [Português (Brasil)](../pt-BR/quickstart.md)

**このページの内容** · [ライブラリを試す](#ライブラリを試す) · [ウィンドウを作る](#ウィンドウを作る) · [ウィンドウなしでフォームをテストする](#ウィンドウなしでフォームをテストする) · [既存のレンダラーに組み込む](#既存のレンダラーに組み込む) · [関連ガイド](#関連ガイド)

## ライブラリを試す

[Intel Mac での Metal](#intel-mac-での-metal) · [インスペクターとベンチマーク](#インスペクターとベンチマーク) · [階層メニュー](#階層メニュー) · [グラデーション](#グラデーション) · [レイヤーと不透明度](#レイヤーと不透明度) · [システムの外観](#システムの外観) · [Windows での起動](#windows-での起動)

Rust 1.95 以降を使い、リポジトリのルートで次のいずれかのアプリを実行します。

| コマンド | 試すこと |
| --- | --- |
| `cargo run -p zest-gallery --locked` | **Colors** で夕焼けの色を変更し、**Source** でページのコードを確認します。 |
| `cargo run -p zest-gallery --example settings --locked` | Zest の設定で[ライト](../settings-light.png)または[ダーク](../settings-dark.png)テーマ、アクセントカラー、コントロールのサイズを選びます。 |
| `cargo run -p zest-gallery --locked -- --page menus` | [階層メニュー](../menus.png)を開き、上部のバーやサイドバーから図柄を変更します。 |
| `cargo run -p zest-gallery --locked -- --page gradients` | [グラデーション](../gradients.png)を調整し、**Copy Rust** で塗りのコードをコピーします。 |
| `cargo run -p zest-gallery --locked -- --page layers --samples 4` | [レイヤーミキサー](../layers.png)で **Boats** を選び、帆船の不透明度を下げます。 |
| `cargo run -p zest-gallery --example studio --features studio --locked` | **Editions** でセルを編集し、**Source** で補完を試します。**Appearance** でテーマを調整して JSON で保存します。 |
| `cargo run -p zest-workbench --locked` | **Viewport** でモデルを回転し、マテリアルを編集してタブを隣のパネルの端にドラッグします。 |
| `cargo run -p zest-adaptive --locked` | 日誌に記事を追加し、ウィンドウ幅を変えます。幅が 780 論理ピクセル未満だと一覧と詳細が別々に開きます。 |

ギャラリーでは Ctrl+K でコマンド、Ctrl+Shift+T でテーマエディター、Ctrl+Shift+I でウィジェットのインスペクターを開きます。macOS では Ctrl の代わりに Command を使ってください。日誌の変更はプロセス終了まで保持されます。

### Intel Mac での Metal

macOS 15 搭載の一部の Intel Mac では、Metal デバイスの作成時に `Parent device is lost` が発生します。`wgpu` のログに `invalid value 'metal3.2'` があれば、リポジトリのルートで Python 3 を使ってギャラリーを起動してください。

```sh
python3 tools/metal31.py run -p zest-gallery --locked
python3 tools/metal31.py run -p zest-gallery --example settings --locked
```

[スクリプト](../../tools/metal31.py)は `target` 内の `wgpu-hal 30.0.1` のローカルコピーで、macOS 15 の Intel Mac 向けに Metal Shading Language 3.1 を選びます。変更はその Cargo コマンドだけに適用されます。Radeon R9 M370X ではギャラリーが起動しますが、Workbench の 3D プレビューで GPU がリセットされることがあります。Intel Iris Pro では別の Metal コンパイルエラーが発生する場合があります。

### インスペクターとベンチマーク

標準の Zest ホストのウィンドウで **F12** を押すと[インスペクター](devtools.md)が開きます。マウスによる選択を有効にしてウィジェットをクリックします。ブラウザーでは [WebGPU の例](webgpu.md)を試せます。

[測定表](README.md#cpu-フレーム時間のベンチマーク)では同じ 5 シーンで Zest、GPUI、gpui-fast、dear-imgui-rs を比較しています。値は CPU のフレーム準備時間をマイクロ秒で示します。[測定方法とコマンド](benchmarks.md)を使えば手元でも再現できます。

### 階層メニュー

Ctrl+M で **Menus** を開き、上部のバーで **Design → Petals → Count → 8 petals**、縦のメニューで **Palette → Cool → Tide** を選びます。図を右クリックしてもコマンドを開けます。

横のバーには `ui.menu_bar`、縦のリストには `ui.vertical_menu` を使います。どちらも同じ `MenuItem` ツリーを受け取ります。`ui.menu_button` と `ui.context_menu` もサブメニューに対応します。

```rust
use zest::prelude::*;

fn commands() -> [MenuItem<&'static str>; 2] {
    [
        MenuItem::submenu("File", [
            MenuItem::submenu("Export", [
                MenuItem::new("PNG", "png"),
                MenuItem::new("SVG", "svg"),
            ]),
            MenuItem::separator(),
            MenuItem::new("Save", "save").hint("Ctrl+S"),
        ]),
        MenuItem::new("Help", "help"),
    ]
}

fn menus(ui: &mut Ui<'_>) -> Option<&'static str> {
    let top = ui.menu_bar(commands());
    let side = ui.panel(Panel::column().width(200.), |ui| ui.vertical_menu(commands()));
    top.or(side)
}
```

F10 で上部メニューにフォーカスし、左右キーで移動します。[サイドメニュー](../menus-vertical.png)では上下キーを使います。Enter またはスペースで枝を開くかコマンドを選択します。右キーで次の階層へ進み、Esc で一つ戻ります。[狭い画面](../menus-touch.png)では親の名前の横にある矢印をタップして戻れます。`.checked(true)` はチェックマーク、`.hint("Ctrl+S")` はヒントを表示します。実際のショートカットは `Shortcut` で登録します。

アプリ独自の wgpu パスで描画する場合は [`zest-immediate` のメニュー](reference.md#メニュー-api-の選び方)を使えます。`ui.menu_bar` と `ui.vertical_menu` の内部で `ui.menu` を入れ子にし、`ui.menu_item` で選択を処理します。

[ギャラリーのソース](../../demos/gallery/src/menus.rs) · [ヘッドレスでのメニューテスト](widgets.md#入れ子のメニュー)

### グラデーション

ギャラリーで **Ctrl+9** を押します。カラーストップをドラッグするか、選択してからバー上の移動先をタップします。Shift+クリックでその位置の色を追加します。Page Up と Page Down で対象を切り替え、矢印キーで 1%、Shift 併用で 10% 移動します。**Layers** をオフにすると手前の円が消え、塗りだけを確認できます。

**Copy Rust** で `let fill = …` 宣言をコピーします。ウィンドウのコールバックで `ui.gradient_panel` の前に貼り付けるとパネルに適用できます。次は 3 色の線形グラデーションです。

```rust
use zest::prelude::*;

fn preview(ui: &mut Ui<'_>) {
    let fill = Gradient::angled(35_f32.to_radians(), [
        (0., Color::rgb(0x2a166c)),
        (0.4, Color::rgb(0x11d6d1)),
        (1., Color::rgb(0xffec99)),
    ]);
    let panel = Panel::column().height(120.).radius(14.);
    ui.gradient_panel(panel, &fill, |_| {});
}
```

[GradientEditor の例](widgets.md#グラデーションの編集)ではバーと選択中のストップ用カラーピッカーを追加する方法を示します。

### レイヤーと不透明度

ギャラリーで **Ctrl+0** を押します。風景全体は **Scene**、個別のグループは **Sky**、**Peaks**、**Boats** を選びます。不透明度、彩度、明るさ、コントラストを調整します。**Original** で設定を保ったまま元の表示に切り替えられます。**Copy Rust** は選択中のレイヤーの設定をコピーします。

文字とボタンを含むパネルを薄く表示するにはグループに効果を適用します。重なった要素を先にまとめて描画し、指定した不透明度で画像を合成します。

```rust
use zest::prelude::*;

fn preview(ui: &mut Ui<'_>) {
    let layer = Layer::opacity(0.7).saturation(0.3);
    let panel = Panel::column().padding(16.).background(Color::rgb(0x31498a));
    ui.layer_panel(panel, layer, |ui| {
        ui.add(Label::new("Preview").color(Color::WHITE));
    });
}
```

既存のウィジェットには `ui.set_layer(&response.id, layer)` を使います。キャンバスでは `p.with_layer(layer, |p| …)` と `p.with_opacity(0.5, |p| …)` が使えます。不透明度は 0 から 1 で、0 でもウィジェットは領域、フォーカス、入力処理を保持します。操作を無効にするには `ui.enabled(false, |ui| …)` で囲みます。

### システムの外観

Zest は標準ではアプリのテーマを保ちます。OS の色、フォント、コントロールのサイズを使うにはウィンドウ単位で有効にします。crates.io の 0.3.0 では `.with_native_theme(true)` を使います。次の例はローカル版の新しい API を使用します。システムフォントを取得できない場合は同梱フォントに切り替わります。

```rust
use zest::prelude::*;

fn main() -> zest::desktop::Result {
    let options = WindowOptions::new("Notes").with_platform_style(PlatformStyle::Native);
    run_with(options, Context::new(), |ui| {
        ui.heading("Notes");
        if ui.button("Close").clicked() {
            ui.close();
        }
    })
}
```

macOS ではシステムのウィンドウ枠を使います。Zest は AppKit から色、文字サイズ、アクセシビリティ設定を取得し、GPU でウィジェットを描画します。どの環境でもライト表示は `ctx.theme = Theme::macos(false)`、ダーク表示は `Theme::macos(true)` でプレビューできます。

[設定の例](../../demos/gallery/examples/settings.rs)で ⌘F を押し、「шрифт」と入力して Enter を押します。⌘1〜⌘5 で各セクションに移動します。変更はそのウィンドウを閉じるまで有効です。

`.with_native_theme(true)` でも引き続きシステムの外観を有効にできます。Studio はこのモードで起動し、macOS ではシステムのタイトルバーとウィンドウボタンを保ちます。`-- --classic` を付けると Zest の標準テーマとタイトルバーを比較できます。詳しくは[テーマガイド](themes.md)をご覧ください。

### Windows での起動

主要な 3 つのデモをコンソールなしでビルドすると、Windows のエクスプローラーからダブルクリックで起動できます。Cargo の標準設定では `.exe` が `target/release` に生成されます。

```sh
cargo build --release --locked -p zest-gallery -p zest-workbench -p zest-adaptive --features windows-gui
```

## ウィンドウを作る

リポジトリの外で `cargo new hello-zest` を実行し、`hello-zest` ディレクトリに移動します。`Cargo.toml` の `[dependencies]` に [crates.io の `zest-ui`](https://crates.io/crates/zest-ui) を追加します。

```toml
zest = { package = "zest-ui", version = "0.3.0", features = ["desktop"] }
```

`hello-zest` と同じ親ディレクトリにあるローカル版で開発するには、代わりにパスで依存関係を指定します。

```toml
zest = { path = "../zest", features = ["desktop"] }
```

`src/main.rs` を次のコードで置き換えます。例のラベルは英語です。日本語に変える場合は[フォントの対応文字](fonts.md)を確認し、`Context::with_fonts(&[font_bytes, fallback_bytes])` と `run_with` で独自のフォントを指定してください。

```rust
use zest::prelude::*;

#[derive(Default)]
struct Form {
    name: TextBuffer,
    greeting: String,
}

impl Form {
    fn show(&mut self, ui: &mut Ui<'_>) {
        ui.heading("Welcome");
        let field = ui.add(
            TextEdit::new(&mut self.name)
                .named("Name")
                .placeholder("What is your name?"),
        );
        let name = self.name.text().trim();
        let greet = ui.add_enabled(!name.is_empty(), Button::new("Say hello").primary());
        if !name.is_empty() && (field.submitted() || greet.clicked()) {
            self.greeting = format!("Hello, {name}!");
        }
        ui.label(&self.greeting);
    }
}

fn main() -> zest::desktop::Result {
    let mut form = Form::default();
    run("My app", move |ui| form.show(ui))
}
```

`cargo run` を実行し、名前を入力して Enter かボタンを押します。欄が空のときはボタンが無効です。`Form` がフレーム間のデータを保持し、Zest がウィジェットの状態、フォーカス、スクロール、レイアウト結果を保持します。並べ替えや絞り込みを行う行には `ui.add_keyed` または `ui.push_id` で安定したキーを指定します。

## ウィンドウなしでフォームをテストする

同じファイルの末尾にテストを追加し、`cargo test` を実行します。グラフィックスデバイスなしで同じコントロールをテストできます。

```rust
#[test]
fn greeting() -> Result<(), zest::widgets::testing::TestError> {
    use zest::widgets::testing::{Harness, Query};

    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(360., 300.),
        Form::default(),
        Form::show,
    )?;
    app.find(Query::new().named("Name"))?.type_text("Lena")?;
    app.find_visible(Query::new().named("Say hello"))?.tap()?;
    assert_eq!(app.state.greeting, "Hello, Lena!");
    Ok(())
}
```

## 既存のレンダラーに組み込む

`features = ["widgets", "gpu"]` を有効にし、`zest::gpu::wgpu` を使います。デバイス、キュー、カラーターゲット形式を `Renderer::from_device` に渡し、得られたレンダラーを `FrameRenderer::new` に渡します。`Context::frame` でフレームを作り、`FrameRenderer::bundle` を呼んで返された `RenderBundle` を自身のレンダーパス内で実行します。[統合ガイド](widgets.md#wgpu-アプリへの組み込み)と [GPU テスト](../../demos/gallery/src/gpu_checks.rs)を参照してください。

レイヤー内のテクスチャが毎フレーム変わる場合は、最初に一度 `FrameRenderer::prepare_bundle` を呼びます。以降は各フレームでテクスチャ更新後、メインパスを開く前に `prepared.encode(&mut encoder)` を呼び、パス内で `pass.execute_bundles([bundle])` を使ってバンドルを実行します。`FrameRenderer::bundle` では記録時点でレイヤーの内容が固定されます。

組み込み用の `zest-immediate` では `Ui` と `DrawListMut` に `with_layer` と `with_opacity` があります。効果は選択したリストのコマンドに適用されます。グループ内で更新するテクスチャには `WgpuRenderer::prepare_draw_data` を使います。

UI シェーダーは [WESL モジュール](../../crates/zest-gpu/src/shaders)にあります。リンク済みモジュールは Cargo の `OUT_DIR` 内に WGSL として出力されます。独自パスの実装には[マテリアルシェーダー](../../demos/workbench/src/shaders)と[パイプライン作成コード](../../demos/workbench/src/gpu.rs)を参照してください。

## 関連ガイド

- [ウィジェット、アニメーション、入力、仮想リスト](widgets.md)
- [テーマと JSON の自動再読み込み](themes.md)
- [ベクターグラフィックスと変換](paths.md)
- [コマンド、履歴、表、パネル](extras.md)
- [パフォーマンス測定](performance.md)
- [デスクトップのアクセシビリティ](accessibility.md)
- [Android](android.md) と [実験的な iOS 対応](ios.md)
