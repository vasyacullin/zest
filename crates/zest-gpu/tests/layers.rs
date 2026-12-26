use zest_core::geometry::{Affine, Point, Rect, ScaleFactor};
use zest_gpu::{Backend, Capture, FrameStats, Renderer, RendererOptions};
use zest_paint::{DisplayList, Gradient, Image, Layer, Quad, RoundedClip};

const BLACK: [f32; 4] = [0., 0., 0., 1.];
const RED: [f32; 4] = [1., 0., 0., 1.];
const GREEN: [f32; 4] = [0., 1., 0., 1.];
const BLUE: [f32; 4] = [0., 0., 1., 1.];

fn quad(x: f64, y: f64, w: f64, h: f64, color: [f32; 4]) -> Quad {
    Quad {
        bounds: Rect::from_xywh(x, y, w, h),
        color,
    }
}

fn background() -> Quad {
    quad(0., 0., 128., 96., BLACK)
}

fn pixel(image: &Capture, x: u32, y: u32) -> [u8; 4] {
    let offset = ((image.width * y + x) * 4) as usize;
    image.rgba8[offset..offset + 4].try_into().unwrap()
}

fn srgb(color: f32) -> u8 {
    let c = if color <= 0.0031308 {
        color * 12.92
    } else {
        1.055 * color.powf(1. / 2.4) - 0.055
    };
    (255. * c).round() as u8
}

fn expect(image: &Capture, x: u32, y: u32, color: [f32; 3]) {
    let [r, g, b] = color.map(srgb);
    let expected = [r, g, b, 255];
    let actual = pixel(image, x, y);
    assert!(
        actual.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 2),
        "pixel ({x}, {y}) {actual:?}, expected {expected:?}"
    );
}

fn check_overlaps(gpu: &mut Renderer) {
    let list = DisplayList::build(|p| {
        p.quad(background())?;
        p.with_opacity(0.5, |p| {
            p.quad(quad(16., 12., 24., 24., RED))?;
            p.quad(quad(32., 12., 24., 24., BLUE))?;
            p.with_opacity(0.5, |p| p.quad(quad(40., 16., 12., 12., GREEN)))
        })?;
        p.quad(quad(20., 16., 4., 4., GREEN))
    })
    .unwrap();
    let image = gpu
        .capture_list(&list, ScaleFactor::default(), 128, 96)
        .unwrap();
    let stats = gpu.last_frame_stats();
    assert_eq!(stats.layer_count, 2);
    assert_eq!(stats.layer_reuses, 0);
    assert_eq!(stats.draw_calls, 6);
    assert_eq!(
        stats.uploaded_bytes,
        list.len() as u64 * FrameStats::INSTANCE_BYTES
    );
    assert!((40 * 24 + 12 * 12) * 4 <= stats.layer_bytes);
    assert!(stats.layer_bytes <= (42 * 26 + 14 * 14) * 4);
    expect(&image, 18, 18, [0.5, 0., 0.]);
    expect(&image, 21, 18, [0., 1., 0.]);
    expect(&image, 34, 18, [0., 0., 0.5]);
    expect(&image, 45, 18, [0., 0.25, 0.25]);
    expect(&image, 56, 18, [0.; 3]);
    let repeated = gpu
        .capture_list(&list, ScaleFactor::default(), 128, 96)
        .unwrap();
    assert_eq!(gpu.last_frame_stats().layer_reuses, 2);
    assert_eq!(image.rgba8, repeated.rgba8);
    let live = gpu
        .prepare_bundle_list(&list, ScaleFactor::default(), 128, 96)
        .unwrap();
    assert_eq!(live.prepass_count(), 2);
    gpu.bundle_list(&list, ScaleFactor::default(), 128, 96)
        .unwrap();
    gpu.trim_memory().unwrap();
    assert_eq!(
        gpu.capture_list(&list, ScaleFactor::default(), 128, 96)
            .unwrap()
            .rgba8,
        image.rgba8
    );
    assert_eq!(gpu.last_frame_stats().layer_reuses, 0);
}

