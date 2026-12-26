# Zest のデモとキーボードショートカット

[Zest](README.md) · [ドキュメント](index.md) · [English](../demos.md) · [Русский](../ru/demos.md) · [简体中文](../zh-CN/demos.md) · [Español](../es/demos.md) · **日本語** · [Português (Brasil)](../pt-BR/demos.md)

**このページの内容** · [macOS の設定](#macos-の設定) · [Studio](#studio) · [2 つのウィンドウ間でのドッキング](#2-つのウィンドウ間でのドッキング) · [コンポーネントギャラリー](#コンポーネントギャラリー) · [レイヤーミキサー](#レイヤーミキサー) · [Material Lab](#material-lab) · [画面幅に対応するフィールドノート](#画面幅に対応するフィールドノート)

## macOS の設定

```sh
cargo run -p zest-gallery --example settings --locked
```

<p align="center">
  <a href="../settings-light.png"><img src="../settings-light.png" width="49%" alt="サイドバー、外観プレビュー、スイッチを備えたライト表示の Zest 設定画面"></a>
  <a href="../settings-dark.png"><img src="../settings-dark.png" width="49%" alt="同じコントロールをダーク表示にした Zest 設定画面"></a>
</p>

[設定例](../../demos/gallery/examples/settings.rs)はロシア語の環境設定ウィンドウを開きます。**⌘F** を押し、`шрифт` と入力して Enter でテキスト設定に移動します。サイドバーの上下キーまたは **⌘1** から **⌘5** でセクションを切り替えます。Windows と Linux では Ctrl を使います。**Предпросмотр** でプレビューを開きます。変更はウィンドウを閉じるまでその中だけで有効です。

macOS では **Авто** がシステムの外観に追従します。他のデスクトップでは[移植可能な macOS テーマ](themes.md#macos-のコントロール)で起動します。初期モードは `-- --dark` または `-- --light` で指定できます。`-- --page 3 --preview` でテキスト設定とプレビューダイアログを開きます。Retina 用の画像を保存するには `-- --scale 2 --capture settings.png` を追加します。

## Studio

```sh
cargo run -p zest-gallery --example studio --features studio --locked
```

<p align="center">
  <a href="../studio-source.png"><img src="../studio-source.png" width="49%" alt="Studio の Rust ソース、編集可能なプロパティ、ガラスパネルのプレビュー"></a>
  <a href="../studio-theme.png"><img src="../studio-theme.png" width="49%" alt="コントロールをリアルタイムで確認できるテーマエディター"></a>
</p>

[Studio](../../demos/gallery/examples/studio.rs) はシステムの外観に従います。macOS ではシステムのタイトルバーとウィンドウボタンを保ちます。クラシックモードではすべてのデスクトップ環境で独自のタイトルバーを使います。`-- --classic` で Zest 標準テーマ、`-- --source` でコードエディター、`-- --theme` でテーマエディターを開きます。**Editions** で印刷部数を編集すると棒グラフが変化します。フィルター横の矢印で列を移動し、**Source** で `Col` と入力して補完候補を選びます。色や不透明度を変えると、傾いたガラスパネルの背後のグラデーションが変化します。

**Show tray icon** はアイコンを隠すか終了するまでネイティブメニューを有効にします。`--tray` は起動時に有効にします。**Notify** はデスクトップに通知を依頼します。標準ウィンドウホストのデモでは **F12** で[インスペクター](devtools.md)を開けます。`--inspect` でオフスクリーン画像に階層も含めます。

両方の例を単独の Windows GUI 実行ファイルとしてビルドするには以下を実行します。

```sh
cargo build -p zest-gallery --release --locked --features studio,windows-gui --example studio --example dock_windows
```

Cargo の既定の出力先では実行ファイルは `target/release/examples` にあります。コンソール出力を残すには `windows-gui` を省略します。

ブラウザー用のビルドは [WebGPU デモ](webgpu.md)を参照してください。

## 2 つのウィンドウ間でのドッキング

```sh
cargo run -p zest-gallery --example dock_windows --locked
```

2 つのウィンドウを並べ、**Save layout** を選んで **Copy** を 2 番目のウィンドウにドラッグします。文章を編集して **Restore layout** を選ぶと、両方の配置が元に戻り、編集内容は残ります。[サンプル](../../demos/gallery/examples/dock_windows.rs)はセッション中、2 つの JSON スナップショットをメモリに保持します。復元には両ウィンドウが開いている必要があります。最後のタブを移すと元のウィンドウは閉じます。

## コンポーネントギャラリー

[階層メニュー](#階層メニュー) · [グラデーションエディター](#グラデーションエディター)

Rust 1.95 以降を使い、リポジトリのルートで対話型ギャラリーを開きます。

```sh
cargo run -p zest-gallery --locked
```

波形マーカーの移動、多言語メモの編集、キー付き 10 万行の移動、ベジェ曲線の調整、テクスチャのサンプリング、ダイアログの表示を試せます。**Canvas** では編集したタイミング曲線を順方向や逆方向に再生したり、ばねに切り替えたりできます。**Dialogs** では **Actions** を開くか、ワークスペース名を右クリックします。

**Source** は実行中の例の Rust ファイル、**Inspect** はコントロール、境界、フォーカス、前フレームの処理を表示します。サイドバーでライト、ダーク、高コントラストを選べます。Ctrl+K でコマンド検索、Ctrl+1〜Ctrl+9 と Ctrl+0 で最初の 10 ページ、Ctrl+M で **Menus**、Ctrl+Shift+I でページの検査を開きます。macOS では Command を使います。

Appearance の **Edit** または Ctrl+Shift+T でテーマをプレビューします。JSON をコピーしてプリセットを残すか、JSON ファイルをドロップして編集に追従させます。[テーマファイル](themes.md)を参照してください。

```sh
cargo run -p zest-gallery --locked -- --page text --theme dark
cargo run -p zest-gallery --locked -- --page canvas --width 420 --height 780
cargo run -p zest-gallery --locked -- --page map
cargo run -p zest-gallery --locked -- --page colors
cargo run -p zest-gallery --locked -- --commands
cargo run -p zest-gallery --locked -- --theme-file demos/gallery/themes/orchard.json
cargo run -p zest-gallery --locked -- --capture target/gallery.png --scale 1.5
cargo run -p zest-gallery --locked -- --smoke
cargo run -p zest-gallery --locked -- --window-smoke
```

`--capture` と `--smoke` はウィンドウを開かずに GPU を使います。`--window-smoke` ではネイティブウィンドウを 2 つ開き、個別に閉じる動作、ワーカーからの起床、再描画の予約を確認します。`--help` でバックエンドの選択肢を表示します。

Windows のエクスプローラーから 3 つのデモをコンソールなしで起動するには `windows-gui` を有効にします。端末に出力するには通常のビルドを使います。

```sh
cargo build --release --locked -p zest-gallery -p zest-workbench -p zest-adaptive --features windows-gui
```

[地図の例](../../demos/gallery/src/map.rs)では 1 つの `CanvasView` で 1,024 × 1,024 のグリッド内の表示ブロックを取得します。地図上か下のボタンで駅を選びます。ドラッグで移動し、Ctrl+ホイールまたはピンチで拡大縮小します。[文書座標とキャンバスのラベル](widgets.md#ドキュメント内の移動)を参照してください。

**Colors** で 5 つの色見本から一つ選びます。色のマーカーを動かすか 16 進値を入力して風景の色を変えます。**Copy CSS** でパレット全体を書き出せます。[カラーピッカーのガイド](widgets.md#色と独自のスライダー)と[パレットの例](../../demos/gallery/src/colors.rs)を参照してください。

![カラーピッカーと夕焼けのライブパレット](../colors.png)

### 階層メニュー

```sh
cargo run -p zest-gallery --locked -- --page menus
cargo run -p zest-gallery --locked -- --page menus --open-menu Design/Petals/Count --width 1500 --samples 4 --capture target/menus.png
```

![横メニューバーとサブメニューを開いた縦ツールメニュー](../menus.png)

**Menus**（Ctrl+M）で **Design → Petals → Count → 8 petals** を選びます。次に縦のツールから **Palette → Cool → Tide** を選ぶか、花模様を右クリックして **Details → Grid lines** を選びます。3 つのメニューが同じ図に作用します。**File → Copy recipe** で配色、花びらの枚数、先端の形をコピーします。

[ダークモードの縦メニュー](../menus-vertical.png)を[狭いレイアウト](../menus-touch.png)と比較できます。列が収まらないときは親の名前の横の矢印をタップして一つ戻ります。オフスクリーンプレビューの `--open-menu` には有効なメニュー項目をスラッシュ区切りで指定します。[ウィジェット API](widgets.md#入れ子のメニュー) と[サンプルコード](../../demos/gallery/src/menus.rs)を参照してください。

### グラデーションエディター

```sh
cargo run -p zest-gallery --locked -- --page gradients
```

![7 つの編集可能なカラーストップ、円錐グラデーション、選択中の色のピッカー](../gradients.png)

Ctrl+9 で **Gradients** を開きます。カラーストップをドラッグするか、選んでから移動先をタップします。Shift+クリックでその位置の色を挿入します。**Add** は最も広い間隔を分割します。**Linear**、**Radial**、**Conic** で同じ配色を比較します。**Layers** を切ると背景だけが見えます。

**Copy Rust** で現在の透明度と角度または半径を含む塗りをコピーします。先に 16 進色を最後まで入力してください。`use zest::prelude::*;` があるスコープに貼り付けます。[キー操作](widgets.md#グラデーションの編集)と[サンプルコード](../../demos/gallery/src/gradients.rs)を参照してください。

## レイヤーミキサー

```sh
cargo run -p zest-gallery --locked -- --page layers --samples 4
```

![山の夕焼け、2 隻の帆船、山を調整する 4 つのコントロール](../layers.png)

**Ctrl+0** で **Layers** を開きます。**Boats** を選び **Opacity** を下げると、帆、マスト、船体が一緒に薄くなります。**Saturation** をゼロにすると湖の色はそのままに船だけが灰色になります。**Scene** は他の 3 グループの変更を含めて風景全体を調整します。

トラックのクリック、つまみのドラッグ、矢印キーで調整できます。**Original** は設定を保ったまま効果を外し、**Reset** は初期設定に戻します。**Copy Rust** で [`ui.layer_panel`](widgets.md#レイヤーの効果) または [`painter.with_layer`](paths.md#独立レイヤー) に使えるレイヤー設定をコピーします。[この例](../../demos/gallery/src/layers.rs)ではすべての図形を Zest で描いています。

## Material Lab

macOS 15 の Intel Mac では 3D プレビューの起動前に [Metal の注意点](quickstart.md#intel-mac-での-metal)を確認してください。

```sh
cargo run -p zest-workbench --locked
```

![WESL のライブプレビュー、マテリアル表、インスペクターを備えた Material Lab](../workbench.png)

Ctrl+F で 10 万件のマテリアルを絞り込み、列を並べ替え、プレビューをドラッグして視点を回し、インスペクターで仕上げを編集します。Ctrl+Z でスライダーのドラッグ全体を元に戻せます。タブを別パネルに移したり、端にドラッグして分割したりできます。F6 で配置を復元し、Ctrl+K で全コマンドを表示します。ビューポートを右クリックするかフォーカスして Shift+F10 を押すと、カメラのリセット、ピンの切り替え、マテリアルの表示、定数のコピーができます。

プレビューはウィンドウの `wgpu` デバイスで [WESL マテリアル](../../demos/workbench/src/shaders)をテクスチャに描画し、UI から直接サンプリングします。[Workbench のソース](../../demos/workbench/src)では入力が変わったときだけ更新する方法も示しています。

Workbench の `--window-smoke` は復旧も検証します。表示後に自身の wgpu デバイスを破棄し、新しいレンダラーが同じビューポートを描き、テキストアトラスを再作成し、古い画像 ID を拒否することを確認します。

```sh
cargo run -p zest-workbench --locked -- --capture target/workbench.png
cargo run -p zest-workbench --locked -- --menu --capture target/menu.png
cargo run -p zest-workbench --locked -- --smoke
cargo run -p zest-workbench --locked -- --window-smoke
```

## 画面幅に対応するフィールドノート

```sh
cargo run -p zest-adaptive --locked
cargo run -p zest-adaptive --locked -- --width 390 --height 844 --detail
cargo run -p zest-adaptive --locked -- --width 360 --height 720 --edit
```

![スクロールできる記事一覧とイラスト付きのメモがあるフィールドノート](../adaptive.png)

このロシア語の例では幅 780 論理ピクセル以上で 2 ペインになります。狭い画面では記事をタップして読み、**Назад**（戻る）または Esc で戻ります。サイズ変更時もスクロール位置と未保存の編集は残ります。Ctrl+F で検索にフォーカスし、Ctrl+N で下書きを作り、Ctrl+S でセッション中保存します。**Копировать** でメモをクリップボードにコピーします。データはメモリ上に保持します。[風景画](../../demos/adaptive/src/art.rs)にはパス、グラデーション、4× MSAA を使っています。[テスト](../../demos/adaptive/src/tests.rs)ではウィンドウなしでタッチとキー操作を確認します。

[Android デモ](android.md)では共通の Rust ビューとネイティブの Vulkan サーフェスを使います。Android ホストはシステムの余白、ソフトキーボード、クリップボード、再開時のサーフェス再作成を処理します。Android SDK、NDK、`cargo-apk` をインストールし、`cargo apk build -p zest-android --lib` で ARM64 と x86_64 の両方をパッケージ化します。

[実験的な iOS ホスト](ios.md)は UIKit、Metal と共通の `zest-adaptive` エントリーポイントを使います。macOS でシミュレーターのターゲットを追加し、`bash demos/adaptive/ios/build-simulator.sh` を実行します。iOS コードはクロスコンパイル済みです。Apple 実機での動作確認はまだ必要です。
