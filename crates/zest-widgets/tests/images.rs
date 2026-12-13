#![cfg(feature = "default-fonts")]
use zest_core::semantics::{SemanticQuery, SemanticRole};
use zest_paint::{Image as PaintImage, Primitive};
use zest_widgets::prelude::*;

#[test]
fn cloning_data_is_cheap_and_cover_crops_uvs_using_the_painter() {
    let data = ImageData::from_rgba8(8, 4, vec![153; 128]).unwrap();
    let mut ctx = Context::new();
    ctx.root = Panel::row().fill().align(Align::Start);
    let first = ctx
        .frame(FrameInput::new(300.0, 100.0), |ui| {
            ui.add(
                Image::new(&data)
                    .alt("Original")
                    .size(100.0, 100.0)
                    .radius(10.),
            );
            ui.add(
                Image::new(&data.clone())
                    .alt("Cropped")
                    .size(100.0, 100.0)
                    .radius(50.)
                    .fit(ImageFit::Cover),
            );
            let id = ui.image_id(&data);
            ui.canvas(
                "Reused",
                Style {
                    width: Length::Px(100.0),
                    height: Length::Px(100.0),
                    ..Default::default()
                },
                false,
                move |p, info| p.image(PaintImage::new(id, info.bounds)),
            );
        })
        .unwrap();
    let images = first
        .display_list
        .primitives()
        .filter_map(|item| {
            if let Primitive::Image(image) = item {
                Some(image)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(images.len(), 3);
    assert_eq!(images[0].bounds, Rect::from_xywh(0.0, 25.0, 100.0, 50.0));
    assert_eq!(images[1].bounds, Rect::from_xywh(100.0, 0.0, 100.0, 100.0));
    assert_eq!(images[1].uv, Rect::from_xywh(0.25, 0.0, 0.5, 1.0));
    let masks = first.display_list.rounded_clips();
    assert_eq!(masks.len(), 2);
    assert_eq!(masks[0].clip, RoundedClip::new(images[0].bounds, 10.));
    assert_eq!(masks[1].clip, RoundedClip::new(images[1].bounds, 50.));
    assert!(images.iter().all(|i| i.id == images[0].id));
    assert_eq!(first.stats.textures, 1);
    assert_eq!(first.stats.texture_bytes, 128);
    assert!(
        ctx.semantics()
            .find(
                SemanticQuery::new()
                    .named("Cropped")
                    .role(SemanticRole::Image)
            )
            .is_ok()
    );
    let invisible = ctx
        .frame(FrameInput::new(300.0, 100.0), |ui| {
            ui.panel(Panel::column().absolute(500.0, 0.0), |ui| ui.image(&data));
        })
        .unwrap();
    assert_eq!(invisible.stats.textures, 0);
    drop(data);
    drop(ctx);
    assert_eq!(first.texture(images[0].id).unwrap().rgba8(), [153; 128]);
}

#[test]
fn sampling_mode_belongs_to_an_immutable_asset_and_host_alpha_survives_cropping() {
    let source = ImageData::from_rgba8(2, 1, vec![255, 0, 0, 255, 0, 0, 255, 0]).unwrap();
    let smooth = source.clone().with_filter(ImageFilter::Linear);
    assert_eq!(source.filter(), ImageFilter::Nearest);
    assert_eq!(smooth.filter(), ImageFilter::Linear);
    assert!(std::ptr::eq(source.rgba8(), smooth.rgba8()));
    let mut ctx = Context::new();
    let frame = ctx
        .frame(FrameInput::new(240., 230.), |ui| {
            ui.image(&source);
            ui.image(&smooth);
            ui.image(&smooth.clone().with_filter(ImageFilter::Linear));
            let id = zest_paint::ImageId::standalone();
            ui.add(
                Image::from_texture(id, 2, 1)
                    .premultiplied()
                    .fit(ImageFit::Cover)
                    .size(40., 40.),
            );
        })
        .unwrap();
    let images = frame.display_list.images();
    assert_eq!(images.len(), 4);
    assert_ne!(images[0].id, images[1].id);
    assert_eq!(images[1].id, images[2].id);
    assert_eq!(frame.stats.textures, 2);
    assert!(images[3].premultiplied);
    assert_eq!(images[3].uv, Rect::from_xywh(0.25, 0.0, 0.5, 1.0));
    assert_eq!(frame.texture(images[1].id).unwrap().rgba8(), source.rgba8());
}

#[test]
fn invalid_pixels_never_reach_the_gpu() {
    let data = ImageData::from_rgba8(1, 1, vec![255; 4]).unwrap();
    let mut ctx = Context::new();
    for radius in [-1., f32::NAN, f32::INFINITY] {
        assert!(
            ctx.frame(FrameInput::new(50., 50.), |ui| {
                ui.add(Image::new(&data).radius(radius));
            })
            .is_err()
        );
    }
    for (width, height, length) in [
        (0, 1, 0),
        (1, 0, 0),
        (1, 2, 7),
        (1, 2, 9),
        (u32::MAX, u32::MAX, 0),
    ] {
        assert!(ImageData::from_rgba8(width, height, vec![0; length]).is_err());
    }
}
