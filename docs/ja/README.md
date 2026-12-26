# Zest 🍋 デスクトップ、モバイル、WebGPU 向けの Rust GUI ライブラリ

[English](../../README.md) · [Русский](../ru/README.md) · [简体中文](../zh-CN/README.md) · [Español](../es/README.md) · **日本語** · [Português (Brasil)](../pt-BR/README.md)

**Zest**（crates.io での名前は `zest-ui`）は、Rust の即時モードのウィジェット、保持型レイアウト、[wgpu レンダラー](../../crates/zest-gpu)を組み合わせています。クロージャでビューを記述し、アプリのデータは Rust 側で管理します。フォーカス、スクロール位置、レイアウトはフレームをまたいで Zest が保持します。

[クイックスタート](quickstart.md) · [ドキュメント](index.md) · [crates.io](https://crates.io/crates/zest-ui) · [docs.rs の API](https://docs.rs/zest-ui/latest/zest/) · [Zest の選び方](choosing-zest.md)

<p align="center">
  <a href="../gallery.png"><img src="../gallery.png" width="49%" alt="インタラクティブな波形と操作パネルを表示する Zest Gallery"></a>
  <a href="../workbench.png"><img src="../workbench.png" width="49%" alt="3D プレビュー、表、インスペクターを備えた Material Lab"></a>
  <br>
  <a href="../studio-theme.png"><img src="../studio-theme.png" width="49%" alt="コントロールをプレビューできる Studio のテーマエディター"></a>
  <a href="../adaptive.png"><img src="../adaptive.png" width="49%" alt="メモの一覧とイラスト付きの記事を表示するフィールドノート"></a>
</p>

## Zest で何を作れるか

- **パネルをドッキングできるエディター。** [編集可能な表、元に戻す操作、ドッキング](extras.md)を[リアルタイムの 3D ビュー](demos.md#material-lab)と組み合わせます。F12 でウィジェットを調べたり、[入力を記録して再生](devtools.md#操作の記録)したりできます。
- **wgpu アプリに重ねる UI。** 既存のデバイスとキューを再利用して[アプリのレンダーパスで UI を描画](widgets.md#wgpu-アプリへの組み込み)できます。[WESL シェーダー](devtools.md#wesl-マテリアル)で独自のマテリアルを作成できます。
- **CI でテストできるフォーム。** 同じビューで[ウィンドウや GPU を使わずに入力、クリック、結果の確認](quickstart.md#ウィンドウなしでフォームをテストする)ができます。

## デモを実行する

**Rust 1.95 以降**をインストールします。Zest をクローンし、リポジトリのルートでギャラリーを起動します。

```sh
git clone https://github.com/vasyacullin/zest.git
cd zest
cargo run -p zest-gallery --locked
```

**Gradients** でカラーストップを移動して **Copy Rust** を選び、生成したコードを[グラデーションパネル](quickstart.md#グラデーション)に貼り付けます。**Source** でページのコードを確認できます。Intel Mac で Metal のコンパイルに失敗した場合は [macOS の注意点](quickstart.md#intel-mac-での-metal)をご覧ください。

| コマンド | 試すこと |
| --- | --- |
| `cargo run -p zest-gallery --locked -- --page menus` | キーボードやタッチで[階層メニュー](demos.md#階層メニュー)を操作します。 |
| `cargo run -p zest-gallery --locked -- --page gradients` | 線形、放射状、円錐の各グラデーションを[編集して書き出します](demos.md#グラデーションエディター)。 |
| `cargo run -p zest-gallery --locked -- --page layers` | ベクター風景画の[重なる図形をまとめてフェード](demos.md#レイヤーミキサー)させます。 |
| `cargo run -p zest-gallery --example studio --features studio --locked` | [Studio](demos.md#studio) でコード補完とテーマのプレビューを試します。 |
| `cargo run -p zest-gallery --example dock_windows --locked` | [ウィンドウ間でタブを移動](demos.md#2-つのウィンドウ間でのドッキング)してレイアウトを復元します。 |
| `cargo run -p zest-workbench --locked` | 10 万件のマテリアルを検索し、3D プレビューを見ながら編集します。 |
| `cargo run -p zest-adaptive --locked` | 日誌の幅を変えてデスクトップと[スマートフォン](../android.png)のレイアウトを切り替えます。 |

## アプリを作る

リポジトリの外で `cargo new hello-zest`、続いて `cd hello-zest` を実行します。`Cargo.toml` の既存の `[dependencies]` に依存関係を追加します。パッケージ名は `zest-ui`、インポート名は `zest` です。

```toml
zest = { package = "zest-ui", version = "0.3.0", features = ["desktop"] }
```

`src/main.rs` をこのカウンターのコードで置き換え、`cargo run` を実行します。

```rust
use zest::prelude::*;

fn main() -> zest::desktop::Result {
    let mut count = 0;
    let window = WindowOptions::new("Counter").with_native_theme(true);
    run_with(window, Context::new(), move |ui| {
        if ui.button("Add one").clicked() {
            count += 1;
        }
        ui.label(format!("Count {count}"));
    })
}
```

**Add one** を押すと **Count 1** と表示されます。独自の[テーマ](themes.md#プラットフォームの外観)を保つ場合は `.with_native_theme(true)` を省きます。Zest は利用できる場合にシステムの色、フォント、寸法を使ってコントロールを描画します。

`desktop` 機能には `widgets` が含まれ、prelude から [`#[derive(Inspect)]`](extras.md#データの検査とコード編集) も再エクスポートされます。[ローカルビルド](reference.md#アプリを作成する)、[Cargo の機能一覧](reference.md#機能の選択)、[0.2](reference.md#02-からの移行) または [0.1](reference.md#01-からの移行) からの移行手順をご覧ください。

## プラットフォーム別の例

| プラットフォーム | 試すこと |
| --- | --- |
| [Windows、macOS、Linux](demos.md#studio) | Studio に `-- --theme` を付けるとテーマエディターが開き、`-- --classic` を付けると Zest の標準テーマで起動します。 |
| [Android](android.md#ネイティブエディターと-talkback) | ネイティブのテキスト選択と TalkBack に対応した日誌をビルドします。`-NativeTheme` でシステムの色とフォント倍率を使えます。 |
| [WebAssembly と WebGPU](webgpu.md) | [Ink study](../webgpu.png) で色を混ぜて CSS を出力します。`?theme=system` でブラウザーの配色に追従します。 |
| [iOS（実験的）](ios.md) | macOS でシミュレーター用にビルドします。テキスト選択と VoiceOver は実機での検証が必要です。 |

## CPU フレーム時間のベンチマーク

下の 2 つのキャンバス描画では、Zest のフレーム準備にかかる CPU 時間の中央値は GPUI と gpui-fast を下回りました。ボタンの結果は処理内容によって変わります。全 5 シーンで p50 が最も低かったのは dear-imgui-rs です。[ライブラリの比較方法](choosing-zest.md#gpuigpui-fastdear-imgui-rs-と比較するとどうか)もご覧ください。

最初の 2 シーンでは格子を描画し、残りの 3 シーンではクリック可能な色見本を 240 個配置します。各セルは CPU で 1 フレームを準備する時間の **p50 / p95（マイクロ秒）** です。小さいほど高速です。

| CPU 時間、µs（p50 / p95） | Zest | GPUI | gpui-fast | dear-imgui-rs |
| --- | ---: | ---: | ---: | ---: |
| キャンバス、矩形 1,200 個 | 240.4 / 270.1 | 861.2 / 909.3 | 499.4 / 529.7 | 115.4 / 127.2 |
| キャンバス、矩形 4,800 個 | 516.4 / 935.4 | 3752.5 / 3901.3 | 2034.2 / 2138.2 | 429.1 / 468.9 |
| ボタン 240 個、色を変更 | 1662.2 / 1934.4 | 1755.3 / 1906.3 | 1584.6 / 1704.6 | 147.0 / 160.9 |
| ボタン 240 個、幅を変更 | 2228.4 / 2553.8 | 2244.9 / 2400.7 | 2144.2 / 2276.2 | 146.2 / 159.8 |
| ボタン 240 個、1 行スクロール | 1883.0 / 2201.1 | 1814.1 / 1923.8 | 1692.3 / 1813.6 | 147.6 / 159.5 |

Rust 1.100.1（x64 MSVC）で Zest 0.3.0、GPUI 0.3.0、gpui-fast 0.1.24、dear-imgui-rs 0.24.0 をリリースビルドし、Intel Core i7-6950X、Windows 11 Pro（ビルド 26220、高パフォーマンス）で実行しました。各シーンは 800 × 600 ピクセル、倍率 100% です。毎回 80 フレームの予熱後に 500 フレームを測定し、各パーセンタイルについて 8 回の中央値を示しています。

**マシンの負荷が結果に影響します。** 別のビルドが進行する中、同じ論理プロセッサ（CPU 10、優先度 Above Normal）で 4 つのプログラムを順番に実行しました。平均 CPU 使用率は 100% でした。小さな差の解釈には注意が必要です。

各アダプターは矩形の位置、サイズ、色が同じことを確認します。CPU の出力は描画リストから三角形データまで異なります。テキスト処理、GPU 描画、画面への表示は計測外で、FPS は予測できません。

[測定方法とコマンド](benchmarks.md) · [8 万フレームの測定値](../../benchmarks/windows-x64.csv) · [テキストと入力を含む Zest の計測](performance.md#ウィジェットのフレーム処理)

## ガイド

- [目的別ガイド](index.md) · [ウィジェット](widgets.md) · [デモとショートカット](demos.md) · [インスペクターと再生](devtools.md)
- [テーマ](themes.md) · [ベクター描画](paths.md) · [エディター用ツール](extras.md) · [アクセシビリティ](accessibility.md)
- [埋め込みウィンドウ](../../crates/zest-immediate) · [Web DOM アダプター](../../crates/zest-web) · [開発チェックリスト](checklist.md)

## デモを共有する

ウィンドウを開かずにグラデーションエディターの PNG を保存します。[ギャラリーのキャプチャコマンド](demos.md#コンポーネントギャラリー)にはテーマファイルも指定できます。画像に Rust のコードまたは JSON のプリセットと再現コマンドを添えて共有できます。[不具合の報告](https://github.com/vasyacullin/zest/issues/new)には OS、GPU、Zest のバージョン、最小の再現例を含めてください。

```sh
cargo run -p zest-gallery --locked -- --page gradients --scale 2 --capture target/gradients.png
```

[Apache-2.0](../../LICENSE) · [フォントのライセンス](fonts.md)