fn check_filters_and_images(gpu: &mut Renderer) {
    let id = gpu.upload_rgba8(1, 1, &[255, 0, 0, 128]).unwrap();
    let list = DisplayList::build(|p| {
        p.quad(background())?;
        let layer = Layer::opacity(0.75)
            .saturation(0.)
            .brightness(2.)
            .contrast(0.5);
        p.with_layer(layer, |p| {
            p.image(Image::new(id, Rect::from_xywh(18., 12., 16., 32.)))?;
            p.quad(quad(48., 12., 8., 16., BLUE))
        })?;
        p.with_layer(Layer::default().saturation(2.), |p| {
            p.quad(quad(68., 12., 12., 20., [1., 0.125, 0., 0.5]))
        })
    })
    .unwrap();
    let image = gpu
        .capture_list(&list, ScaleFactor::default(), 128, 96)
        .unwrap();
    expect(&image, 26, 14, [(0.2126 + 0.25) * 0.75 * 128. / 255.; 3]);
    expect(&image, 41, 20, [0.; 3]);
    expect(&image, 54, 20, [(0.0722 + 0.25) * 0.75; 3]);
    expect(&image, 72, 20, [0.5, 0., 0.]);
    assert!(gpu.remove_image(id).unwrap());
    assert!(
        gpu.capture_list(&list, ScaleFactor::default(), 128, 96)
            .is_err()
    );
    // Stale texture handles in unused layer passes must not poison later frames.
    let empty = DisplayList::build(|_| Ok(())).unwrap();
    let clear = gpu
        .capture_list(&empty, ScaleFactor::default(), 32, 16)
        .unwrap();
    assert_eq!(gpu.last_frame_stats().draw_calls, 0);
    assert_eq!(gpu.last_frame_stats().uploaded_bytes, 0);
    assert_eq!(gpu.last_frame_stats().layer_count, 0);
    assert_eq!(pixel(&clear, 0, 0), pixel(&clear, 31, 15));
    let hidden = DisplayList::build(|p| {
        p.quad(background())?;
        p.with_opacity(0., |p| p.image(Image::new(id, background().bounds)))?;
        p.with_opacity(1., |p| p.quad(quad(4., 4., 8., 8., RED)))?;
        p.with_opacity(0.5, |p| p.quad(quad(-10., -10., 4., 4., RED)))
    })
    .unwrap();
    let image = gpu
        .capture_list(&hidden, ScaleFactor::default(), 128, 96)
        .unwrap();
    expect(&image, 6, 6, [1., 0., 0.]);
    assert_eq!(gpu.last_frame_stats().layer_count, 0);
    assert_eq!(gpu.last_frame_stats().layer_bytes, 0);
}

fn check_clips_and_gradient(gpu: &mut Renderer) {
    let bounds = Rect::from_xywh(20., 12., 80., 56.);
    let gradient = Gradient::linear([0., 0.], [1., 0.], [(0., RED), (1., BLUE)]);
    let scene = |repeat| {
        DisplayList::build(|p| {
            p.quad(background())?;
            p.with_rounded_clip(bounds, 16., |p| {
                p.with_opacity(0.5, |p| {
                    if repeat {
                        p.quad(Quad {
                            bounds,
                            color: GREEN,
                        })?;
                    }
                    p.fill_gradient(bounds, 0., &gradient)
                })
            })?;
            p.with_opacity(0.5, |p| {
                p.set_transform(Affine::translation(60., 68.))?;
                let inner = Rect::from_xywh(0., 0., 40., 24.);
                p.with_rounded_clip(inner, 10., |p| p.fill_gradient(inner, 0., &gradient))
            })
        })
        .unwrap()
    };
    for dpi in [1., 1.25, 1.5, 2.] {
        let scale = ScaleFactor::new(dpi).unwrap();
        let w = (128. * dpi) as u32;
        let h = (96. * dpi) as u32;
        let single = gpu.capture_list(&scene(false), scale, w, h).unwrap();
        let double = gpu.capture_list(&scene(true), scale, w, h).unwrap();
        assert_eq!(single.rgba8, double.rgba8, "external mask at {dpi}x");
        for (x0, y, width) in [(20., 40., 80.), (60., 80., 40.)] {
            for x in (x0 * dpi) as u32..((x0 + width) * dpi) as u32 {
                let t = (((f64::from(x) + 0.5) / dpi - x0) / width) as f32;
                expect(&single, x, (y * dpi) as u32, [(1. - t) * 0.5, 0., t * 0.5]);
            }
        }
        expect(&single, (60. * dpi) as u32, (68. * dpi) as u32, [0.; 3]);
        expect(&single, (20. * dpi) as u32, (12. * dpi) as u32, [0.; 3]);
    }
}

