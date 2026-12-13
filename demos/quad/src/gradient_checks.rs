use super::*;
use zest::paint::SrgbGradient;

// Interpolate unquantized corner weights on the CPU before compositing over
// white. The transparent stop has a strong tint to catch color bleeding.
pub(super) fn check(renderer: &mut Renderer) -> Result<(), Box<dyn std::error::Error>> {
    let bounds = Rect::from_xywh(0., 0., 64., 48.);
    let clip = Rect::from_xywh(8., 4., 44., 40.);
    let mut worst = 0;
    for corners in [
        [
            [255; 4],
            [32, 255, 177, 255],
            [0, 0, 0, 255],
            [0, 0, 0, 255],
        ],
        [
            [1, 7, 253, 199],
            [255, 0, 255, 0],
            [128, 0, 0, 40],
            [0, 164, 255, 255],
        ],
    ] {
        let list = DisplayList::build(|p| {
            p.quad(Quad {
                bounds,
                color: [1.; 4],
            })?;
            p.with_clip(clip, |p| {
                p.srgb_gradient(SrgbGradient::new(bounds, corners))
            })
        })?;
        for dpi in [1., 1.25, 1.5, 2.] {
            let image = renderer.capture_list(
                &list,
                ScaleFactor::new(dpi)?,
                (64. * dpi) as u32,
                (48. * dpi) as u32,
            )?;
            assert_eq!(renderer.last_frame_stats().draw_calls, 1);
            assert_eq!(
                renderer.last_frame_stats().uploaded_bytes,
                2 * zest::gpu::FrameStats::INSTANCE_BYTES
            );
            for y in 0..image.height {
                for x in 0..image.width {
                    let p = Point::new((f64::from(x) + 0.5) / dpi, (f64::from(y) + 0.5) / dpi);
                    let pixel = ((y * image.width + x) * 4) as usize;
                    let actual = &image.rgba8[pixel..pixel + 4];
                    if !clip.contains(p) {
                        assert_eq!(actual, [255; 4]);
                        continue;
                    }
                    let (u, v) = (p.x / 64., p.y / 48.);
                    let weights = [(1. - u) * (1. - v), u * (1. - v), (1. - u) * v, u * v];
                    let mut sum = [0.0; 3];
                    let mut alpha = 0.;
                    for (stop, weight) in corners.iter().zip(weights) {
                        let a = weight * f64::from(stop[3]) / 255.;
                        alpha += a;
                        for i in 0..3 {
                            sum[i] += f64::from(stop[i]) * a / 255.;
                        }
                    }
                    for (byte, value) in actual.iter().zip(sum) {
                        let c = value / alpha;
                        let linear = if c < 0.04045 {
                            c / 12.92
                        } else {
                            ((c + 0.055) / 1.055).powf(2.4)
                        };
                        let mixed = 1. - alpha + alpha * linear;
                        let srgb = if mixed <= 0.0031308 {
                            12.92 * mixed
                        } else {
                            1.055 * mixed.powf(1. / 2.4) - 0.055
                        };
                        let expected = (255. * srgb).round() as u8;
                        worst = worst.max(byte.abs_diff(expected));
                        assert!(
                            worst <= 2,
                            "sRGB at {dpi}x ({x}, {y}): {byte} vs {expected}"
                        );
                    }
                    assert_eq!(actual[3], 255);
                }
            }
        }
    }
    println!(
        "sRGB interpolation and alpha matched at four scales. Max channel difference {worst}/255."
    );
    Ok(())
}
