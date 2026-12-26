# AccessKit、TalkBack、VoiceOver による Zest のアクセシビリティ

[Zest](README.md) · [ドキュメント](index.md) · [English](../accessibility.md) · [Русский](../ru/accessibility.md) · [简体中文](../zh-CN/accessibility.md) · [Español](../es/accessibility.md) · **日本語** · [Português (Brasil)](../pt-BR/accessibility.md)

## モバイルのアクセシビリティ

[Android アクティビティ](android.md)は Zest で現在有効なセマンティック範囲を TalkBack 向けのネイティブコントロールに対応付けます。テキスト入力には IME の変換と選択ハンドルを備えた Android エディターを使います。[実験的な iOS ホスト](ios.md)は編集と VoiceOver に UIKit を使います。どちらも選択範囲を UTF-16 オフセットで表し、更新をまたいでウィジェットの識別情報を保持します。各欄に安定したキーと内容がわかるアクセシブルな名前を付けてください。

## デスクトップのアクセシビリティ

`zest` の `accessibility` を有効にするとデスクトップランナーと [AccessKit](https://github.com/AccessKit/accesskit) が組み込まれます。ランナーはウィンドウごとに[アダプター](https://docs.rs/accesskit_winit/latest/accesskit_winit/struct.Adapter.html)を設定します。OS のクライアントがツリーを要求すると、Zest は現在のセマンティック範囲、フォーカス、名前、値、操作、クライアント領域の物理座標を公開します。以後は変更されたノードを送ります。非アクティブ時はツリーを変換しません。

アイコンだけのボタンや編集欄にも内容のわかる名前を付けます。複合ウィジェットでは `Ui::region` でフォーカス可能な役割を宣言し、`SemanticProperties` を指定します。アクセシビリティ上の識別子は安定したキーに従います。削除したインスタンス宛ての遅延リクエストが代わりの要素を作動させることはありません。モーダル表示中はそのサブツリーだけを公開します。

```rust
use zest::prelude::*;

fn editor(ui: &mut Ui<'_>, name: &mut TextBuffer) -> bool {
    ui.heading("Project details");
    ui.add(TextEdit::new(name).named("Project name").byte_limit(256));
    ui.add_enabled(
        !name.text().trim().is_empty(),
        Button::new("Save").description("Save the current project").primary(),
    ).clicked()
}
```

アダプターはフォーカス、起動、スライダーの値設定と段階操作、欄全体のテキスト置換、展開、コンテキストメニュー、スクロールに対応します。`Ui::context_menu` で登録した所有者は `ShowContextMenu` をサポートします。開いたメニューは各項目のラベル、ヒント、有効状態を公開します。置換には改行、IME、バイト上限、取り消しの規則が適用されます。仮想リストは表示範囲外の予備分を含む、マウント済みの要素だけを公開します。

### テキスト範囲

表示中の各 `TextEdit` は確定テキスト、キャレット、方向付き選択範囲を公開します。子の `TextRun` は表示段落から算出した改行、書字方向、単語の開始位置、物理座標を表します。`👩🏽‍💻` のような拡張書記素クラスタは 1 文字として選択できます。空の欄や末尾の空行にもキャレットを置けます。プレースホルダーは編集値とは別に扱います。

`SetTextSelection` でキャレットを移動したり、複数のランにまたがる選択を行ったりできます。両端は同じ現存する欄に属する必要があり、反映前にテキストが変わると要求は無効になります。IME の操作中は確定値だけを公開し、確定またはキャンセル後に範囲操作を再開します。UTF-8 で 255 バイトを超える書記素は AccessKit で長さを表現できないため、表現可能に戻るまで欄全体の値のみを扱います。

選択範囲だけが変わるときはテキストランを再利用します。書記素の測定はアクセシビリティクライアントが有効なときに限ります。独自ホストから `Context::editor_snapshot` を調べ、方向付きの `zest::text::Selection` のバイトオフセットで `Context::select_text` を使うこともできます。

### 独自ホスト

`zest::desktop::accessibility` は対応する `accesskit` の型を再エクスポートします。ウィンドウごとに `Bridge` を一つ保持して UI スレッドで動かし、完成したフレームの倍率を渡します。更新は順番に届けます。初期ツリーの再要求時と無効化時に `reset` を呼びます。`request` が成功したらホストは次のフレームを作成し、更新を公開します。

> **Rust のサンプルをコピーするとき**　`# `（シャープと空白）で始まる行は rustdoc のテスト用です。既存の関数には処理本体をコピーし、エラー処理は自分のコードに合わせてください。`#[derive(...)]` などの Rust 属性はそのまま残します。

```rust
use zest::{desktop::accessibility::{Bridge, accesskit}, prelude::*};

let mut ctx = Context::new();
let frame = ctx.frame(FrameInput::new(320., 240.), |ui| {
    ui.button("Apply");
})?;
let mut bridge = Bridge::default();
let first = bridge.update(&ctx, frame.scale, "Preferences");
assert!(first.tree.is_some());
assert!(first.nodes.iter().any(|(_, n)| n.role() == accesskit::Role::Button));
# Ok::<(), UiError>(())
```

### 検証

プラットフォームテストでは実際の AccessKit コンシューマーに差分更新を渡します。デスクトップデモ 3 本はいずれもブリッジを有効にします。以下の Windows スモークテストは日誌を起動し、記事を検索し、選択で移動し、無効状態を調べ、新しい記事を入力します。テキスト範囲と座標を確認し、Windows UI Automation で各欄の一部を選択し、記事をメモリに保存してテストウィンドウを閉じます。

```powershell
cargo test -p zest-platform --features accessibility --locked
cargo build -p zest-adaptive --locked
.\demos\adaptive\windows-uia.ps1
```

Cargo の出力先を変更している場合は `-Executable` で実行ファイルを指定します。自動テストではスクリーンリーダーの使用感をすべて確認できません。対象 OS で読み上げ順、名前、キーボード操作を確認してください。
