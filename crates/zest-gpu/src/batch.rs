use crate::{RenderError, error};
use std::collections::HashMap;
use zest_core::geometry::{Logical, Point, Rect, ScaleFactor};
use zest_paint::{DisplayList, GradientDirection, ImageId, Primitive};

mod clip;
mod gradient;
mod plan;
pub(crate) use plan::{Pass, Plan};

// Five vec4s and one off-axis displacement per instance.
pub(crate) const INSTANCE_BYTES: usize = 88;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    Texture(Option<ImageId>),
    Target(usize),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Draw {
    pub source: Source,
    pub first: u32,
    pub count: u32,
}
#[derive(Default)]
pub(crate) struct Batch {
    pub bytes: Vec<u8>,
    pub plan: Plan,
    pub table: Vec<u8>,
    pub clip_bytes: usize,
    links: clip::ClipLinks,
    addresses: HashMap<usize, u32>,
}

pub(crate) fn prepare_into(
    batch: &mut Batch,
    primitives: impl ExactSizeIterator<Item = Primitive>,
    scale: ScaleFactor,
    [width, height]: [u32; 2],
    max_bytes: u64,
    list: &DisplayList,
    table_limit: u64,
) -> Result<(), RenderError> {
    if width == 0 || height == 0 {
        return Err(error("batch", "nonzero target dimensions are required"));
    }
    let len = primitives
        .len()
        .checked_mul(INSTANCE_BYTES)
        .filter(|n| *n as u64 <= max_bytes && *n / INSTANCE_BYTES <= u32::MAX as usize)
        .ok_or_else(|| {
            error(
                "batch",
                "instance data exceeds adapter buffer or draw limits",
            )
        })?;
    if list.rounded_clips().is_empty() && list.gradients().is_empty() {
        batch.table.clear();
    } else {
        batch.links.encode(
            &mut batch.table,
            primitives.len(),
            list.rounded_clips(),
            scale,
            table_limit,
        )?;
    }
    batch.clip_bytes = batch.table.len();
    let mut table = gradient::PaintTable::new(
        list.gradients(),
        &mut batch.table,
        &mut batch.addresses,
        table_limit,
    );
    let bytes = &mut batch.bytes;
    bytes.clear();
    bytes
        .try_reserve(len)
        .map_err(|e| error("instance allocation", e))?;
    let mut plan = plan::Planner::new(&mut batch.plan, primitives.len(), [width, height]);
    let dpi = scale.get();
    let ndc_x = |x| (2.0 * x / f64::from(width) - 1.0) as f32;
    let ndc_y = |y| (1.0 - 2.0 * y / f64::from(height)) as f32;
    let triangle = |points: [Point<Logical>; 3], color| {
        let [a, b, c] = points.map(|p| p.to_physical(scale));
        (
            [ndc_x(a.x), ndc_y(a.y), ndc_x(b.x), ndc_y(b.y)],
            [ndc_x(c.x), ndc_y(c.y), 0., 0.],
            color,
            None,
        )
    };
    let position = |rect: Rect<Logical>| {
        let rect = rect.to_physical(scale);
        [
            ndc_x(rect.origin.x),
            ndc_y(rect.origin.y),
            ndc_x(rect.origin.x + rect.size.width),
            ndc_y(rect.origin.y + rect.size.height),
        ]
    };
    let box_params = |bounds: Rect<Logical>, radius: f32, tag: f32| {
        let w = bounds.size.width * 0.5;
        let h = bounds.size.height * 0.5;
        let center = Point::new(bounds.origin.x + w, bounds.origin.y + h);
        let shape = [
            (w * dpi) as f32,
            (h * dpi) as f32,
            (f64::from(radius) * dpi) as f32,
            tag,
        ];
        (shape, center)
    };
    use zest_core::geometry::Affine;
    let mut matrix = Affine::<Logical, Logical>::IDENTITY;
    for (index, primitive) in primitives.enumerate() {
        let relative = |rect: Rect<Logical>, origin: Point<Logical>| {
            let x = (rect.origin.x - origin.x) * dpi;
            let y = (rect.origin.y - origin.y) * dpi;
            [x, y, x + rect.size.width * dpi, y + rect.size.height * dpi].map(|n| n as f32)
        };
        let mut shape = [0.0; 4];
        let mut is_triangle = false;
        let premultiply = |[r, g, b, a]: [f32; 4]| [r * a, g * a, b * a, a];
        let mut extra = [0.0; 4];
        let (mut vertices, mut uv, color, image) = match primitive {
            Primitive::Layer { layer, count } => {
                layer.validate().map_err(|e| error("layer", e))?;
                plan.open(index, count)?;
                let start = bytes.len();
                bytes.resize(start + INSTANCE_BYTES, 0);
                let params = [
                    layer.opacity,
                    layer.saturation,
                    layer.brightness,
                    layer.contrast,
                ];
                bytes[start + 32..start + 48]
                    .copy_from_slice(params.map(f32::to_ne_bytes).as_flattened());
                continue;
            }
            Primitive::Backdrop {
                bounds,
                visible,
                radius,
                blur,
            } => {
                let center;
                (shape, center) = box_params(bounds, radius, -8.);
                extra[0] = blur * dpi as f32;
                (position(visible), relative(visible, center), [1.; 4], None)
            }
            Primitive::Transform(t) => {
                matrix = t;
                ([0.; 4], [0.; 4], [0.; 4], None)
            }
            Primitive::Quad(q) => {
                q.validate().map_err(|e| error("quad", e))?;
                let rect = position(q.bounds);
                let color = premultiply(q.color);
                // A shared diagonal between two triangles can leave MSAA
                // samples of a previous fill visible on DX12. A solid viewport
                // fill needs no UVs, so use the existing triangle instance and
                // let the viewport clip its excess. Keep the command index for
                // rounded masks and layer ranges.
                if matrix == Affine::IDENTITY && rect == [-1., 1., 1., -1.] {
                    is_triangle = true;
                    shape[3] = -3.;
                    ([-1., 1., -1., -3.], [3., 1., 0., 0.], color, None)
                } else {
                    (rect, [0., 0., 1., 1.], color, None)
                }
            }
            Primitive::Image(i) => {
                i.validate().map_err(|e| error("image", e))?;
                // Only images sample the current binding. Plain geometry can
                // therefore stay in a run even when it precedes its first image.
                shape[0] = f32::from(i.premultiplied);
                shape[3] = -2.0;
                let uv = [
                    i.uv.origin.x,
                    i.uv.origin.y,
                    i.uv.origin.x + i.uv.size.width,
                    i.uv.origin.y + i.uv.size.height,
                ];
                (
                    position(i.bounds),
                    uv.map(|n| n as f32),
                    premultiply(i.tint),
                    Some(i.id),
                )
            }
            Primitive::Triangle(t) => {
                t.validate().map_err(|e| error("triangle", e))?;
                is_triangle = true;
                shape[3] = -3.0;
                triangle(t.points, premultiply(t.color))
            }
            Primitive::Gradient { gradient, visible } => {
                gradient.validate().map_err(|e| error("gradient", e))?;
                let tag = match gradient.direction {
                    GradientDirection::Horizontal => -4.0,
                    GradientDirection::Vertical => -5.0,
                };
                let center;
                (shape, center) = box_params(gradient.bounds, gradient.radius, tag);
                extra = premultiply(gradient.end);
                (
                    position(visible),
                    relative(visible, center),
                    premultiply(gradient.start),
                    None,
                )
            }
            Primitive::GradientFill {
                bounds,
                visible,
                radius,
                gradient,
            } => {
                let center;
                (shape, center) = box_params(bounds, radius, -9.);
                let (params, geometry) = table.encode(gradient, bounds, dpi, matrix)?;
                extra = geometry;
                (position(visible), relative(visible, center), params, None)
            }
            Primitive::GradientTriangle {
                points,
                bounds,
                gradient,
            } => {
                is_triangle = true;
                shape[3] = -10.;
                let (params, geometry) = table.encode(gradient, bounds, dpi, matrix)?;
                extra = geometry;
                triangle(points, params)
            }
            Primitive::SrgbGradient { gradient, visible } => {
                gradient.validate().map_err(|e| error("sRGB gradient", e))?;
                let center;
                (shape, center) = box_params(gradient.bounds, gradient.radius, -7.);
                // Two channels per float are exact integers, without any
                // NaN bit patterns or a separate gradient buffer.
                let packed = gradient.corners.map(|[r, g, b, a]| {
                    [
                        f32::from(u16::from_be_bytes([r, g])),
                        f32::from(u16::from_be_bytes([b, a])),
                    ]
                });
                let [a, b, c, d] = packed;
                extra = [c[0], c[1], d[0], d[1]];
                (
                    position(visible),
                    relative(visible, center),
                    [a[0], a[1], b[0], b[1]],
                    None,
                )
            }
            Primitive::Shadow {
                mut bounds,
                radius,
                shadow,
                visible,
            } => {
                shadow
                    .paint_bounds(bounds)
                    .map_err(|e| error("shadow", e))?;
                bounds.origin.x += shadow.offset.x;
                bounds.origin.y += shadow.offset.y;
                let center;
                (shape, center) = box_params(bounds, radius, -6.);
                extra[0] = (f64::from(shadow.blur_radius) * dpi) as f32;
                (
                    position(visible),
                    relative(visible, center),
                    premultiply(shadow.color),
                    None,
                )
            }
            Primitive::RoundedRect { rect, visible } => {
                rect.validate().map_err(|e| error("rounded rect", e))?;
                let center;
                (shape, center) = box_params(
                    rect.bounds,
                    rect.radius,
                    (f64::from(rect.border_width) * dpi) as f32,
                );
                extra = premultiply(rect.border_color);
                (
                    position(visible),
                    relative(visible, center),
                    premultiply(rect.color),
                    None,
                )
            }
            Primitive::Line { line, visible } => {
                line.bounds().map_err(|e| error("line", e))?;
                // -1 tags a capsule. The other fields are
                // its endpoint relative to the start and the physical radius.
                shape = [
                    ((line.end.x - line.start.x) * dpi) as f32,
                    ((line.end.y - line.start.y) * dpi) as f32,
                    (f64::from(line.width) * 0.5 * dpi) as f32,
                    -1.0,
                ];
                (
                    position(visible),
                    relative(visible, line.start),
                    premultiply(line.color),
                    None,
                )
            }
        };
        let mut skew = [0.; 2];
        if matrix != Affine::IDENTITY && !matches!(primitive, Primitive::Transform(_)) {
            let map = |x: f32, y: f32| {
                let p = matrix.map(Point::new(
                    (f64::from(x) + 1.) * f64::from(width) * 0.5 / dpi,
                    (1. - f64::from(y)) * f64::from(height) * 0.5 / dpi,
                ));
                [ndc_x(p.x * dpi), ndc_y(p.y * dpi)]
            };
            let [x, y, r, b] = vertices;
            let a = map(x, y);
            let d = map(r, b);
            vertices = [a[0], a[1], d[0], d[1]];
            if is_triangle {
                let c = map(uv[0], uv[1]);
                uv[0] = c[0];
                uv[1] = c[1];
            } else {
                let top_right = map(r, y);
                skew = [top_right[0] - d[0], top_right[1] - a[1]];
            }
        }
        for value in vertices
            .into_iter()
            .chain(uv)
            .chain(color)
            .chain(shape)
            .chain(extra)
            .chain(skew)
        {
            if !value.is_finite() {
                return Err(error("geometry", "coordinates exceed the finite GPU range"));
            }
            bytes.extend_from_slice(&value.to_ne_bytes());
        }
        if !matches!(primitive, Primitive::Transform(_)) {
            plan.geometry(vertices, skew, is_triangle.then_some([uv[0], uv[1]]));
        }
        plan.draw(
            index,
            image,
            matches!(primitive, Primitive::Backdrop { .. }),
            bytes,
        );
    }
    plan.finish()
}

