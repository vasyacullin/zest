# Zest の公開

[Zest](README.md) · [ドキュメント](index.md) · [English](../publishing.md) · [Русский](../ru/publishing.md) · [简体中文](../zh-CN/publishing.md) · [Español](../es/publishing.md) · **日本語** · [Português (Brasil)](../pt-BR/publishing.md)

リポジトリ内では Zest は内部クレートとデモに分かれています。アプリは `zest-ui` をインストールし `zest` としてインポートします。`widgets` を有効にすると対応する手続き型マクロ `zest-ui-derive` が加わります。両パッケージはワークスペースのバージョンを使います。

## リリースの準備

ワークスペースのバージョン、ロックファイル、[README](README.md)、[リファレンス](reference.md)、[クイックスタート](quickstart.md)のインストール例を更新します。[ドキュメント一覧](index.md)から各翻訳を確認します。英語版 README の見出し `Run a demo`、`Build an app`、`Platform examples` はこの順に保ちます。エクスポートスクリプトはこれを使って crates.io ではインストールを先に表示します。`python3 -B benchmarks/test_report.py` を実行し、例をテストしてコミットします。

Python 3.11 以降、Git、rustfmt、`cargo publish --workspace` に対応する新しい安定版 Cargo を使います。リポジトリ外の新しいディレクトリを指定します。[エクスポートスクリプト](../../tools/prepare_release.py)は指定した Git コミットからライブラリのモジュールをまとめ、テスト、文書、シェーダー、各環境用ファイル、フォント、ライセンスをコピーします。組み込みシェーダーを一度コンパイルするため、アプリでは独自マテリアルに限り WESL コンパイラーが必要です。作業コピーは変わりません。

```sh
python tools/prepare_release.py ../zest-export --rev HEAD
cd ../zest-export
cargo test --workspace --all-features --locked
cargo check -p zest-ui --no-default-features --locked
cargo check -p zest-ui --features desktop --locked
cargo publish --registry crates-io --workspace --all-features --locked --dry-run
```

検証に失敗したらソースかスクリプトを修正し、コミットして新しい場所に再度エクスポートします。公開前にテスト済みのコミットを GitHub にプッシュしてください。README とドキュメントはそのリビジョンにリンクします。

## 両パッケージの公開

検証したエクスポート先で、両クレートを公開できる認証情報を使って Cargo を実行します。

```sh
cargo publish --registry crates-io --workspace --all-features --locked
```

[zest-ui](https://crates.io/crates/zest-ui) と [zest-ui-derive](https://crates.io/crates/zest-ui-derive) のバージョンを確認します。別のアプリでレジストリから依存関係を取得し、[README の例](README.md#アプリを作る)をビルドして [Inspect の導出](extras.md#データの検査とコード編集)を試します。
