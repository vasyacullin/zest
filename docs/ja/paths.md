# Zest のベクターグラフィックス

[Zest](README.md) · [ドキュメント](index.md) · [English](../paths.md) · [Русский](../ru/paths.md) · [简体中文](../zh-CN/paths.md) · [Español](../es/paths.md) · **日本語** · [Português (Brasil)](../pt-BR/paths.md)

**このページの内容** · [ベクター描画](#ベクター描画) · [複数のカラーストップを持つグラデーション](#複数のカラーストップを持つグラデーション) · [独立レイヤー](#独立レイヤー) · [クリッピング](#クリッピング)

## ベクター描画

標準ビルドで `Painter::triangle`、`Painter::gradient`、`Painter::fill_gradient` と型付きの `CanvasTransform` を使えます。`paths` で塗りと線に再利用できる [Lyon](https://docs.rs/lyon_tessellation/1.0.23/lyon_tessellation/) メッシュを追加します。ウィジェットや GPU 機能は任意です。[フィールドノート](../../demos/adaptive/src/art.rs)では図をキャッシュし、同じ形状を複数のビューポートに合わせます。

> **Rust のサンプルをコピーするとき**　`# `（シャープと空白）で始まる行は rustdoc のテスト用です。既存の関数には処理本体をコピーし、エラー処理は自分のコードに合わせてください。`#[derive(...)]` などの Rust 属性はそのまま残します。

```rust
use zest::{
    geometry::{Canvas, CanvasTransform, Point, Rect},
    paint::{DisplayList, Gradient, LinearGradient, PaintError, path::{Path, PathMesh, point}},
};

let mut curve = Path::builder();
curve.begin(point(4., 40.));
curve.cubic_bezier_to(point(24., 8.), point(48., 48.), point(76., 10.));
curve.end(false);
let mesh = PathMesh::stroke(&curve.build(), 3., 0.1)?;

let bounds = Rect::from_xywh(12., 8., 320., 180.);
let view = CanvasTransform::fit(Rect::from_xywh(0., 0., 80., 45.), bounds).unwrap();
let ink = Gradient::angled(0., [
    (0., [0.37, 0.94, 0.53, 1.]),
    (0.5, [0.15, 0.79, 1., 1.]),
    (1., [0.88, 0.52, 1., 1.]),
]);
let list = DisplayList::build(|p| p.with_clip(bounds, |p| {
    p.gradient(LinearGradient::vertical(
        bounds, [0.04, 0.10, 0.15, 1.], [0.01, 0.02, 0.06, 1.],
    ).radius(12.))?;
    p.mesh_gradient(&mesh, view, bounds, &ink)
}))?;
assert!(!list.is_empty());
assert_eq!(list.gradients().len(), 1);
let document = Point::<Canvas>::new(24., 16.);
let pointer = view.map(document);
assert_eq!(view.inverse().unwrap().map(pointer), document);
# Ok::<(), PaintError>(())
```

パスの頂点、線幅、曲線の許容誤差には文書単位を使います。`PathMesh::fill` は偶奇規則、`fill_with_rule` は非ゼロ巻き数規則に使います。`stroke` の端と接合部は丸くなります。メッシュは低コストで複製でき、描画時に変換や色を変えられます。可視三角形は描画順にリストに入ります。パスの三角形分割は構築ごとに一度です。拡大して線分が目立つ場合は許容誤差を小さくして再構築します。信頼できるアプリ内の形状を想定しています。

単色の塗りには `p.mesh(&mesh, view, color)` を使います。`mesh_gradient` ではビューがパスを論理ピクセルに変換します。同じ座標系の 1 つの矩形で、すべての輪郭と穴を含むパス全体のグラデーションを配置します。形状を切り取るには `with_clip` を使います。個々の三角形には `paths` なしでも `p.triangle_gradient(points, bounds, &ink)` が使えます。隣り合う三角形で `bounds` を共有すると色が揃います。

`CanvasTransform::fit` は各軸を独立して拡縮します。`Affine::scale`、`rotation`、`translation`、`then` で別のビューを合成できます。逆変換でポインターの論理座標を文書座標に戻します。選択前にビューポートの矩形クリップを確認してください。DPI 変換はレンダラーが一度だけ適用します。

### 複数のカラーストップを持つグラデーション

`LinearGradient` は横または縦の 2 色の塗りを描きます。多色、任意の方向、繰り返しには `Gradient` を使います。どちらも非乗算のリニア RGBA を受け取り、リニア空間でアルファ乗算済みの値を補間します。[ウィジェットの prelude](widgets.md#グラデーションの編集) は `(offset, color)` の組で sRGB の `Color` も受け取ります。

```rust
use zest::{
    geometry::Rect,
    paint::{DisplayList, Gradient, GradientSpread, PaintError},
};

let stripes = Gradient::linear([0., 0.], [0.25, 0.], [
    (0., [0.02, 0.06, 0.2, 1.]),
    (0.5, [0.05, 0.8, 0.6, 1.]),
    (0.5, [1., 0.6, 0.1, 1.]),
    (1., [0.4, 0.1, 0.3, 1.]),
]).spread(GradientSpread::Reflect);
let bounds = Rect::from_xywh(12., 8., 320., 180.);
let list = DisplayList::build(|p| p.fill_gradient(bounds, 16., &stripes))?;
assert_eq!(list.len(), 1);
assert_eq!(stripes.sample(0.5)?, [1., 0.6, 0.1, 1.]);
# Ok::<(), PaintError>(())
```

| コンストラクター | ストップの配置 |
| --- | --- |
| `Gradient::angled(radians, stops)` | 指定方向に矩形全体を覆います。ゼロは右向きで、正の角度は時計回りです。 |
| `Gradient::linear(start, end, stops)` | 異なる 2 点間の線分に投影します。物理的な縦横比で方向が決まります。 |
| `Gradient::radial(center, radii, stops)` | 中心から始まり、指定した正の半径を持つ楕円上で 1 になります。 |
| `Gradient::conic(center, radians, stops)` | 指定角度から時計回りに 1 周します。最初と最後の色を揃えると継ぎ目が見えません。 |

点と半径は元の幅と高さに対する割合です。中心を `[0.5, 0.5]` にするとサイズ変更後も中央を保ちます。0〜1 のオフセットで小さい順に 2 点以上を指定します。同じ位置に連続して指定すると境界がくっきりし、その点では最後の色が優先されます。両端の隙間は端の色で埋めます。単位区間の外側では `Pad` は端の色を保ち、`Repeat` は最初から繰り返し、`Reflect` は向きを反転します。`sample(t)` は指定位置の非乗算リニア RGBA を返します。

複製したグラデーションは色を共有します。複製や以前のフレームが色を保持している場合、`stops_mut()` は最初の書き込みでコピーします。描画前に `validate()` で編集を検証します。可視の塗り 1 つにつき `Primitive::GradientFill` が一つ生成されます。その `gradient` インデックスは同じスナップショットの `DisplayList::gradients()` で解決します。メッシュでは表示されるすべての `Primitive::GradientTriangle` が同じエントリーを共有します。

既存の三角形リストでは `fill_triangles` はリニア RGBA 色を一つ、`fill_triangles_gradient` はイテレーター全体に対する境界矩形とグラデーションを一つずつ受け取ります。どちらも縮退面を飛ばし、途中で不正な頂点が現れると呼び出し全体を巻き戻します。`paths` は不要です。

### 独立レイヤー

`with_opacity` で図全体を一つのオブジェクトとして薄く表示できます。例では右の正方形が重なり部分で左の正方形を完全に覆い、その後グループ全体を不透明度 50% で背景と合成します。

```rust
use zest::{geometry::Rect, paint::{DisplayList, PaintError, Quad}};

let list = DisplayList::build(|p| {
    p.with_opacity(0.5, |p| {
        p.quad(Quad {
            bounds: Rect::from_xywh(0., 0., 40., 40.),
            color: [1., 0., 0., 1.],
        })?;
        p.quad(Quad {
            bounds: Rect::from_xywh(20., 0., 40., 40.),
            color: [0., 0., 1., 1.],
        })
    })
})?;
assert_eq!(list.quads().len(), 2);
# Ok::<(), PaintError>(())
```

色調整には `p.with_layer(Layer::opacity(0.5).saturation(0.), draw)` を使います。入れ子のグループは内側から合成します。効果のあるレイヤーは透明な状態から始まり、ぼかしはそのグループ内で先に描いた内容だけを参照します。外側の角丸クリップは合成後の画像に作用するため、図形が重なっても端の被覆率は単一の図形と同じです。レイヤー内のクリップは個々の子に作用します。子が変換を変更しても `with_screen_masks` はウィンドウ座標でマスクを受け取ります。

レンダラーはリニア RGB の重み 0.2126、0.7152、0.0722 で輝度を求めます。その輝度を基準に彩度を変え、明るさを乗算し、リニア値 0.5 を中心にコントラストを調整します。色の範囲に制限した後、乗算済み RGB とアルファの両方に不透明度を掛けます。不透明度は 0〜1、各フィルターは 0〜16 で中立値は 1 です。すべて有限値で指定します。

`Layer::IDENTITY` は背景処理を含めてコマンドをインライン化します。不透明度ゼロではクロージャの実行と検証だけを行い、形状は記録しません。失敗するとスコープ内のコマンド、画像、グラデーション、マスクを巻き戻します。どちらのスコープも開始時の変換を復元します。

### クリッピング

クリップはストップや角を動かさずに表示部分を限定します。角丸はグラデーション自体に作用します。複数のプリミティブをまとめてマスクする場合は、切り取りやスクロール前の元の境界を描画側に渡します。

```rust
use zest::{
    geometry::Rect,
    paint::{DisplayList, LinearGradient, PaintError},
};

let bounds = Rect::from_xywh(8., 8., 96., 96.);
let list = DisplayList::build(|p| {
    p.with_rounded_clip(bounds, 48., |p| {
        let sky = [0.04, 0.12, 0.32, 1.0];
        let sun = [1.0, 0.72, 0.18, 1.0];
        p.gradient(LinearGradient::vertical(bounds, sky, sun))?;
        p.circle(bounds.origin, 42., sun)
    })
})?;
assert_eq!(list.rounded_clips()[0].range, 0..2);
# Ok::<(), PaintError>(())
```

GPU は連鎖全体で最小の被覆率を使うため、マスクを繰り返しても端の不透明度が変わりません。`with_clips` は矩形クリップに外側から順に並べた `RoundedClip` のスライスを組み合わせます。半径ゼロでは矩形処理になり、負または非有限の半径はコールバック実行前にエラーになります。

三角形の端にはラスタライズの被覆率を使います。輪郭を滑らかにするには GPU アプリで `RendererOptions::sample_count` を 4 に設定します。ウィンドウやオフスクリーンキャプチャは現在の物理サイズのマルチサンプルカラーアタッチメントを再利用します。既定値は 1 です。ギャラリー、日誌、Workbench は `--samples 1` と `--samples 4` を受け付けます。