#[cfg(test)]
pub(crate) fn prepare(
    primitives: impl ExactSizeIterator<Item = Primitive>,
    scale: ScaleFactor,
    width: u32,
    height: u32,
    max_bytes: u64,
) -> Result<Batch, RenderError> {
    let mut batch = Batch::default();
    prepare_into(
        &mut batch,
        primitives,
        scale,
        [width, height],
        max_bytes,
        &DisplayList::default(),
        0,
    )?;
    Ok(batch)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compiled_wesl_is_valid_for_the_wgpu_pipeline() {
        let source = crate::backend::SHADER;
        let shader = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&shader)
        .unwrap();
        let entries = &shader.entry_points;
        assert!(
            entries
                .iter()
                .any(|e| e.name == "vs_main" && e.stage == naga::ShaderStage::Vertex)
        );
        assert!(
            entries
                .iter()
                .any(|e| e.name == "fs_main" && e.stage == naga::ShaderStage::Fragment)
        );
        assert!(
            entries
                .iter()
                .any(|e| e.name == "fs_clipped" && e.stage == naga::ShaderStage::Fragment)
        );
    }
    use zest_core::resource::ResourceArena;
    use zest_paint::{Image, ImageResource, Quad};
    fn quad() -> Primitive {
        Primitive::Quad(Quad {
            bounds: Rect::from_xywh(0.0, 0.0, 100.0, 50.0),
            color: [1.0, 0.5, 0.0, 0.5],
        })
    }

    #[test]
    fn table_reuses_storage_but_rebuilds_heads_and_stop_addresses() {
        let fill = zest_paint::Gradient::angled(0., [(0., [1.; 4]), (1., [0.; 4])]);
        let bounds = Rect::from_xywh(0., 0., 64., 64.);
        let scene = |count| {
            DisplayList::build(|p| {
                p.with_rounded_clip(bounds, 4., |p| {
                    for _ in 0..count {
                        p.fill_gradient(bounds, 0., &fill)?;
                    }
                    Ok(())
                })
            })
            .unwrap()
        };
        let many = scene(12);
        let few = scene(2);
        let mut batch = Batch::default();
        let pack = |batch: &mut Batch, list: &DisplayList, limit| {
            prepare_into(
                batch,
                list.primitives(),
                ScaleFactor::default(),
                [64; 2],
                4096,
                list,
                limit,
            )
        };
        pack(&mut batch, &many, 4096).unwrap();
        let initial = batch.table.clone();
        let storage = batch.table.as_ptr();
        let capacity = batch.addresses.capacity();
        assert!(capacity > 0);
        assert_eq!(batch.clip_bytes, 12 * 4 + 40);
        assert_eq!(batch.table.len(), batch.clip_bytes + 44);
        assert_eq!(batch.plan.draw_calls(), 1);
        assert!(pack(&mut batch, &few, 48 + 43).is_err());
        pack(&mut batch, &few, 48 + 44).unwrap();
        assert_eq!(batch.clip_bytes, 48);
        assert_eq!(batch.table.len(), 48 + 44);
        assert_eq!(batch.table.as_chunks::<4>().0[..2], [2u32.to_ne_bytes(); 2]);
        assert_eq!(batch.addresses.values().copied().next(), Some(12));
        assert_eq!(batch.table.as_ptr(), storage);

        pack(&mut batch, &DisplayList::default(), 0).unwrap();
        assert!(batch.table.is_empty());
        assert_eq!(batch.clip_bytes, 0);
        pack(&mut batch, &many, 4096).unwrap();
        assert_eq!(batch.table, initial);
        assert_eq!(batch.table.as_ptr(), storage);
        assert_eq!(batch.addresses.capacity(), capacity);
    }

    #[test]
    fn layers_split_runs_and_only_depend_on_earlier_targets() {
        let layer = |count| Primitive::Layer {
            layer: zest_paint::Layer::opacity(0.5),
            count,
        };
        let bounds = Rect::from_xywh(5., 5., 16., 20.);
        let blur = Primitive::Backdrop {
            bounds,
            visible: bounds,
            radius: 0.,
            blur: 3.,
        };
        let items = [
            quad(),
            layer(5),
            quad(),
            layer(1),
            quad(),
            blur,
            quad(),
            blur,
            quad(),
        ];
        let batch = prepare(items.into_iter(), ScaleFactor::default(), 128, 128, 4096).unwrap();
        let plan = batch.plan;
        assert_eq!(plan.passes().len(), 3);
        assert_eq!(plan.passes()[0].draws.len(), 4);
        assert_eq!(plan.passes()[1].draws.len(), 4);
        assert_eq!(plan.passes()[2].draws.len(), 1);
        assert_eq!(
            plan.targets
                .iter()
                .map(|t| (t.pass, t.end, t.backdrop))
                .collect::<Vec<_>>(),
            [(2, 1, false), (1, 2, true), (1, 4, false), (0, 2, true),]
        );
        for (i, target) in plan.targets.iter().enumerate() {
            for draw in &plan.passes()[target.pass].draws[..target.end] {
                if let Source::Target(j) = draw.source {
                    assert!(j < i);
                }
            }
        }
        assert_eq!(plan.draw_calls(), 13);
        for items in [
            vec![layer(0)],
            vec![layer(usize::MAX), quad()],
            vec![layer(2), layer(2), quad(), quad()],
        ] {
            assert!(prepare(items.into_iter(), ScaleFactor::default(), 128, 128, 4096).is_err());
        }
    }

    #[test]
    fn reuses_nested_buffers_across_empty_resized_and_rejected_frames() {
        let layer = |count| Primitive::Layer {
            layer: zest_paint::Layer::opacity(0.5),
            count,
        };
        let nested = [layer(3), quad(), layer(1), quad(), quad()];
        let mut batch = Batch::default();
        let pack = |batch: &mut Batch, items: &[Primitive], size| {
            prepare_into(
                batch,
                items.iter().copied(),
                ScaleFactor::default(),
                size,
                4096,
                &DisplayList::default(),
                0,
            )
        };
        pack(&mut batch, &nested, [128; 2]).unwrap();
        let bytes = batch.bytes.clone();
        let instances = batch.bytes.as_ptr();
        let targets = batch.plan.targets.as_ptr();
        let passes = batch.plan.passes().as_ptr();
        let draws: Vec<_> = batch
            .plan
            .passes()
            .iter()
            .map(|pass| (pass.draws.as_ptr(), pass.draws.clone()))
            .collect();
        assert_eq!(draws.len(), 3);
        assert_eq!(batch.plan.targets.len(), 2);

        // Reject while the outer layer is open, then submit a smaller frame.
        assert!(pack(&mut batch, &[layer(1), layer(10)], [128; 2]).is_err());
        assert!(pack(&mut batch, &nested, [0, 64]).is_err());
        pack(&mut batch, &[], [64, 32]).unwrap();
        assert!(batch.bytes.is_empty());
        assert!(batch.plan.targets.is_empty());
        assert_eq!(batch.plan.passes().len(), 1);
        assert_eq!(batch.plan.passes()[0].size, [64, 32]);
        assert_eq!(batch.plan.draw_calls(), 0);
        pack(&mut batch, &[quad(), quad()], [64, 32]).unwrap();
        assert_eq!(batch.plan.draw_calls(), 1);
        assert_eq!(batch.plan.passes()[0].draws[0].count, 2);

        pack(&mut batch, &nested, [128; 2]).unwrap();
        assert_eq!(batch.bytes, bytes);
        assert_eq!(batch.bytes.as_ptr(), instances);
        assert_eq!(batch.plan.targets.as_ptr(), targets);
        assert_eq!(batch.plan.passes().as_ptr(), passes);
        assert_eq!(batch.plan.passes().len(), draws.len());
        for (pass, (storage, expected)) in batch.plan.passes().iter().zip(draws) {
            assert_eq!(pass.draws.as_ptr(), storage);
            assert_eq!(pass.draws, expected);
        }
    }

    #[test]
    fn layer_crop_uses_all_transformed_corners_and_the_third_triangle_vertex() {
        use zest_core::geometry::Affine;
        let layer = Primitive::Layer {
            layer: zest_paint::Layer::opacity(0.5),
            count: 3,
        };
        let matrix =
            Affine::rotation(std::f64::consts::FRAC_PI_4).then(Affine::translation(60., 0.));
        let triangle = Primitive::Triangle(zest_paint::Triangle::new(
            [Point::new(1., 1.), Point::new(5., 1.), Point::new(150., 0.)],
            [1.; 4],
        ));
        let batch = prepare(
            [layer, Primitive::Transform(matrix), quad(), triangle].into_iter(),
            ScaleFactor::default(),
            256,
            256,
            4096,
        )
        .unwrap();
        assert_eq!(batch.plan.passes()[1].size, [143, 107]);
    }
    #[test]
    fn only_untransformed_solid_viewport_fills_avoid_the_shared_diagonal() {
        let shift = zest_core::geometry::Affine::translation(2., 1.);
        let partial = Primitive::Quad(Quad {
            bounds: Rect::from_xywh(0., 0., 99.75, 50.),
            color: [1.; 4],
        });
        let commands = [quad(), partial, Primitive::Transform(shift), quad()];
        let batch = prepare(
            commands.into_iter(),
            ScaleFactor::new(1.5).unwrap(),
            150,
            75,
            4096,
        )
        .unwrap();
        let words: Vec<_> = batch
            .bytes
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(f32::from_ne_bytes)
            .collect();
        let stride = INSTANCE_BYTES / 4;
        assert_eq!(words.len(), 4 * stride);
        assert_eq!(&words[0..6], &[-1., 1., -1., -3., 3., 1.]);
        assert_eq!(&words[8..12], &[0.5, 0.25, 0., 0.5]);
        assert_eq!(words[15], -3.);
        assert_eq!(words[stride + 15], 0.);
        assert_eq!(words[3 * stride + 15], 0.);
        assert!(words[3 * stride] > -1.);
        assert_eq!(batch.plan.draw_calls(), 1);
    }

    #[test]
    fn fractional_dpi_uv_and_premultiplied_layout() {
        let batch = prepare(
            [quad()].into_iter(),
            ScaleFactor::new(1.5).unwrap(),
            300,
            150,
            4096,
        )
        .unwrap();
        let floats: Vec<_> = batch
            .bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|v| f32::from_ne_bytes(*v))
            .collect();
        assert_eq!(batch.bytes.len(), INSTANCE_BYTES);
        assert_eq!(&floats[..4], &[-1.0, 1.0, 0.0, 0.0]);
        assert_eq!(&floats[4..8], &[0.0, 0.0, 1.0, 1.0]);
        assert_eq!(&floats[8..12], &[0.5, 0.25, 0.0, 0.5]);
        assert_eq!(&floats[12..], &[0.0; 10]);
    }
    #[test]
    fn solids_share_an_image_run_and_texture_changes_preserve_order() {
        let mut ids = ResourceArena::<ImageResource, _>::default();
        let id = ids.insert(());
        let id2 = ids.insert(());
        let image = Primitive::Image(Image::new(id, Rect::from_xywh(0.0, 0.0, 20.0, 20.0)));
        let other = Primitive::Image(Image::new(id2, Rect::from_xywh(0.0, 0.0, 20.0, 20.0)));
        let batch = prepare(
            [quad(), image, quad(), image, quad(), other, quad(), image].into_iter(),
            ScaleFactor::default(),
            100,
            100,
            4096,
        )
        .unwrap();
        assert_eq!(
            batch.plan.passes()[0].draws,
            [
                Draw {
                    source: Source::Texture(Some(id)),
                    first: 0,
                    count: 5
                },
                Draw {
                    source: Source::Texture(Some(id2)),
                    first: 5,
                    count: 2
                },
                Draw {
                    source: Source::Texture(Some(id)),
                    first: 7,
                    count: 1
                }
            ]
        );
        assert!(
            prepare(
                [quad(), quad()].into_iter(),
                ScaleFactor::default(),
                100,
                100,
                INSTANCE_BYTES as u64,
            )
            .is_err()
        );
        assert!(
            prepare([].into_iter(), ScaleFactor::default(), 100, 100, 0,)
                .unwrap()
                .bytes
                .is_empty()
        );
    }
    #[test]
    fn invalid_inputs_fail_before_gpu_access() {
        for value in [f32::NAN, f32::INFINITY, -0.1, 1.1] {
            let Primitive::Quad(mut q) = quad() else {
                unreachable!()
            };
            q.color[0] = value;
            assert!(
                prepare(
                    [Primitive::Quad(q)].into_iter(),
                    ScaleFactor::default(),
                    100,
                    100,
                    4096,
                )
                .is_err()
            );
        }
        assert!(prepare([quad()].into_iter(), ScaleFactor::default(), 0, 0, 4096,).is_err());
    }
}
