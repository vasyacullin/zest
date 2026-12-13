#![cfg(feature = "shaders")]
use zest_gpu::{FrameRenderer, Material, Renderer, RendererOptions};
use zest_widgets::prelude::*;
#[test]
#[ignore = "requires GPU"]
fn wesl_image() {
    let mut gpu = FrameRenderer::new(Renderer::headless(RendererOptions::default()).unwrap());
    let mut ctx = Context::new();
    assert!(Material::new(&mut gpu, "invalid", 8, 8).is_err());
    let shader = Material::new(
        &mut gpu,
        "fn material(uv:vec2<f32>,params:vec4<f32>)->vec4<f32>{return vec4(params.x,uv.y,0.,1.);}",
        32,
        32,
    )
    .unwrap();
    let frame = ctx
        .frame(FrameInput::new(96., 96.), |ui| {
            ui.add(shader.render(&gpu, [1., 0., 0., 0.]).unwrap());
        })
        .unwrap();
    let pixels = gpu.capture(&frame).unwrap();
    let at = |y: usize| &pixels.rgba8[(y * 96 + 30) * 4..(y * 96 + 30) * 4 + 3];
    assert_eq!(at(24)[0], 255);
    assert!(at(24)[1] < at(47)[1]);
    assert!(shader.remove(&mut gpu).unwrap());
}