fn check_screen_rectangles(gpu: &mut Renderer) {
    let local = quad(0., 0., 80., 80., RED);
    let screen = Rect::from_xywh(44., 12., 36., 64.);
    let masks = [
        RoundedClip::new(Rect::from_xywh(32., 16., 40., 64.), 0.),
        RoundedClip::new(Rect::from_xywh(20., 28., 64., 32.), 0.),
    ];
    let rotated = Affine::rotation(std::f64::consts::FRAC_PI_2).then(Affine::translation(96., 8.));
    for (transform, opacity) in [(Affine::translation(16., 8.), 1.), (rotated, 0.5)] {
        let list = DisplayList::build(|p| {
            p.quad(background())?;
            p.set_transform(transform)?;
            p.with_screen_clips(local.bounds, screen, &masks, |p| {
                p.with_opacity(opacity, |p| p.quad(local))
            })
        })
        .unwrap();
        for dpi in [1., 1.25] {
            let scale = ScaleFactor::new(dpi).unwrap();
            let (w, h) = ((128. * dpi) as u32, (96. * dpi) as u32);
            let image = gpu.capture_list(&list, scale, w, h).unwrap();
            for y in 0..h {
                for x in 0..w {
                    let center = Point::new((f64::from(x) + 0.5) / dpi, (f64::from(y) + 0.5) / dpi);
                    let visible =
                        screen.contains(center) && masks.iter().all(|mask| mask.contains(center));
                    expect(&image, x, y, [if visible { opacity } else { 0. }, 0., 0.]);
                }
            }
        }
    }
}

fn check_blur_order(gpu: &mut Renderer) {
    let list = DisplayList::build(|p| {
        p.quad(background())?;
        p.quad(quad(0., 0., 64., 40., RED))?;
        // An isolated layer starts transparent even if the parent is red.
        p.with_opacity(0.5, |p| {
            p.backdrop_blur(Rect::from_xywh(20., 4., 88., 34.), 0., 12.)
        })?;
        p.with_opacity(0.5, |p| {
            p.quad(quad(32., 48., 32., 40., BLUE))?;
            p.backdrop_blur(Rect::from_xywh(24., 46., 80., 44.), 0., 12.)
        })?;
        p.backdrop_blur(Rect::from_xywh(12., 74., 96., 8.), 0., 12.)
    })
    .unwrap();
    let image = gpu
        .capture_list(&list, ScaleFactor::default(), 128, 96)
        .unwrap();
    expect(&image, 63, 20, [1., 0., 0.]);
    expect(&image, 64, 20, [0.; 3]);
    expect(&image, 48, 60, [0., 0., 0.5]);
    let blur = pixel(&image, 65, 60);
    assert!(
        blur[2] > 50 && blur[2] < 188 && blur[0] == 0 && blur[1] == 0,
        "{blur:?}"
    );
    expect(&image, 90, 60, [0.; 3]);
    assert!(pixel(&image, 77, 78)[2] > 0);
    let live = gpu
        .prepare_bundle_list(&list, ScaleFactor::default(), 128, 96)
        .unwrap();
    assert_eq!(live.prepass_count(), 5);
    gpu.bundle_list(&list, ScaleFactor::default(), 128, 96)
        .unwrap();
}

