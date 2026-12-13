#![cfg(feature = "widgets")]
use std::f64::consts::FRAC_PI_2;
use zest_gpu::{FrameRenderer, Renderer, RendererOptions};
use zest_widgets::prelude::*;

#[test]
#[ignore = "requires GPU"]
fn nested_masks_and_offscreen_translations_match_hit_testing() {
    let mut gpu = FrameRenderer::new(Renderer::headless(RendererOptions::default()).unwrap());
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill().background(Color::BLACK);
    let mut child = None;
    let frame = ctx
        .frame(FrameInput::new(250., 200.), |ui| {
            ui.panel(
                Panel::column()
                    .absolute(40., 80.)
                    .width(160.)
                    .height(40.)
                    .clip_rounded(18.)
                    .rotate(FRAC_PI_2),
                |ui| {
                    ui.panel(
                        Panel::column()
                            .absolute(-20., -80.)
                            .width(200.)
                            .height(200.)
                            .rotate(-FRAC_PI_2),
                        |ui| {
                            child = Some(
                                ui.add(Button::new("").bg(Color::WHITE).width(200.).height(200.))
                                    .id,
                            );
                        },
                    );
                },
            );
            ui.panel(
                Panel::column()
                    .absolute(-80., 10.)
                    .width(50.)
                    .height(30.)
                    .transform(Affine::translation(100., 0.))
                    .background(Color::WHITE),
                |_| {},
            );
        })
        .unwrap();
    let image = gpu.capture(&frame).unwrap();
    let child = child.unwrap();
    let lit = |x: usize, y: usize| image.rgba8[4 * (y * 250 + x)] > 140;
    assert!(
        lit(32, 20),
        "translated content was culled before applying the transform"
    );
    for (x, y, visible) in [
        (119, 40, true),
        (119, 136, true),
        (102, 22, false),
        (77, 100, false),
        (121, 190, false),
    ] {
        assert_eq!(lit(x, y), visible, "pixel {x} {y}");
        let target = frame
            .layout
            .hit_test(Point::new(x as f64 + 0.5, y as f64 + 0.5), |id| {
                id == &child
            });
        assert_eq!(target.is_some(), visible, "hit {x} {y}");
    }
}

#[test]
#[ignore = "requires GPU"]
fn transformed_button_blur_and_atlas() {
    let mut gpu = FrameRenderer::new(Renderer::headless(RendererOptions::default()).unwrap());
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill().background(Color::BLACK);
    let mut pressed = false;
    let mut draw = |ctx: &mut Context| {
        ctx.frame(FrameInput::new(320., 200.), |ui| {
            ui.panel(
                Panel::column()
                    .absolute(160., 0.)
                    .width(160.)
                    .height(200.)
                    .background(Color::WHITE),
                |_| {},
            );
            ui.panel(
                Panel::column()
                    .absolute(120., 10.)
                    .width(80.)
                    .height(80.)
                    .glass(14., Color::TRANSPARENT),
                |_| {},
            );
            ui.panel(
                Panel::column()
                    .absolute(220., 20.)
                    .width(60.)
                    .height(90.)
                    .gradient(Color::BLACK, Color::WHITE),
                |_| {},
            );
            ui.panel(
                Panel::column().absolute(20., 80.).width(100.).height(40.),
                |ui| {
                    if ui
                        .transformed(
                            Button::new("Tap")
                                .bg(Color::rgb(0xff0000))
                                .width(100.)
                                .height(40.),
                            Affine::rotation(FRAC_PI_2),
                        )
                        .clicked()
                    {
                        pressed = true;
                    }
                },
            );
        })
        .unwrap()
    };
    let frame = draw(&mut ctx);
    let image = gpu.capture(&frame).unwrap();
    let px = |x: usize, y: usize| image.rgba8[4 * (y * 320 + x)];
    assert!(px(70, 60) > 180 && px(30, 100) < 20);
    assert!(px(159, 45) > 40 && px(161, 45) < 245);
    assert!(px(250, 30) < px(250, 96));
    assert!(
        gpu.atlas_pages(&frame)
            .iter()
            .any(|img| img.rgba8().iter().any(|&b| b != 0))
    );
    gpu.bundle(&frame).unwrap();
    let point = Point::new(70., 60.);
    ctx.handle_event(Event::press(point));
    ctx.handle_event(Event::Release(point));
    draw(&mut ctx);
    assert!(pressed);
}
