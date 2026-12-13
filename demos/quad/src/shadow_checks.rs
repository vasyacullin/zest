//! Compare the shader with a CPU integral over the entire silhouette, including
//! clipped penumbrae, small casters and radii large relative to the filter.
use super::*;
use zest::paint::Shadow;

fn cumulative(value: f64) -> f64 {
    let u = (0.5 + value * 0.5).clamp(0., 1.);
    u.powi(3) * (10. - 15. * u + 6. * u * u)
}

fn reference(x: f64, y: f64, w: f64, h: f64, radius: f64, blur: f64) -> f64 {
    let a = (-h).max(y - blur);
    let b = h.min(y + blur);
    if a >= b || x.abs() >= w + blur {
        return 0.;
    }
    // Dense midpoint rule along y. Integrate x exactly for every slice.
    let step = (b - a) / 128.;
    let mut sum = 0.;
    for i in 0..128 {
        let v = a + (f64::from(i) + 0.5) * step;
        let dy = (v.abs() - h + radius).max(0.);
        let width = w - radius + (radius * radius - dy * dy).max(0.).sqrt();
        let coverage = cumulative((width - x) / blur) - cumulative((-width - x) / blur);
        sum += coverage * (1. - ((v - y) / blur).powi(2)).powi(2);
    }
    sum * (15. / 16.) * step / blur
}

pub(super) fn check(renderer: &mut Renderer) -> Result<(), Box<dyn std::error::Error>> {
    let mut worst = 0;
    for (w, h, radius, blur) in [
        (15., 10., 0., 7.),
        (15., 10., 7., 8.),
        (11., 11., 11., 2.),
        (3., 2., 2., 12.),
    ] {
        let caster = Rect::from_xywh(30. - w, 24. - h, w * 2., h * 2.);
        let shadow = Shadow::new(blur as f32, [0., 0.5, 1., 0.75]).offset(3.25, -1.75);
        let clip = Rect::from_xywh(0., 0., 44., 48.);
        let list = DisplayList::build(|p| {
            p.quad(Quad {
                bounds: Rect::from_xywh(0., 0., 64., 48.),
                color: [1.; 4],
            })?;
            p.with_clip(clip, |p| p.shadow(caster, radius as f32, shadow))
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
                    let px = (f64::from(x) + 0.5) / dpi;
                    let py = (f64::from(y) + 0.5) / dpi;
                    let alpha = if px < 44. {
                        0.75 * reference(px - 33.25, py - 22.25, w, h, radius, blur)
                    } else {
                        0.
                    };
                    let offset = ((y * image.width + x) * 4) as usize;
                    let pixel = &image.rgba8[offset..offset + 4];
                    let encode = |v: f64| ((1.055 * v.powf(1. / 2.4) - 0.055) * 255.).round() as u8;
                    let expected = [encode(1. - alpha), encode(1. - alpha * 0.5), 255, 255];
                    for (&actual, value) in pixel.iter().zip(expected) {
                        worst = worst.max(actual.abs_diff(value));
                        assert!(
                            worst <= 2,
                            "shadow at {dpi}x ({x}, {y}), radius {radius}, blur {blur}: {pixel:?} vs {expected:?}"
                        );
                    }
                }
            }
        }
    }
    println!(
        "Soft shadows matched CPU integration at four scales. Max channel difference {worst}/255."
    );
    Ok(())
}
