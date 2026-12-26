# Zest、WebAssembly、WebGPU を使った Ink study

[Zest](README.md) · [ドキュメント](index.md) · [English](../../demos/webgpu/README.md) · [Русский](../ru/webgpu.md) · [简体中文](../zh-CN/webgpu.md) · [Español](../es/webgpu.md) · **日本語** · [Português (Brasil)](../pt-BR/webgpu.md)

[ビュー](../../demos/webgpu/src/lib.rs)は Zest のウィジェットで色選択、プレビュー、CSS 出力を実装します。[ブラウザーホスト](../../demos/webgpu/src/browser.rs)は WebGPU キャンバスに描画します。[ページ](../../demos/webgpu/main.js)はポインター、タッチ、キーボード、サイズ変更のイベントを転送し、編集中の欄を HTML の入力要素と同期してネイティブ編集を提供します。

![Ink study の 2 色刷りプレビューとインクの調整項目](../webgpu.png)

## リポジトリのルートからビルドする

ワークスペースのロックファイルに合わせて wasm-bindgen CLI のバージョンを選びます。Windows では次のコマンドを PowerShell で実行します。

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
.\demos\webgpu\build.ps1 -Release
python -m http.server 8000 --bind 127.0.0.1 --directory demos/webgpu
```

複数の CLI バージョンがある場合は `-Bindgen path\to\wasm-bindgen.exe` を指定します。他の環境では Cargo の標準出力先を使い、次を実行してください。

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo build --locked -p zest-browser --target wasm32-unknown-unknown --release
wasm-bindgen target/wasm32-unknown-unknown/release/zest_browser.wasm --target web --out-dir demos/webgpu/pkg
python3 -m http.server 8000 --bind 127.0.0.1 --directory demos/webgpu
```

WebGPU を有効にしたブラウザーで[ローカルアプリ](http://127.0.0.1:8000)を開きます。ブラウザーの配色に従うには[システムテーマ版](http://127.0.0.1:8000/?theme=system)を開きます。配色や強制カラーモードの変更に追従します。ネイティブの入力欄はシステム UI のフォント、キャンバスのラベルは Zest 同梱のフォントを使います。外観を切り替えてもインクと紙の色は保たれます。

配布時は HTML、JS、生成した `pkg` ディレクトリを HTTPS で配信し、WebAssembly の MIME タイプを設定します。この例には WebGPU が必要です。

## ブラウザーでの回帰テスト

ビルド後に Python 版 Playwright と付属の Chromium をインストールするか、`CHROMIUM` に既存の Chromium 実行ファイルを指定します。テストは一時的なローカルサーバーを起動し、編集時のプレビュー更新、出力 CSS、リセットを確認してから狭いタッチ画面をスクロールします。クリップボードへの書き込みはテストが捕捉します。

```sh
python -m pip install playwright
python -m playwright install chromium
python demos/webgpu/tests/browser.py
```
