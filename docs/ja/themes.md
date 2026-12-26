# Zest のテーマ、システムの外観、JSON のライブ編集

[Zest](README.md) · [ドキュメント](index.md) · [English](../themes.md) · [Русский](../ru/themes.md) · [简体中文](../zh-CN/themes.md) · [Español](../es/themes.md) · **日本語** · [Português (Brasil)](../pt-BR/themes.md)

**このページの内容** · [プラットフォームの外観](#プラットフォームの外観) · [ファイル形式](#ファイル形式) · [自動再読み込み](#自動再読み込み) · [ビジュアル編集](#ビジュアル編集)

任意機能 `theme-files` で `Theme` に JSON の読み込みと書き出しを追加します。ネイティブウィンドウには `desktop` も追加します。[Orchard プリセット](../../demos/gallery/themes/orchard.json)でギャラリーを起動するとライブ編集を試せます。

```sh
cargo run -p zest-gallery --locked -- --theme-file demos/gallery/themes/orchard.json
```

ギャラリーを開いたままファイルを保存するか、ローカルの JSON をウィンドウにドロップします。組み込みの配色を選ぶと監視を停止します。**Edit** でプレビューを開き、アクセントカラーを選ぶか **Custom color** で彩度、明度、色相、16 進値を調整します。ボタンの文字色はアクセントの輝度に応じて明暗が決まります。**Copy JSON** でテーマ全体をコピーします。Esc でプレビューを破棄し、**Apply** で変更をメモリに保持します。元ファイルは変更されません。

## プラットフォームの外観

`PlatformStyle`、`apply_native_theme`、macOS コントロールを使う例にはローカルのリポジトリが必要です。crates.io の `zest-ui` 0.3.0 でシステムの外観を使うには `WindowOptions::new("Notes").with_native_theme(true)` を指定します。

プラットフォームのスタイルはウィンドウごとに有効にします。標準ではコンテキストのテーマとフォントが保たれます。デスクトップ機能を使った起動例です。

> **Rust のサンプルをコピーするとき**　`# `（シャープと空白）で始まる行は rustdoc のテスト用です。既存の関数には処理本体をコピーし、エラー処理は自分のコードに合わせてください。`#[derive(...)]` などの Rust 属性はそのまま残します。

```no_run
# #[cfg(feature = "desktop")] {
use zest::prelude::*;

let options = WindowOptions::new("Notes").with_platform_style(PlatformStyle::Native);
run_with(options, Context::new(), |ui| {
    ui.heading("Notes");
    ui.primary_button("Create");
})?;
# }
# Ok::<(), Box<dyn std::error::Error>>(())
```

従来の `.with_native_theme(true)` でも同じ設定になります。`PlatformStyle::Classic` ではコンテキストが保たれます。ホストは起動時にシステムの外観を読み取り、対応する変更を検知するとテーマを更新します。Zest は取得した色、フォント、間隔、角丸半径でコントロールを描画します。Windows では UISettings を使い Segoe UI を探します。macOS では AppKit の色と文字サイズを使い、Linux では利用可能なら GNOME 設定と fontconfig を参照します。Android ではシステムのフォント倍率を、API 31 以降ではシステムパレットも使います。iOS では UIKit が外観情報を提供します。システムフォントが使えない場合は同梱の代替フォントを保持します。

フォントを変えずに一度だけテーマを取得するには `zest::desktop::native_theme(dark)` を呼びます。埋め込みビューやオフスクリーンビューでシステムフォントも読み込むには `zest::desktop::apply_native_theme(&mut ctx, dark)` を使います。ボタンの明示的なスタイルは部品の既定値より優先されます。[Studio](demos.md#studio) でエディターを試し、2 種類の起動モードを比較できます。

`-NativeTheme` を付けて起動した [Android の日誌](android.md)ではシステムのモード変更に応じてパレットとシステムバーのアイコンが変わります。

<p align="center">
  <img src="../android-native-light.png" width="32%" alt="Android のライトテーマの日誌">
  <img src="../android-native-dark.png" width="32%" alt="Android をダークモードに変更した後の同じ日誌">
</p>

### macOS のコントロール

macOS の[設定例](demos.md#macos-の設定)はシステムのウィンドウ枠を使い、AppKit の色とフォントメトリクス、コントラストを上げる設定、視差効果を減らす設定を読みます。再びフォーカスを得ると変更を確認します。コントロールの描画、入力、フォーカス、アクセシビリティツリーは Zest が処理し、SwiftUI のビュー階層は不要です。

どの環境でもライト表示には `Theme::macos(false)`、ダーク表示には `Theme::macos(true)` を使えます。小型ボタン、行末のスイッチ、チェックボックス、ラジオボタン、スライダー、コンボボックス、テキスト欄を備えています。`theme.with_accent(Color::rgb(0x0069da))` でアクセントを変更すると選択、フォーカス、前景の色が一緒に更新されます。

```rust
use zest::prelude::*;

let mut ctx = Context::new();
ctx.theme = Theme::macos(false);
let mut query = TextBuffer::new("");
let mut size = 1;
let mut icons = true;
ctx.frame(FrameInput::new(420., 220.), |ui| {
    ui.add(TextEdit::search(&mut query).named("Search").placeholder("Search"));
    ui.segmented("Size", &mut size, &["Small", "Medium", "Large"]);
    ui.switch(&mut icons, "Show icons");
})?;
# Ok::<(), zest::widgets::UiError>(())
```

`TextEdit::search` は通常のエディターを使い、Enter で `submitted()` を通知します。`ui.segmented` は対応するインデックスが変わると `changed()` を通知します。セグメントにフォーカスがあるときは左右キー、Home、End で選択を変えられます。両ウィジェットはクラシックテーマでも使えます。

## ファイル形式

すべてのファイルに `"version": 1` が必要です。省略した値は `base` から継承されます。`light`（既定）、`dark`、`contrast` から選びます。バージョン 1 は 64 KiB までの UTF-8 ファイルに対応し、未知のフィールドや不正な値にはエラーを返します。

```rust
use zest::prelude::*;

let theme = Theme::from_json(r##"{
    "version": 1,
    "base": "dark",
    "colors": {
        "accent": "#74f0d4",
        "selection": "#369e8760",
        "on_accent": "#112921"
    },
    "components": {
        "button_background": "#305f53",
        "button_text": "#ffffff",
        "button_radius": 9,
        "button_padding": 12
    },
    "body": { "size": 15, "weight": 520 },
    "radius": 12,
    "transition_ms": 0
}"##)?;
assert_eq!(theme.colors.background, Theme::dark().colors.background);
assert_eq!(theme.colors.selection.0, [0x36, 0x9e, 0x87, 0x60]);
let export = theme.to_json()?;
assert_eq!(Theme::from_json(&export)?, theme);
# Ok::<(), zest::widgets::ThemeError>(())
```

| 項目 | 値 |
| --- | --- |
| `colors` | sRGB 文字列 `#RRGGBB` または `#RRGGBBAA`。アルファ値は末尾 |
| `body`, `heading`, `caption` | フォントの `size` は 1〜128 論理ピクセル、`weight` は 1〜1000 の整数 |
| `control_height` | 1〜512 論理ピクセル |
| `gap` と `radius` | 0〜512 論理ピクセル |
| `transition_ms` | 0〜60000 ミリ秒。0 でトランジションを無効化 |

色の項目は `background`、`surface`、`raised`、`text`、`muted`、`border`、`control`、`accent`、`on_accent`、`selection`、`focus`、`danger` です。任意の `components` は `button_background`、`button_text`、`label_text`、`heading_text` に 16 進色を受け取り、`button_radius` と `button_padding` は 0〜512 論理ピクセル、`editor_height` は 1〜512 論理ピクセルです。`control_style` に `"macos"` を指定すると独自の配色で macOS の形状と描画を使えます。既定は `"classic"` で、従来のファイルは `"classic"` を使います。フィールドを省略すると部品の標準スタイルになります。Rust 側の対応項目は `Theme::components` にあります。

アプリの倍率、レイアウト、代替フォントで選んだ文字サイズを確認します。

## 自動再読み込み

一度だけ読む場合は `Theme::read_json(path)` を使います。ファイルを監視するにはコンテキストと一緒に `ThemeWatcher` を保持します。ワーカースレッドを起動するのは監視機能だけです。起動時とその後 350 ミリ秒ごとに読み取り、内容が変わったときや読み取りエラー時にビューを起こします。フレームの境界で `poll` を呼び、最新の結果を反映します。どのホストでも使える例です。

```no_run
use zest::prelude::*;

let mut ctx = Context::new();
let mut source = ThemeWatcher::watch("theme.json", ctx.theme, ctx.repaint_signal())?;
# fn render(ctx: &mut Context, source: &mut ThemeWatcher) -> Result<(), UiError> {
if source.poll() {
    ctx.theme = source.theme();
}
ctx.frame(Size::new(640.0, 480.0), |ui| {
    if let Some(message) = source.error() {
        ui.caption(message);
    }
    ui.heading("Live preview");
})?;
# Ok(()) }
# render(&mut ctx, &mut source)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

解析失敗やファイル削除時にも最後の有効なテーマを保ちます。最初の読み取りが成功するまでは指定した代替テーマを使います。監視オブジェクトを破棄すると監視が止まります。[ギャラリーの実装](../../demos/gallery/src/theme.rs)ではビュー内でのポーリング時に `ui.set_theme` を使います。

## ビジュアル編集

`ThemeEditor::new(theme)` はメモリ上に下書きを作ります。エディターにはカラーピッカー、部品ごとの上書き、間隔、書体、遷移時間の設定があります。`show` メソッドは次のフレームでウィンドウを更新します。スクロール可能なパネルに配置し、フレーム間でエディターを保持します。

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut editor = ThemeEditor::new(ctx.theme);
ctx.frame(FrameInput::new(700., 600.), |ui| {
    ui.panel(Panel::column().height(540.).scroll(), |ui| editor.show(ui));
})?;
# Ok::<(), UiError>(())
```

`editor.save_as(path, ctx.repaint_signal())` は既存のファイルを上書きせずに新規作成します。`ThemeEditor::open(path, ctx.repaint_signal())` は既存ファイルを開きます。どちらも外部の変更を監視し、未編集の下書きは自動更新されます。双方に変更があるとローカルの下書きを保ち、競合を通知します。Studio では **Reload** でローカル編集を破棄し、**Save as** で別のコピーを保存できます。読み取りに失敗しても下書きは残ります。明示的な保存時だけディスクに書き込みます。