fn check_rotated_mesh(gpu: &mut Renderer) {
    let scene = |grouped| {
        DisplayList::build(|p| {
            p.quad(background())?;
            p.set_transform(Affine::rotation(0.68).then(Affine::translation(52., 8.)))?;
            let [a, b, c, d] =
                [(0., 0.), (67., 0.), (67., 38.), (0., 38.)].map(|(x, y)| Point::new(x, y));
            let faces = [[a, b, c], [a, c, d]];
            if grouped {
                p.with_opacity(0.5, |p| p.fill_triangles(faces, RED))
            } else {
                p.fill_triangles(faces, [1., 0., 0., 0.5])
            }
        })
        .unwrap()
    };
    let scale = ScaleFactor::new(1.25).unwrap();
    let reference = gpu.capture_list(&scene(false), scale, 160, 120).unwrap();
    let actual = gpu.capture_list(&scene(true), scale, 160, 120).unwrap();
    let mut covered = 0;
    for (i, (&a, &b)) in reference.rgba8.iter().zip(&actual.rgba8).enumerate() {
        if i % 4 == 0 && a > 0 {
            covered += 1;
        }
        assert!(a.abs_diff(b) <= 2, "at channel {i}: {a} vs {b}");
    }
    assert!(covered > 3800);
}

fn check_viewport_fills(gpu: &mut Renderer) {
    // The 150% DPI journal used to show a short diagonal of background
    // samples around (109, 1028) when replayed with 4x MSAA on DX12.
    let scale = ScaleFactor::new(1.5).unwrap();
    let full = |color| quad(0., 0., 390., 844., color);
    let solid = DisplayList::build(|p| {
        p.quad(full(BLUE))?;
        p.quad(full(RED))?;
        p.quad(quad(0., 0., 10., 10., GREEN))
    })
    .unwrap();
    let masked = DisplayList::build(|p| {
        p.quad(full(BLACK))?;
        p.with_rounded_clip(full(BLACK).bounds, 32., |p| {
            p.with_opacity(0.5, |p| p.quad(full(RED)))
        })?;
        p.with_clip(Rect::from_xywh(0., 0., 12., 10.), |p| p.quad(full(GREEN)))
    })
    .unwrap();
    for _ in 0..2 {
        let image = gpu.capture_list(&solid, scale, 585, 1266).unwrap();
        assert_eq!(gpu.last_frame_stats().draw_calls, 1);
        assert_eq!(
            gpu.last_frame_stats().uploaded_bytes,
            3 * FrameStats::INSTANCE_BYTES
        );
        expect(&image, 1, 1, [0., 1., 0.]);
        for pixel in image.rgba8.as_chunks::<4>().0.iter().skip(15 * 585) {
            assert_eq!(*pixel, [255, 0, 0, 255]);
        }
        let image = gpu.capture_list(&masked, scale, 585, 1266).unwrap();
        expect(&image, 1, 1, [0., 1., 0.]);
        expect(&image, 584, 1265, [0.; 3]);
        expect(&image, 109, 1028, [0.5, 0., 0.]);
        expect(&image, 520, 1100, [0.5, 0., 0.]);
        gpu.trim_memory().unwrap();
    }
}

fn check(backend: Backend, sample_count: u32) {
    let mut gpu = Renderer::headless(RendererOptions {
        backend,
        sample_count,
        ..Default::default()
    })
    .unwrap();
    check_overlaps(&mut gpu);
    check_filters_and_images(&mut gpu);
    check_clips_and_gradient(&mut gpu);
    check_screen_rectangles(&mut gpu);
    check_blur_order(&mut gpu);
    check_rotated_mesh(&mut gpu);
    check_viewport_fills(&mut gpu);
}

#[test]
#[ignore = "requires GPU"]
fn layer_pixels() {
    check(Backend::Auto, 1);
    check(Backend::Auto, 4);
}

#[cfg(target_os = "windows")]
#[test]
#[ignore = "requires Vulkan on Windows"]
fn layer_pixels_on_vulkan() {
    check(Backend::Vulkan, 1);
    check(Backend::Vulkan, 4);
}
