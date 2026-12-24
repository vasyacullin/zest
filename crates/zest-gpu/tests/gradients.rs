use zest_core::geometry::{Affine, Point, Rect, ScaleFactor};
use zest_gpu::{Backend, Capture, FrameStats, Renderer, RendererOptions};
use zest_paint::{DisplayList, Gradient, GradientSpread, Quad};

const RED: [f32; 4] = [1., 0., 0., 1.];
const GREEN: [f32; 4] = [0., 1., 0., 1.];
const BLUE: [f32; 4] = [0., 0., 1., 1.];

fn pixel(image: &Capture, x: u32, y: u32) -> [u8; 4] {
    let start = ((image.width * y + x) * 4) as usize;
    image.rgba8[start..start + 4].try_into().unwrap()
}

fn over_white([r, g, b, a]: [f32; 4]) -> [u8; 4] {
    let [r, g, b] = [r, g, b].map(|c| {
        let mixed = (1. - a) + c * a;
        let srgb = if mixed <= 0.0031308 {
            12.92 * mixed
        } else {
            1.055 * mixed.powf(1. / 2.4) - 0.055
        };
        (255. * srgb).round() as u8
    });
    [r, g, b, 255]
}

fn linear(byte: u8) -> f32 {
    let c = f32::from(byte) / 255.;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn check_ramps(gpu: &mut Renderer, middle: [f32; 4]) {
    let stops = [(0.04, RED), (0.41, middle), (0.75, BLUE), (0.9, RED)];
    let ramps = [
        Gradient::linear([0.25, 0.], [0.5, 0.5], stops).spread(GradientSpread::Repeat),
        Gradient::angled(std::f32::consts::FRAC_PI_4, stops),
        Gradient::radial([0.25, 0.5], [0.25, 0.375], stops).spread(GradientSpread::Reflect),
        Gradient::conic([0.5, 0.5], -std::f32::consts::FRAC_PI_2, stops),
    ];
    let list = DisplayList::build(|p| {
        p.quad(Quad {
            bounds: Rect::from_xywh(0., 0., 80., 160.),
            color: [1.; 4],
        })?;
        for (row, fill) in ramps.iter().enumerate() {
            let y = row as f64 * 40.;
            let crop = Rect::from_xywh(8., y + 4., 68., 32.);
            p.with_clip(crop, |p| {
                p.fill_gradient(Rect::from_xywh(0., y, 80., 40.), 0., fill)
            })?;
        }
        Ok(())
    })
    .unwrap();
    for dpi in [1., 1.25, 1.5, 2.] {
        let scale = ScaleFactor::new(dpi).unwrap();
        let (w, h) = ((80. * dpi) as u32, (160. * dpi) as u32);
        let image = gpu.capture_list(&list, scale, w, h).unwrap();
        let stats = gpu.last_frame_stats();
        assert_eq!(stats.quads, 5);
        assert_eq!(stats.draw_calls, 1);
        assert_eq!(stats.uploaded_bytes, 5 * FrameStats::INSTANCE_BYTES);
        assert_eq!(stats.gradient_bytes, 4 * (4 + 4 * 20));
        for y in 0..h {
            let row = (y / (h / 4)) as usize;
            let v = (f64::from(y % (h / 4)) + 0.5) / dpi;
            for x in 0..w {
                let u = (f64::from(x) + 0.5) / dpi;
                let actual = pixel(&image, x, y);
                if !(8.0..76.0).contains(&u) || !(4.0..36.0).contains(&v) {
                    assert_eq!(actual, [255; 4], "outside the crop at {x} {y}");
                    continue;
                }
                let t = match row {
                    0 => (u - 20. + v) / 40.,
                    1 => (u + v) / 120.,
                    2 => ((u - 20.) / 20.).hypot((v - 20.) / 15.),
                    _ => ((v - 20.).atan2(u - 40.) / std::f64::consts::TAU + 0.25).rem_euclid(1.),
                };
                let sample = ramps[row].sample(t as f32).unwrap();
                let expected = over_white(sample);
                // Near black, rounding the alpha of an RGBA8 blend in linear
                // light can change several encoded sRGB levels. Keep the
                // stricter sRGB bound for every opaque pixel.
                assert!(
                    actual[3] == 255
                        && actual.iter().zip(expected).all(|(&a, b)| {
                            a.abs_diff(b) <= 2
                                || (sample[3] < 1. && (linear(a) - linear(b)).abs() <= 1. / 255.)
                        }),
                    "row {row} at {x} {y}, {dpi}x MSAA {}, t={t}: {actual:?} vs {expected:?}",
                    gpu.sample_count()
                );
            }
        }
    }
}

fn check_triangles(gpu: &mut Renderer) {
    let bounds = Rect::from_xywh(0., 0., 64., 48.);
    let crop = Rect::from_xywh(8., 4., 48., 40.);
    let stops = [(0., RED), (0.3, GREEN), (0.65, BLUE), (1., RED)];
    for gradient in [
        Gradient::angled(0.7, stops),
        Gradient::radial([0.4, 0.7], [0.4, 0.3], stops).spread(GradientSpread::Reflect),
        Gradient::conic([0.5, 0.25], 1., stops),
    ] {
        let render = |gpu: &mut Renderer, triangulated| {
            let list = DisplayList::build(|p| {
                p.quad(Quad {
                    bounds: Rect::from_xywh(0., 0., 64., 64.),
                    color: [1.; 4],
                })?;
                p.set_transform(Affine::new([0., 1., -1., 0., 56., 0.]))?;
                p.with_clip(crop, |p| {
                    if triangulated {
                        // A single triangle clipped to a rectangle becomes
                        // two triangles with the opposite internal diagonal.
                        p.triangle_gradient(
                            [
                                Point::new(-128., -128.),
                                Point::new(256., -128.),
                                Point::new(-128., 256.),
                            ],
                            bounds,
                            &gradient,
                        )
                    } else {
                        p.fill_gradient(bounds, 0., &gradient)
                    }
                })
            })
            .unwrap();
            assert_eq!(list.gradients().len(), 1);
            assert_eq!(list.len(), if triangulated { 4 } else { 3 });
            let image = gpu
                .capture_list(&list, ScaleFactor::new(1.5).unwrap(), 96, 96)
                .unwrap();
            let stats = gpu.last_frame_stats();
            assert_eq!(stats.draw_calls, 1);
            assert_eq!(stats.gradient_bytes, 4 + 20 * 4);
            image
        };
        let reference = render(gpu, false);
        let triangles = render(gpu, true);
        assert_ne!(pixel(&reference, 48, 48), [255; 4]);
        assert_eq!(pixel(&triangles, 8, 8), [255; 4]);
        for (i, (a, b)) in reference.rgba8.iter().zip(&triangles.rgba8).enumerate() {
            assert!(
                a.abs_diff(*b) <= 1,
                "{:?} at byte {i}: {a} vs {b}",
                gradient.kind
            );
        }
    }
}

fn check_affine(gpu: &mut Renderer) {
    // Mirror, shear and scale differently along the axes. Map sampled
    // pixels back into the original box for an independent color reference.
    let transform = Affine::new([-1.25, 0.25, 0.375, 1.5, 80., 8.]);
    let inverse = transform.inverse().unwrap();
    let bounds = Rect::from_xywh(4., 3., 48., 32.);
    let scale = ScaleFactor::new(1.25).unwrap();
    let stops = [(0., RED), (0.35, GREEN), (0.7, BLUE), (1., RED)];
    let fills = [
        Gradient::linear([0.25, 0.], [0.75, 0.5], stops),
        Gradient::angled(-std::f32::consts::FRAC_PI_4, stops),
        Gradient::radial([0.25, 0.5], [0.5, 0.25], stops).spread(GradientSpread::Repeat),
        Gradient::conic([0.5, 0.5], 0.7, stops),
    ];
    for (i, fill) in fills.iter().enumerate() {
        let list = DisplayList::build(|p| {
            p.set_transform(transform)?;
            p.fill_gradient(bounds, 0., fill)
        })
        .unwrap();
        let image = gpu.capture_list(&list, scale, 120, 100).unwrap();
        let mut checked = 0;
        for y in 0..image.height {
            for x in 0..image.width {
                let p = inverse.map(Point::new(
                    (f64::from(x) + 0.5) / scale.get(),
                    (f64::from(y) + 0.5) / scale.get(),
                ));
                let u = p.x - bounds.origin.x;
                let v = p.y - bounds.origin.y;
                // Exclude the outermost pixel where sample coverage varies.
                if !(1.0..47.0).contains(&u) || !(1.0..31.0).contains(&v) {
                    continue;
                }
                let t = match i {
                    0 => ((u - 12.) * 24. + v * 16.) / (24. * 24. + 16. * 16.),
                    1 => (u + 32. - v) / 80.,
                    2 => ((u - 12.) / 24.).hypot((v - 16.) / 8.),
                    _ => (((v - 16.).atan2(u - 24.) - 0.7) / std::f64::consts::TAU).rem_euclid(1.),
                };
                let expected = over_white(fill.sample(t as f32).unwrap());
                let actual = pixel(&image, x, y);
                assert!(
                    actual
                        .into_iter()
                        .zip(expected)
                        .all(|(a, b)| a.abs_diff(b) <= 2),
                    "{:?} at {x} {y}: {actual:?} vs {expected:?}",
                    fill.kind
                );
                checked += 1;
            }
        }
        assert!(checked > 3000);
    }
}

fn check(backend: Backend, sample_count: u32) {
    let mut gpu = Renderer::headless(RendererOptions {
        backend,
        sample_count,
        ..Default::default()
    })
    .unwrap();
    // Opaque white and transparent green over white must agree. Straight
    // interpolation would cause a green fringe around the middle stop.
    check_ramps(&mut gpu, [1.; 4]);
    check_ramps(&mut gpu, [0., 1., 0., 0.]);
    check_triangles(&mut gpu);
    check_affine(&mut gpu);

    // The pixel centers next to x=8 are exactly ±0.2 of the 2.5px ramp.
    // Reflect must preserve the tie at this non-binary hard stop.
    for (offset, expected) in [
        (0.2_f32, [0, 0, 255, 255]),
        (0.2_f32.next_up(), [255, 0, 0, 255]),
    ] {
        let edge = Gradient::linear([0.25, 0.], [0.328125, 0.], [(offset, RED), (offset, BLUE)])
            .spread(GradientSpread::Reflect);
        let list =
            DisplayList::build(|p| p.fill_gradient(Rect::from_xywh(0., 0., 32., 16.), 0., &edge))
                .unwrap();
        let image = gpu
            .capture_list(&list, ScaleFactor::default(), 32, 16)
            .unwrap();
        for x in [7, 8] {
            assert_eq!(
                pixel(&image, x, 8),
                expected,
                "x={x}, t={offset}, samples {}",
                gpu.sample_count()
            );
        }
    }

    // Multiple equal offsets produce a single hard edge. Verify its order
    // after a transform and in the presence of a rounded ancestor clip.
    let hard = Gradient::linear(
        [0., 0.],
        [1., 0.],
        [(0., RED), (0.5, RED), (0.5, GREEN), (0.5, BLUE), (1., BLUE)],
    );
    let bounds = Rect::from_xywh(0., 0., 80., 40.);
    let masked = DisplayList::build(|p| {
        p.quad(Quad {
            bounds,
            color: [1.; 4],
        })?;
        p.with_rounded_clip(bounds, 16., |p| {
            p.set_transform(Affine::translation(8., 0.))?;
            p.fill_gradient(Rect::from_xywh(0., 0., 72., 40.), 8., &hard)
        })
    })
    .unwrap();
    let scale = ScaleFactor::default();
    let image = gpu.capture_list(&masked, scale, 80, 40).unwrap();
    assert_eq!(pixel(&image, 43, 20), [255, 0, 0, 255]);
    assert_eq!(pixel(&image, 44, 20), [0, 0, 255, 255]);
    assert_eq!(pixel(&image, 8, 0), [255; 4]);
    assert_eq!(pixel(&image, 79, 0), [255; 4]);
    assert_eq!(pixel(&image, 75, 20), [0, 0, 255, 255]);
    gpu.bundle_list(&masked, scale, 80, 40).unwrap();
    gpu.trim_memory().unwrap();
    assert_eq!(
        gpu.capture_list(&masked, scale, 80, 40).unwrap().rgba8,
        image.rgba8
    );
}

#[test]
#[ignore = "requires GPU"]
fn gradient_pixels_match_cpu_at_fractional_dpi() {
    check(Backend::Auto, 1);
    check(Backend::Auto, 4);
}

#[cfg(target_os = "windows")]
#[test]
#[ignore = "requires Vulkan on Windows"]
fn gradient_pixels_on_vulkan() {
    check(Backend::Vulkan, 1);
    check(Backend::Vulkan, 4);
}
