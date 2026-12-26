# 実験的な Zest iOS ホストのビルド

[Zest](README.md) · [ドキュメント](index.md) · [English](../ios.md) · [Русский](../ru/ios.md) · [简体中文](../zh-CN/ios.md) · [Español](../es/ios.md) · **日本語** · [Português (Brasil)](../pt-BR/ios.md)

[フィールドノート](../../demos/adaptive/src/main.rs)は iOS でも共通の Rust ビューを使います。ライブラリとデモは 64 ビット iPhone と Apple Silicon シミュレーター向けのクロスコンパイルを確認済みです。Xcode SDK での最終リンクと UIKit、Metal の動作確認には Mac が必要です。実機での実行と App Store 配布用ビルドは未検証です。

## シミュレーター向けビルド

macOS で開発者ディレクトリに Xcode を指定し、新しい iOS シミュレーターランタイムを用意します。Apple Silicon ではリポジトリのルートで次のコマンドを実行します。

```sh
rustup target add aarch64-apple-ios-sim
bash demos/adaptive/ios/build-simulator.sh
```

Intel Mac ではターゲットとアプリのパスの両方に `x86_64-apple-ios` を使います。[Rust の iOS ターゲットガイド](https://doc.rust-lang.org/rustc/platform-support/apple-ios.html)も参照してください。[スクリプト](../../demos/adaptive/ios/build-simulator.sh)はデバッグ用バイナリをビルドし、[バンドル設定](../../demos/adaptive/ios/Info.plist)をコピーしてローカルのシミュレーター用アプリにアドホック署名し、出力先を表示します。対象のシミュレーターを起動後、`xcrun simctl list devices booted` で UDID を調べ、`SIMULATOR_UDID` を実際の値に置き換えます。

```sh
xcrun simctl install SIMULATOR_UDID target/aarch64-apple-ios-sim/debug/ZestJournal.app
xcrun simctl launch SIMULATOR_UDID org.zestui.journal
```

`rustup target add aarch64-apple-ios` で Rust ターゲットを追加した後、`cargo check -p zest-adaptive --target aarch64-apple-ios --locked` で実機向けのコンパイルを確認します。実機ビルドにはプロビジョニングと署名 ID も必要です。サンプルの対象は iOS 15 以降です。

## 実機での確認項目

`zest` の `ios` 機能を有効にします。メインスレッドで `WindowOptions`、`Context`、ビューを `zest::ios::run` に渡します。ホストはアプリ用ウィンドウを一つ使い、winit のライフサイクルに従います。

- 縦向きと横向きで四辺を確認します。Metal の描画領域はウィンドウ全体です。`ui.viewport()` はシステムの余白と、[UIKit のキーボードレイアウトガイド](https://developer.apple.com/documentation/uikit/uiview/keyboardlayoutguide)で測定した固定キーボードを除きます。
- 下書きに入力して画面を回転させ、バックグラウンドから復帰します。カーソル、表示中の欄、保存ボタンを確認します。フォーカス中は欄の論理領域に UIKit の `UITextView` が重なります。単語の選択、選択ハンドルの移動、ネイティブ編集メニューを試します。BMP 外の文字も入力し、UTF-16 と Rust のバイトオフセットの変換を確認します。
- アプリの実行中に VoiceOver をオン、オフにします。ホストは表示中の Zest ノードを名前、値、有効状態を持つ UIKit のラベルやコントロールに対応付けます。スワイプで要素を移動し、メモを開き、モーダル内にフォーカスが留まることを確認します。エディター自体が UIKit のアクセシビリティ要素です。選択と VoiceOver はクロスコンパイル済みで、実機テストが必要です。
- 編集中に[メモリ警告](widgets.md#メモリ不足への対応)をシミュレートし、入力を続けて下書きと挿入位置が保たれることを確認します。
- キリル文字のメモで **Копировать**（コピー）を試します。[ペーストボード](https://developer.apple.com/documentation/uikit/uipasteboard/setdata%28_%3Aforpasteboardtype%3A%29)は UTF-8 のプレーンテキストを使います。日誌の変更はプロセスのメモリ内に保持され、再起動すると消えます。
