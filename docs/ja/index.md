# Rust 開発者向け Zest UI ドキュメント

[Zest](README.md) · [English](../index.md) · [Русский](../ru/index.md) · [简体中文](../zh-CN/index.md) · [Español](../es/index.md) · **日本語** · [Português (Brasil)](../pt-BR/index.md)

デスクトップアプリを作る、既存の wgpu レンダラーに UI を加える、ウィンドウなしでビューをテストする、といった手順を紹介します。対象は Zest 0.3.0 と Rust 1.95 以降です。[`zest-ui`](https://crates.io/crates/zest-ui) をインストールし、`zest` としてインポートします。

## はじめに

| 目的 | 最初に読む | 次に試す |
| --- | --- | --- |
| 動くアプリを見たい | [Gallery、Studio、Material Lab](demos.md) | [ブラウザーデモを実行](webgpu.md) |
| 最初のウィンドウを作りたい | [カウンター](README.md#アプリを作る) | [フォームとヘッドレステスト](quickstart.md#ウィンドウを作る) |
| Rust の GUI ライブラリを選びたい | [Zest が向く用途](choosing-zest.md) | [CPU 比較と生データ](benchmarks.md) |
| 更新や依存関係の削減をしたい | [インストールと移行](reference.md#アプリを作成する) | [Cargo の機能一覧](reference.md#機能の選択) |

## UI の作成とデバッグ

- [ウィジェットとレイアウト](widgets.md)で安定したキー、フォーカス、キーボード、タッチ、メニュー、Flexbox、Grid、仮想リストを扱います。
- [エディター部品](extras.md)でコマンド、元に戻す操作、データグリッド、コード補完、ウィンドウ間のドッキングを扱います。
- [テーマ](themes.md)でシステムの外観、JSON ファイル、自動再読み込み、ビジュアル編集を解説します。
- [ベクター描画](paths.md)でベジェパス、グラデーション、独立レイヤー、クリッピングを扱います。
- [インスペクターと再生](devtools.md)ではウィジェットの選択、テクスチャアトラスの確認、入力記録の再生を解説します。
- [アクセシビリティ](accessibility.md)で AccessKit、TalkBack、VoiceOver を扱います。配布前に[フォントの対応文字とライセンス](fonts.md)を確認してください。
- [パフォーマンス](performance.md)ではフレーム時間、テキストキャッシュ、スクロール、GPU 処理の測定方法を紹介します。

## ホストへの組み込み

- [デスクトップのウィンドウ](widgets.md#複数のウィンドウ) · [メニュー、トレイ、通知](widgets.md#ウィンドウの外観とデスクトップサービス) · [ヘッドレステスト](widgets.md#ウィンドウなしでアプリを操作する)
- [wgpu への組み込み](widgets.md#wgpu-アプリへの組み込み) · [カスタム WESL マテリアル](devtools.md#wesl-マテリアル) · [組み込み用メニュー API](reference.md#メニュー-api-の選び方)
- [Android](android.md) · [iOS（実験的）](ios.md) · [WebAssembly と WebGPU](webgpu.md)

## API の確認と開発への参加

- [技術リファレンス](reference.md) · [docs.rs の Rust API](https://docs.rs/zest-ui/latest/zest/) · [ソースコード](../../src/lib.rs)
- [開発チェックリスト](checklist.md) · [検証](reference.md#その他のサンプルと検証) · [クレートの公開](publishing.md) · [ライセンス](../../LICENSE)

各ガイドの上部で言語を選ぶと同じページの翻訳が開きます。コードから探せるように、Rust の識別子とデモのラベルは原文のままです。
