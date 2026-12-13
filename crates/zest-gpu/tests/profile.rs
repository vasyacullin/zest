use zest_core::geometry::{Rect, ScaleFactor};
use zest_gpu::{Quad, Renderer, RendererOptions};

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
}
