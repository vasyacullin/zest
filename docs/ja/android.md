# Android で Zest を実行する

[Zest](README.md) · [ドキュメント](index.md) · [English](../android.md) · [Русский](../ru/android.md) · [简体中文](../zh-CN/android.md) · [Español](../es/android.md) · **日本語** · [Português (Brasil)](../pt-BR/android.md)

**このページの内容** · [サンプルのビルド](#サンプルのビルド) · [ホストの再利用](#ホストの再利用) · [エミュレーターで検証を再現する](#エミュレーターで検証を再現する)

[Android のエントリーポイント](../../demos/android/src/lib.rs)はデスクトップデモと同じ[日誌](../../demos/adaptive/src/app.rs)を起動します。メモはメモリ上に保持するのでネットワークやストレージの権限は不要です。

<img src="../android.png" width="300" alt="検索、フィルター、メモ、新規作成ボタンを備えた Android 15 上のイラスト付き日誌">

## サンプルのビルド

Rust 1.95 以降、JDK、Android SDK Platform 35、Build Tools 35、platform-tools、Android NDK を用意します。`ANDROID_HOME` に SDK フォルダー、`ANDROID_NDK_ROOT` に使用する NDK ディレクトリを指定し、`adb` を `PATH` に追加します。ワークスペースのルートでネイティブのテキスト・アクセシビリティ連携版または標準 NativeActivity 版をビルドできます。

### ネイティブエディターと TalkBack

Windows では `JAVA_HOME` に JDK ディレクトリを指定します。[デバッグ用パッケージ作成スクリプト](../../demos/android/build-native.ps1)は `cargo-ndk`、SDK Build Tools 35.0.0、ローカルのデバッグ署名鍵を使います。`adb devices` でエミュレーターを選び、例のシリアル番号を置き換えます。

```powershell
rustup target add x86_64-linux-android aarch64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
.\demos\android\build-native.ps1 -Abi x86_64
# Add -NativeTheme to follow Android colors and type scale.
# Select -Abi arm64-v8a for an ARM64 build.
adb -s emulator-5554 install -r target/android-native/x86_64/zest-journal.apk
adb -s emulator-5554 shell am start -n org.zestui.journal/org.zestui.ZestActivity
```

スマートフォンでは `-Abi arm64-v8a` を選び、表示された APK のパスを使います。2 種類のパッケージはアプリ ID が同じでデバッグ鍵が異なります。未導入のテスト端末を使うか、同じ鍵で両方に署名します。

独自のビルドでは [ZestActivity.java](../../crates/zest-platform/android/org/zestui/ZestActivity.java) を Android アプリに追加し、[マニフェスト](../../demos/android/AndroidManifest.xml)に従って `org.zestui.ZestActivity` を登録します。コード縮小時もクラス名と `zestPublish`、`zestPoll`、`zestSystemBars` メソッドを保持します。ネイティブライブラリ名は `cdylib` ターゲットに合わせます。外観変更が現在の Activity に届くよう、`android:configChanges` に `uiMode` と `fontScale` を残します。ネイティブテーマはエディターを再作成せず両方の値を Android リソースから読みます。

フォーカス中の欄は実際の `EditText` を使います。IME が変換範囲、選択ハンドル、拡大表示、システム編集メニューを管理します。Zest のバッファーを更新する前に UTF-16 オフセットを検証し、UTF-8 のバイト位置に変換します。アダプターは表示中のセマンティックノードを TalkBack 用の Android ビューに対応付けます。独自コントロールには名前と意味上の値を付けます。モーダルは公開ツリーを制限します。操作は対象の識別情報を持つため、遅れた操作が同じキーの新しい要素を編集することはありません。

手動確認では検索欄にソフトキーボードで単語を入力し、長押しで選択してカットとペーストを行います。一覧が更新されることを確認します。`-NativeTheme` を使い、検索欄に入力し、システムの文字を大きくし、ダークモードにしてキーボードを表示したままエミュレーターを回転します。入力を続けてから元の設定に戻します。欄のフォーカスと内容が保たれ、詳細ペインの外観が両方向で追従することを確認します。

TalkBack を有効にしてフィルターボタンをたどり、一つ選択して一覧を再確認します。`adb shell uiautomator dump` で音声出力とは別にネイティブノードを検査できます。

[インストルメンテーションテスト](../../demos/android/tests/TestJournal.java)の前にネイティブ版デバッグ APK をインストールします。以下のコマンドは使い捨てのエミュレーターで新しい日誌プロセスを起動します。スクロール、フィルター操作、ネイティブテキスト編集、絵文字を含む UTF-16 選択範囲を検証します。TalkBack の実行中も使えます。

```powershell
.\demos\android\build-native.ps1 -TestOnly
adb -s emulator-5554 install -r target/android-native/tests/zest-test.apk
adb -s emulator-5554 shell am instrument -w -r org.zestui.journal.test/org.zestui.TestJournal
```

成功すると `PASS` と `INSTRUMENTATION_CODE: -1` が表示されます。

### 標準の NativeActivity

Rust だけの小さなホストには [cargo-apk](https://github.com/rust-mobile/cargo-apk) を使います。基本的なキー操作とクリップボードに対応し、Java ブリッジは含みません。

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-apk --version 0.10.0 --locked
cargo apk build -p zest-android --lib
```

Cargo の既定設定では、デバッグ APK はワークスペースのルートから見て `target/debug/apk/zest-journal.apk` にあります。`arm64-v8a` と `x86_64` のライブラリを含み、`assets` フォルダーに[フォントの告知](../../assets/fonts/licenses)があります。エミュレーター用だけをビルドするには `--target x86_64-linux-android` を追加します。[マニフェスト設定](../../demos/android/Cargo.toml)の最小 API は 26、対象 API は 35 です。端末には対応する Vulkan ドライバーも必要です。

`adb devices` でエミュレーターのシリアル番号を選びます。例では `emulator-5554` を使います。

```sh
adb -s emulator-5554 install -r target/debug/apk/zest-journal.apk
adb -s emulator-5554 shell am start -n org.zestui.journal/android.app.NativeActivity
```

[ビルドスクリプト](../../demos/android/build.rs)は NDK r27 のビルドを含め、デモの共有ライブラリの ELF アラインメントを 16 KiB に設定します。別のアプリを作る場合は [Android のページサイズガイド](https://developer.android.com/guide/practices/page-sizes)に従って ELF と APK の両方を確認します。配布には固有のアプリ ID と署名設定を使います。

## ホストの再利用

Android の `cdylib` から `android` 機能付きの `zest` に依存します。サンプルの `android_main` をエントリーポイントに使います。[winit の AndroidApp](https://docs.rs/winit/0.30.13/winit/platform/android/) を受け取り、Java サービス用に Activity のグローバル参照を保持します。ポインターを借用する unsafe 操作はアプリの入り口に限定され、ライブラリは安全な Rust を使っています。[android-activity](https://docs.rs/android-activity/0.6.1/android_activity/) の複数バージョンの混在を避けてください。

アプリ、Activity、`WindowOptions`、`Context`、ビューのクロージャを `zest::android::run` に渡し、その中にモデルを保持します。ホストは中断時にサーフェスと GPU リソースを解放し、再開時に作り直します。中断時は[キャッシュしたテキストのピクセルも解放](widgets.md#メモリ不足への対応)します。対応環境では winit のメモリ警告でも同じ処理を実行します。[Android API 34 以降](https://developer.android.com/reference/android/content/ComponentCallbacks#onLowMemory%28%29)は NativeActivity に `onLowMemory` が届きません。ホストはこの通知に依存せずバックグラウンドのサーフェスとキャッシュを解放します。プロセスを再起動するとメモリ内のモデルは失われます。必要な永続データはアプリで保存してください。

- [ウィンドウインセット](https://developer.android.com/develop/ui/views/layout/edge-to-edge)はシステムバー、切り欠き、ソフトキーボードの領域を確保します。`ui.viewport()` でレイアウトを決め、`ui.content_rect()` でウィンドウ座標に配置します。ホストは戻る操作によるキーボード非表示を調べ、インセットが変わらなければ再描画しません。
- 欄がフォーカスを得るとシステムキーボードを要求します。[ネイティブエディター](#ネイティブエディターと-talkback)では共通のタッチとクリップボード機能に加えて、システム選択、IME、TalkBack が使えます。
- システムキーボードが閉じた後の戻る操作は `ui.escape_pressed()` に対応します。サンプルはポップアップを閉じる、未保存の編集を確認する、一覧に戻る、ルートで `ui.minimize()` を呼ぶ、のいずれかを行います。

## エミュレーターで検証を再現する

`cargo-ndk` でデスクトップデモの GPU テストを Android シェルから直接実行します。このバイナリに Activity はなく、APK はインストールしません。Vulkan で倍率 150% のタッチ移動、フレーム再生、ピクセル読み戻しを検証します。以下は API 26 以降の専用 x86_64 エミュレーター用です。テスト端末のシリアル番号に合わせてください。

```sh
cargo install cargo-ndk --version 4.1.2 --locked
cargo ndk --platform 26 --target x86_64 rustc -p zest-adaptive --bin zest-adaptive --locked -- -C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384
adb -s emulator-5554 push target/x86_64-linux-android/debug/zest-adaptive /data/local/tmp/zest-adaptive
adb -s emulator-5554 shell chmod 700 /data/local/tmp/zest-adaptive
adb -s emulator-5554 shell /data/local/tmp/zest-adaptive
```

Rust のクロスコンパイル確認だけなら `cargo check -p zest-android --target aarch64-linux-android --locked` を実行します。Windows で描画済みの UI を確認するには、ロックを解除した専用の Android 15 x86_64 エミュレーターでジェスチャーナビゲーションと標準のライトキーボードを使います。[PowerShell テスト](../../demos/android/emulator-smoke.ps1)は標準 NativeActivity 版を再起動し、下書きに入力して Activity をバックグラウンドへ移し、編集を再開します。保存状態、取り消し確認、回転、戻る操作、同じプロセスでの再開を確認します。入力前にシリアル番号と AVD 名を確認します。以下は使い捨ての AVD `zest_test` の例です。画面とキーボードの設定はその AVD に残ります。

```powershell
adb -s emulator-5554 shell wm size 540x1200
adb -s emulator-5554 shell wm density 210
adb -s emulator-5554 shell wm user-rotation lock 0
adb -s emulator-5554 shell settings put secure show_ime_with_hard_keyboard 1
.\demos\android\emulator-smoke.ps1 -Serial emulator-5554 -AvdName zest_test
```

スクリプトはメモリ上の画面画像から単色部分を読み取ります。スマートフォンでは実行しません。[ヘッドレステスト](../../demos/adaptive/src/tests.rs)は特定のテーマに依存せず、別のサイズでも同じモデルを検証します。
