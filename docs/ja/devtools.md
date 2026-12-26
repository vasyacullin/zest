# Zest ウィンドウの検査と入力の再生

[Zest](README.md) · [ドキュメント](index.md) · [English](../devtools.md) · [Русский](../ru/devtools.md) · [简体中文](../zh-CN/devtools.md) · [Español](../es/devtools.md) · **日本語** · [Português (Brasil)](../pt-BR/devtools.md)

ネイティブホストを使うアプリで **F12** を押します。独自ホストでは `Event::Shortcut(Shortcut::function(12))` を転送するか `ctx.inspector_mut().open = true` を設定できます。フレームをまたいで同じコンテキストを使います。

- **Pick widget** を有効にしてコントロールにポインターを重ねると、輪郭が表示され、パネルが移動します。クリックすると ECS 識別子、スタイル、境界、フォーカスを確認できます。Esc でキャンセルします。選択ツールがクリックを受け取り、反対側に再び開きます。輪郭には現在の変換とクリッピングが反映されます。シーンツリーでも項目を選択できます。
- **Show repaint regions** を有効にすると、ウィジェットの追加と削除、配置のずれ、スクロール、スタイル変更、再描画が必要になった領域がわかります。インスペクターは前の描画リストを保持し、アニメーションやスクロールバーを含む各ウィジェットの描画コマンドを比較します。同じテクスチャを更新した場合、コマンドが変わらなくてもピクセルは変化します。強調表示は UI の変化を示し、GPU の画面提示は別処理です。
- **Texture atlas** で各アトラスページの使用中のテキストスロットを表示します。ホストは前フレームのビットマップからプレビューを再構築し、GPU からの読み戻しを避けます。組み込み先は `ctx.inspector_mut().pages` に `FrameRenderer::atlas_pages(frame)` を設定できます。

## 操作の記録

**Record until F12** を選び、操作してから再度 **F12** を押します。**Replay** は現在のウィンドウに元の時間間隔で操作を送ります。コマンドや編集を繰り返すことがあるため、先に初期表示に戻すかテスト用モデルを使います。F12 で再生をキャンセルできます。ビューポートの変更やフォーカス喪失でも停止します。**Discard** で記録を破棄します。

`Context::start_recording` はメモリ内で記録を始めます。完成したフレームごとに入力スナップショットと直前のイベントを順に保存します。入力した文字列やドロップしたファイルのパスが含まれることがあるため、必要な操作だけを記録してください。

> **Rust のサンプルをコピーするとき**　`# `（シャープと空白）で始まる行は rustdoc のテスト用です。既存の関数には処理本体をコピーし、エラー処理は自分のコードに合わせてください。`#[derive(...)]` などの Rust 属性はそのまま残します。

```rust
use zest::prelude::*;

fn view(ui: &mut Ui<'_>) {
    ui.button("Continue");
}

let mut ctx = Context::new();
ctx.start_recording();
ctx.frame(FrameInput::new(640., 480.), view)?;
ctx.handle_event(Event::Shortcut(Shortcut::function(12)));
ctx.frame(FrameInput::new(640., 480.), view)?;
let recording = ctx.stop_recording().unwrap();

let mut replay = Context::new();
recording.replay(&mut replay, view)?;
assert!(replay.inspector().open);
# Ok::<(), UiError>(())
```

アプリの初期状態、フォント、リソースを再現してください。ファイルの内容や外部サービスは記録されません。再生時にビューを再実行するので、副作用のある処理にはテストモデルを使います。`replay_harness` は `zest::widgets::testing::Harness` を操作します。[診断テスト](../../crates/zest-widgets/tests/diagnostics.rs)では記録、選択、再描画領域を確認します。

## グラフの読み方

インスペクターは最大 120 サンプルを保持します。デスクトップホストはフレーム構築時間、利用可能な並列度で正規化したプロセスの CPU 使用率、常駐メモリ量（MiB）を報告します。GPU の割合は実経過時間に占める Zest の GPU 計測時間の推定値です。他のアプリや無関係の処理は含みません。タイムスタンプクエリ非対応のアダプターもあり、取得できないカウンターは空欄になります。独自ホストから `ctx.inspector_mut().performance` の各項目を設定できます。

GPU を単独で計測するには `FrameRenderer::profile_gpu(true)` を有効にします。戻り値はタイムスタンプ取得の可否を示します。デバイスをポーリング後に `renderer.renderer().gpu_timings()` を読みます。結果は非同期に届くため、サンプルの集計前に通し番号を確認します。測定可能な場合、`upload_ms` はインスタンスバッファーのコピー時間、`draw_ms` は UI の描画区間です。[性能テスト](performance.md)を参照してください。

## WESL マテリアル

ファサードの `shaders` 機能を有効にします。正規化した UV 座標と 4 つの uniform パラメーターを受け取る WESL 関数 `material` を定義します。マテリアルは表示に使うレンダラーで一度だけ作成します。

```rust
# #[cfg(feature = "shaders")] {
use zest::{gpu::{FrameRenderer, Material}, prelude::*};

fn create(gpu: &mut FrameRenderer) -> Result<Material, zest::gpu::RenderError> {
    Material::new(gpu, r#"
        fn material(uv: vec2<f32>, params: vec4<f32>) -> vec4<f32> {
            return vec4(params.x, uv.y, uv.x, 1.0);
        }
    "#, 256, 128)
}
# }
```

`material.render(&gpu, [0.25, 0., 0., 0.])?` はそのデバイス上のテクスチャを使う画像ウィジェットを返します。`ui.add(image)` で追加します。再描画すると同じテクスチャが更新されます。独立した画像には別々のマテリアルを使います。コンポーネントを破棄するときは `material.remove(&mut gpu)?` を呼び、デバイスの変更後はマテリアルを作り直します。[GPU 画像テスト](../../crates/zest-gpu/tests/material.rs)も参照してください。
