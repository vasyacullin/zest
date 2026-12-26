# Zest、GPUI、gpui-fast、dear-imgui-rs の CPU フレーム時間の比較

[Zest](README.md) · [ドキュメント](index.md) · [English](../../benchmarks/README.md) · [Русский](../ru/benchmarks.md) · [简体中文](../zh-CN/benchmarks.md) · [Español](../es/benchmarks.md) · **日本語** · [Português (Brasil)](../pt-BR/benchmarks.md)

**このページの内容** · [公開した表の再現](#公開した表の再現) · [実行方法](#実行方法) · [各ケースの処理内容](#各ケースの処理内容) · [測定方法と結果の読み方](#測定方法と結果の読み方)

4 つのリリースバイナリは同じ[シーン生成器](../../benchmarks/src/lib.rs)を使います。比較用の [Cargo ワークスペース](../../benchmarks/Cargo.toml)とロックファイルは独立しているため、Zest の導入時にベンチマーク用の依存関係は増えません。GPUI と gpui-fast は[同じアダプター](../../benchmarks/src/gpui.rs)を別々のクレートに対してビルドします。

## 公開した表の再現

[Windows の結果](README.md#cpu-フレーム時間のベンチマーク)にはリポジトリの[生データ](../../benchmarks/windows-x64.csv)を使っています。表の再計算や README との照合には Python だけで十分です。

```sh
python benchmarks/run.py --report benchmarks/windows-x64.csv
python -B benchmarks/test_report.py
```

## 実行方法

リポジトリのルートから新しい安定版 Rust、Python 3.11 以降、C++ コンパイラーを使います。Dear ImGui のバインディングはネイティブライブラリをソースからビルドします。Windows では MSVC を使います。ベンチマークの依存先が Zest 本体より新しい Rust を要求する場合があります。

```sh
cargo build --manifest-path benchmarks/Cargo.toml --workspace --release --locked
cargo test --manifest-path benchmarks/Cargo.toml -p frame-bench --locked
python benchmarks/run.py --smoke
python -m pip install psutil
python benchmarks/run.py --cpu 10 --above-normal --output local.csv
python benchmarks/run.py --report local.csv
```

Cargo の出力先を変更している場合はスモークテストと測定コマンドに `--bin-dir <target>/release` を渡します。

Windows の測定には上記のオプションを使いました。`--cpu 10` は 10 コア 20 スレッドの i7-6950X で、ランナーと 4 プログラムをゼロ始まりの論理プロセッサ 10 に固定します。`--above-normal` はベンチマークの各バイナリだけを Windows の Above Normal 優先度で起動します。テスト中は別のビルドも動作していました。固定するとコア間移動は減りますが、同じ物理コア、キャッシュ、メモリの競合は残ります。小さな差は実行ごとに変動します。

空いているプロセッサを選ぶか、通常のスケジューリングなら `--cpu` を省略します。他の OS では `--above-normal` を外します。並行ビルドを除いて測るには `python benchmarks/run.py --quiet --output idle.csv` を使います。100 ミリ秒ごとにコンパイル、ビルド、リンクのプロセスを調べ、重なった試行を除外します。短いプロセスを見逃すことがあります。上限の 1 時間は `--timeout` で秒単位で変更できます。psutil が必要なのは `--cpu` と `--quiet` だけです。他のプロセスは変更しません。

## 各ケースの処理内容

各シーンは倍率 1 で 800 × 600 論理ピクセルです。セルはすべて不透明でポインターは静止しています。ラベル、アイコン、トランジション、影はありません。

| ケース | 1 フレームの処理 |
| --- | --- |
| `canvas-1200` | 20 × 20 ピクセルの正方形を 40 × 30 個描き、すべての色を変更。 |
| `canvas-4800` | 10 × 10 ピクセルの正方形を 80 × 60 個描き、すべての色を変更。 |
| `buttons-240` | 40 × 50 ピクセルのクリック可能な色見本を 1 行 20 個で 12 行配置。キーを保って全色を変更。 |
| `reflow-240` | キーを保ち、列幅 32 ピクセルと 48 ピクセルを入れ替え、全色を変更。 |
| `scroll-240` | 12 行分の表示範囲を 1 行進めます。220 セルのキーと色を保ち、20 個削除して 20 個追加します。生成器は可視範囲だけを渡します。 |

描画テスト 2 種は単一のキャンバスまたは描画リストを使います。クリックできるセルには [Zest](../../benchmarks/src/zest.rs) はボタンの意味を持つキー付き領域、GPUI はキーとクリックハンドラーを持つ div の Flex 行、[dear-imgui-rs](../../benchmarks/src/imgui.rs) は標準のカーソル配置、数値 ID、塗りつぶし矩形付きの不可視ボタンを使います。入力がない状態での入力登録を測り、クリック処理、ホイール処理、リスト仮想化は測りません。

テストでは予熱中の 2 フレームと測定後の別の 1 フレームで、矩形の個数、形状、色を生成器と照合します。Zest の描画リスト、GPUI が描いた四角形、Dear ImGui の頂点とインデックス数を調べます。`--smoke` は全フレームを検証し、計測データを保存しません。

## 測定方法と結果の読み方

CPU アダプター呼び出し全体の実経過時間を測ります。アプリのコード、レイアウト、描画、呼び出し内のフレーム終了処理まで含みます。起動、ウィンドウ作成、検証、出力は計測外です。

- Zest は `Context::frame` を呼び、返されたスナップショットを破棄します。
- 両 GPUI ビルドは `test-support`、テストウィンドウ、`Window::refresh`、`Window::draw` と必要なアリーナの解放処理を使います。検証用の `painted_quads()` は計測外で読みます。
- Dear ImGui は事前にフォントアトラスを初期化して `Context::frame` と `render_legacy` を呼びます。出力にはすでに頂点とインデックスが含まれます。

各処理の内部コストは異なります。Zest はデータを所有する描画リストを作り、セマンティックツリーを維持します。GPUI はシーンを保持し、Dear ImGui は三角形データを作ります。テストウィンドウは仮のフォントシステムを使うため、全バックエンドでテキストを除外しています。GPU 処理、画面表示、入力遅延、アイドル時の再描画方針は比較対象外です。文字とスクロールについては [Zest のフレームベンチマーク](performance.md)を参照してください。

各バイナリで 5 ケースを順番に実行します。各ケースで 80 フレームを予熱し、500 フレームを測ります。全 8 ラウンドで各バイナリが各順番に 2 回ずつ現れ、隣接する順序付きの組の出現回数も等しくなります。CSV には全フレームの時間をナノ秒単位で順に記録し、試行ごとに最近順位法による p50、p95、p99 を保存します。順位、順序、サンプル数を照合してから、8 回の p50 と p95 それぞれの中央値をマイクロ秒で出力します。値が小さいほど、このマシンでその作業にかかった CPU 時間が短いことを示します。
