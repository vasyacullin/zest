# Zest 矢量图形

[Zest](README.md) · [文档](index.md) · [English](../paths.md) · [Русский](../ru/paths.md) · **简体中文** · [Español](../es/paths.md) · [日本語](../ja/paths.md) · [Português (Brasil)](../pt-BR/paths.md)

**本页内容** · [矢量绘图](#矢量绘图) · [多色标渐变](#多色标渐变) · [隔离图层](#隔离图层) · [裁剪](#裁剪)

## 矢量绘图

默认构建提供 `Painter::triangle`、`Painter::gradient`、`Painter::fill_gradient` 和带类型的 `CanvasTransform`。`paths` 为路径填充与描边添加可复用的 [Lyon](https://docs.rs/lyon_tessellation/1.0.23/lyon_tessellation/) 网格，可独立于控件和 GPU 特性使用。[野外日志](../../demos/adaptive/src/art.rs)会缓存插图，并将同一份几何数据适配到多个视口。

> **复制 Rust 示例。** 以 `# `（井号和空格）开头的行用于 rustdoc 测试。将主要逻辑复制到已有函数中时，沿用自己的错误处理方式。请保留 `#[derive(...)]` 等 Rust 属性。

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

路径顶点、描边宽度和曲线容差均采用文档单位。`PathMesh::fill` 使用奇偶规则，非零环绕规则用 `fill_with_rule`。`stroke` 的端点和连接均为圆形。克隆网格开销很小，可在绘制时应用新变换或颜色。每个可见三角形按绘制顺序写入列表。每次构造路径只进行一次三角剖分。若放大后能看出直线段，可减小容差重建。输入应为可信的应用几何数据。

纯色填充用 `p.mesh(&mesh, view, color)`。使用 `mesh_gradient` 时，视图将路径映射到逻辑像素。渐变在同一坐标空间使用一个矩形定位整条路径的填充，包括所有轮廓和孔洞。裁剪几何用 `with_clip`。单独的三角形还可使用 `p.triangle_gradient(points, bounds, &ink)`，无需 `paths` 特性。相邻三角形共享 `bounds` 即可对齐颜色。

`CanvasTransform::fit` 独立缩放两条轴。用 `Affine::scale`、`rotation`、`translation` 和 `then` 可组合其他视图。逆变换将指针的逻辑位置映射回文档空间。拾取前先检查视口矩形裁剪。渲染器仅应用一次 DPI 缩放。

### 多色标渐变

`LinearGradient` 绘制水平或垂直的双色渐变。需要更多色标、任意方向或重复图案时用 `Gradient`。两者都接受非预乘的线性 RGBA，并在线性光空间中使用预乘值插值。[控件 prelude](widgets.md#编辑渐变) 还接受 `(offset, color)` 对中的 sRGB `Color` 值。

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

| 构造函数 | Zest 如何放置色标 |
| --- | --- |
| `Gradient::angled(radians, stops)` | 沿指定方向铺满矩形。零度指向右侧，正角度顺时针旋转。 |
| `Gradient::linear(start, end, stops)` | 投影到两个不同点之间的线段上。物理宽高比决定方向。 |
| `Gradient::radial(center, radii, stops)` | 从中心开始，到达给定正半径确定的椭圆边界时取值为 1。 |
| `Gradient::conic(center, radians, stops)` | 从给定角度顺时针转一圈。首尾颜色相同可实现无缝衔接。 |

点和半径用原始宽高的比例表示。中心 `[0.5, 0.5]` 在面板缩放后仍居中。至少提供两个偏移在 0 到 1 之间、按非递减顺序排列的色标。偏移相同的相邻色标产生硬边，该位置以最后一个为准。两端空白由首尾颜色延伸填充。超出单位区间时，`Pad` 保持端点颜色，`Repeat` 从头重复，`Reflect` 反向。`sample(t)` 返回指定渐变位置的非预乘线性 RGBA。

克隆渐变时共享颜色。如果副本或之前的帧仍持有颜色，`stops_mut()` 在首次写入时复制它们。绘制前调用 `validate()` 校验编辑。每个可见填充生成一个 `Primitive::GradientFill`，其 `gradient` 索引在同一快照的 `DisplayList::gradients()` 中解析。同一网格的全部可见 `Primitive::GradientTriangle` 命令共享一个条目。

对现有三角形列表，`fill_triangles` 接受一个线性 RGBA 颜色，`fill_triangles_gradient` 为整个迭代器接受一个边界矩形和渐变。两者都会跳过退化面，若后续顶点无效则回滚整次调用。均无需 `paths` 特性。

### 隔离图层

使用 `with_opacity` 将整幅图作为一个对象淡出。示例中，右侧方块在重叠处完全盖住左侧方块，然后整个组以一半的不透明度与背景混合。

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

使用 `p.with_layer(Layer::opacity(0.5).saturation(0.), draw)` 调整颜色。嵌套组从内向外合成。非恒等图层初始透明，其中的模糊只采样本组先前绘制的内容。图层外的圆角裁剪作用于合成后的图像，因此重叠形状的边缘覆盖率与单个形状相同。图层内部的裁剪分别作用于各子项。即使子项改变变换，`with_screen_masks` 仍接受窗口坐标中的遮罩。

渲染器用线性 RGB 权重 0.2126、0.7152 和 0.0722 计算亮度。先围绕该亮度调整饱和度，再乘以明亮度系数，最后以线性值 0.5 为中心调整对比度。结果限制到颜色范围后，用不透明度同时缩放预乘 RGB 和 alpha。不透明度范围 0 到 1。各滤镜范围 0 到 16，中性值为 1。所有设置都必须是有限值。

`Layer::IDENTITY` 将命令直接内联，包括背景操作。不透明度为零时仍会执行并验证闭包，但不记录几何。作用域失败会回滚其中的命令、图像、渐变和遮罩。两种作用域都会恢复进入时的变换。

### 裁剪

裁剪仅限制可见部分，不会移动色标或角点。圆角直接影响渐变。要为一组图元统一应用遮罩，请在裁剪或滚动之前将原始边界传给绘制器。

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

GPU 取整条链上的最小覆盖率，因此重复遮罩不会改变边缘不透明度。`with_clips` 将矩形裁剪与按从外到内排列的 `RoundedClip` 切片组合。半径为零时采用矩形路径。负数或非有限半径在回调运行前就会报错。

三角形边缘使用光栅覆盖率。要让轮廓更平滑，在 GPU 应用中将 `RendererOptions::sample_count` 设为 4。窗口或离屏截图会复用与当前物理尺寸一致的多重采样颜色附件。默认值为 1。组件库、日志和 Workbench 接受 `--samples 1` 或 `--samples 4`。
