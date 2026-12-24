use zest_core::geometry::{Rect, ScaleFactor};
use zest_gpu::{Quad, Renderer, RendererOptions};
use zest_paint::DisplayList;

#[test]
#[ignore = "requires GPU"]
fn timed_capture() {
    let mut gpu = Renderer::headless(RendererOptions::default()).unwrap();
    eprintln!("GPU {}", gpu.adapter_name());
    let enabled = gpu.profile_gpu(true);
    let image = gpu
        .capture(
            Quad {
                bounds: Rect::from_xywh(0., 0., 16., 16.),
                color: [1., 0., 0., 1.],
            },
            ScaleFactor::default(),
            16,
            16,
        )
        .unwrap();
    assert_eq!(&image.rgba8[..4], &[255, 0, 0, 255]);
    let timing = gpu.gpu_timings();
    eprintln!("{timing:?}");
    assert_eq!(enabled, timing.is_some());
    if let Some(t) = timing {
        assert!(t.draw_ms.is_finite() && t.draw_ms >= 0.);
    }
    let layers = DisplayList::build(|p| {
        p.with_opacity(0.5, |p| {
            let bounds = Rect::from_xywh(4., 4., 8., 8.);
            p.quad(Quad {
                bounds,
                color: [1.; 4],
            })?;
            p.backdrop_blur(bounds, 0., 2.)
        })
    })
    .unwrap();
    gpu.capture_list(&layers, ScaleFactor::default(), 16, 16)
        .unwrap();
    assert_eq!(gpu.last_frame_stats().layer_count, 1);
    if let Some(first) = timing {
        let second = gpu.gpu_timings().unwrap();
        assert!(second.serial > first.serial);
        assert!(second.draw_ms.is_finite() && second.draw_ms >= 0.);
        assert!(second.upload_ms.is_none_or(|ms| ms.is_finite() && ms >= 0.));
    }
}
