//! An embedding application can use Zest inside an existing render pass.
//! This smoke test treats the main renderer as the host, including readback.
use crate::Result;
use zest::{
    gpu::{FrameRenderer, Renderer, wgpu},
    paint::Image,
    prelude::*,
};

pub fn embedded(host: &mut FrameRenderer) -> Result {
    let device = host.renderer().device().clone();
    let queue = host.renderer().queue().clone();
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    compare_atlas(&device, &queue, format)?;
    check_filters(host)?;
    assert!(Renderer::from_device(&device, &queue, wgpu::TextureFormat::Depth32Float).is_err());
    for samples in [0, 3] {
        assert!(Renderer::from_device_with_samples(&device, &queue, format, samples).is_err());
    }
    for samples in [1, 4] {
        replay_layer(host, samples)?;
    }
    Ok(())
}

// Red beside a fully transparent blue texel. A straight-alpha interpolation
// would leak blue into the transition and dim the red a second time.
fn check_filters(host: &mut FrameRenderer) -> Result {
    use zest::widgets::Image as Picture;
    let src = ImageData::from_rgba8(2, 1, vec![255, 0, 0, 255, 0, 0, 255, 0])?;
    let smooth = src.clone().with_filter(ImageFilter::Linear);
    let texture = host
        .renderer()
        .device()
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("Premultiplied host image"),
            size: wgpu::Extent3d {
                width: 2,
                height: 1,
                depth_or_array_layers: 1,
            },
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            mip_level_count: 1,
            view_formats: &[],
        });
    host.renderer().queue().write_texture(
        texture.as_image_copy(),
        &[255, 0, 0, 255, 0, 0, 0, 0],
        wgpu::TexelCopyBufferLayout::default(),
        texture.size(),
    );
    let id = host.register_filtered(&texture, wgpu::FilterMode::Linear)?;
    let mut ctx = Context::new();
    ctx.theme.colors.background = Color::BLACK;
    ctx.root = Panel::column().fill().gap(0.);
    let frame = ctx.frame(FrameInput::new(33., 32.), |ui| {
        ui.add(Picture::new(&src).size(33., 8.).fit(ImageFit::Stretch));
        ui.add(Picture::new(&smooth).size(33., 8.).fit(ImageFit::Stretch));
        ui.add(
            Picture::from_texture(id, 2, 1)
                .premultiplied()
                .size(33., 8.)
                .fit(ImageFit::Stretch),
        );
        ui.add(
            Picture::new(&smooth)
                .size(33., 8.)
                .fit(ImageFit::Stretch)
                .tint(Color::WHITE.alpha(128)),
        );
    })?;
    let pixels = host.capture(&frame)?;
    for (x, y, red) in [
        (12, 4, 255),
        (23, 4, 0),
        (16, 12, 188),
        (16, 20, 188),
        (16, 28, 137),
    ] {
        let i = (y * 33 + x) * 4;
        let raw = &pixels.rgba8[i..i + 4];
        assert!(
            raw[0].abs_diff(red) <= 1 && raw[1..] == [0, 0, 255],
            "filter at {x},{y}: {raw:?}"
        );
    }
    host.trim_memory()?;
    assert!(host.capture(&frame)?.rgba8 == pixels.rgba8);
    assert!(host.remove_image(id)?);
    println!(
        "Nearest and linear filtering matched CPU and host data without transparent color bleed."
    );
    Ok(())
}

fn replay_layer(host: &mut FrameRenderer, samples: u32) -> Result {
    let device = host.renderer().device().clone();
    let queue = host.renderer().queue().clone();
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let renderer = Renderer::from_device_with_samples(&device, &queue, format, samples)?;
    assert_eq!(renderer.sample_count(), samples);
    assert_ne!(renderer.id(), host.renderer().id());
    assert_eq!(renderer.device_lost_reason(), None);
    let mut layer = FrameRenderer::new(renderer);
    let texture = |width, height, usage, sample_count| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Gallery embedding test"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            format,
            dimension: wgpu::TextureDimension::D2,
            mip_level_count: 1,
            sample_count,
            usage,
            view_formats: &[],
        })
    };
    let target = texture(
        160,
        80,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        1,
    );
    let source = texture(
        1,
        1,
        wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::RENDER_ATTACHMENT,
        1,
    );
    let msaa = (samples > 1).then(|| {
        texture(160, 80, wgpu::TextureUsages::RENDER_ATTACHMENT, samples)
            .create_view(&Default::default())
    });
    assert!(
        layer
            .register_texture(&texture(4, 4, wgpu::TextureUsages::COPY_DST, 1))
            .is_err()
    );
    let handle = layer.register_texture(&source)?;
    // The direct draw stays live. A draw inside an isolated group is sampled
    // at bundle creation, before the host updates its source for each replay.
    queue.write_texture(
        source.as_image_copy(),
        &[255, 255, 255, 255],
        wgpu::TexelCopyBufferLayout::default(),
        source.size(),
    );
    assert!(!host.remove_image(handle)?);
    let mut ctx = Context::new();
    ctx.theme.colors.background = Color::TRANSPARENT;
    ctx.root = Panel::column().fill();
    let size = FrameInput::new(160.0, 80.0);
    let frame = ctx.frame(size, |ui| {
        ui.canvas(
            "GPU image",
            Style {
                width: Length::Px(160.0),
                height: Length::Px(32.0),
                ..Default::default()
            },
            false,
            move |p, _| {
                let b = Rect::from_xywh(0., 0., 32., 32.);
                p.with_rounded_clip(b, 16., |p| p.image(Image::new(handle, b)))?;
                p.with_opacity(0.5, |p| {
                    let bounds = Rect::from_xywh(36., 4., 20., 24.);
                    p.quad(Quad {
                        bounds,
                        color: [1., 0., 0., 1.],
                    })?;
                    p.image(Image::new(handle, bounds))
                })?;
                let stops = [
                    (0., Color::WHITE),
                    (0.5, Color::WHITE),
                    (0.5, Color::BLACK),
                    (1., Color::BLACK),
                ];
                p.fill_gradient(
                    Rect::from_xywh(100., 0., 24., 32.),
                    4.,
                    &Gradient::angled(0., stops),
                )?;
                p.triangle(Triangle::new(
                    [
                        Point::new(64., 0.),
                        Point::new(96., 0.),
                        Point::new(64., 32.),
                    ],
                    [1.; 4],
                ))
            },
        );
        ui.add(Label::new("Overlay").color(Color::WHITE));
    })?;
    let bundle = layer.bundle(&frame)?;
    let live = layer.prepare_bundle(&frame)?;
    assert_eq!(live.prepass_count(), 1);
    let uploads = layer.renderer().upload_stats();
    assert_eq!(uploads.queue_uploads, 1);
    let _ = layer.bundle(&frame)?;
    assert_eq!(uploads, layer.renderer().upload_stats());
    layer.trim_memory()?;
    assert_eq!(layer.text_atlas_stats().pages, 0);
    assert_eq!(layer.renderer().image_stats().live, 1);
    let _ = layer.bundle(&frame)?;
    assert_eq!(layer.renderer().upload_stats().queue_uploads, 2);
    // A later bundle evicts the first one's text and has its own gradient data.
    let next = ctx.frame(size, |ui| {
        ui.label("Another layer");
        let fill = Gradient::angled(0., [(0., Color::BLACK), (1., Color::WHITE)]);
        ui.gradient_panel(Panel::row().height(20.), &fill, |_| {});
    })?;
    let _ = layer.bundle(&next)?;
    assert!(layer.remove_image(handle)?);
    assert!(layer.bundle(&frame).is_err());
    drop(layer);

    let id = host.register_texture(&target)?;
    let copy = ctx.frame(size, |ui| {
        ui.canvas(
            "Host target",
            Style {
                width: Length::Px(160.0),
                height: Length::Px(80.0),
                ..Default::default()
            },
            false,
            move |p, info| p.image(Image::new(id, info.bounds)),
        );
    })?;
    for (refresh, red) in [(false, true), (true, false), (false, false), (true, true)] {
        let rgba = if red {
            [255, 0, 0, 255]
        } else {
            [0, 255, 0, 255]
        };
        let mut encoder = device.create_command_encoder(&Default::default());
        // The host produces the source in this very encoder. Submitting a
        // separate command buffer from Zest here would read the old color.
        {
            let input = source.create_view(&Default::default());
            let color = if red {
                wgpu::Color::RED
            } else {
                wgpu::Color::GREEN
            };
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Host live source"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &input,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
        }
        let output = if refresh {
            live.encode(&mut encoder)
        } else {
            &bundle
        };
        let view = target.create_view(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Host application"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: msaa.as_ref().unwrap_or(&view),
                    depth_slice: None,
                    resolve_target: msaa.as_ref().map(|_| &view),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLUE),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.execute_bundles([output]);
        }
        queue.submit([encoder.finish()]);
        let pixels = host.capture(&copy)?;
        let sample = |x: usize, y: usize| &pixels.rgba8[(y * 160 + x) * 4..][..4];
        assert_eq!(sample(16, 16), rgba, "sampled live GPU image");
        let expected = if !refresh {
            [188, 188, 255, 255]
        } else if red {
            [188, 0, 188, 255]
        } else {
            [0, 188, 188, 255]
        };
        assert!(
            sample(46, 16)
                .iter()
                .zip(expected)
                .all(|(a, b)| a.abs_diff(b) <= 1),
            "layer replay refresh={refresh}, red={red}, got {:?}",
            sample(46, 16)
        );
        assert_eq!(sample(0, 0), [0, 0, 255, 255], "clipped image corner");
        assert_eq!(sample(128, 10), [0, 0, 255, 255], "transparent background");
        assert_eq!(sample(106, 16), [255; 4], "gradient kept by bundle");
        assert_eq!(sample(118, 16), [0, 0, 0, 255], "gradient after hard stop");
        assert_eq!(sample(76, 16), [255; 4]);
        assert_eq!(sample(81, 16), [0, 0, 255, 255]);
        let edge = sample(79, 16)[0];
        assert_eq!(
            edge > 0 && edge < 255,
            samples > 1,
            "triangle edge with {samples} samples"
        );
        assert!(
            pixels.rgba8[32 * 160 * 4..]
                .as_chunks::<4>()
                .0
                .iter()
                .any(|p| p[0] > 200 && p[1] > 200),
            "text kept by bundle"
        );
    }
    assert!(host.remove_image(id)?);
    let image = ImageData::from_rgba8(2, 1, vec![255, 0, 0, 255, 0, 255, 0, 255])?;
    let cloned = image.clone();
    let pixels = ctx.frame(size, |ui| {
        ui.row(|ui| {
            ui.add(
                zest::widgets::Image::new(&image)
                    .size(48.0, 24.0)
                    .alt("Swatch A"),
            );
            ui.add(
                zest::widgets::Image::new(&cloned)
                    .size(48.0, 24.0)
                    .alt("Swatch B"),
            );
        });
    })?;
    let count = host.renderer().upload_stats().queue_uploads;
    let swatches = host.capture(&pixels)?;
    let repeated = host.capture(&pixels)?;
    assert_eq!(host.renderer().upload_stats().queue_uploads, count + 1);
    assert!(swatches.rgba8 == repeated.rgba8);
    host.trim_memory()?;
    assert!(host.capture(&pixels)?.rgba8 == swatches.rgba8);
    assert_eq!(host.renderer().upload_stats().queue_uploads, count + 2);
    for x in [10, 68] {
        assert_eq!(&swatches.rgba8[4 * x..][..4], [255, 0, 0, 255]);
        assert_eq!(&swatches.rgba8[4 * (x + 24)..][..4], [0, 255, 0, 255]);
    }
    Ok(())
}

// Exercise a fractional scale, tight clips, pressure on a single page, and a
// replay of the original frame after eviction. Both paths must match exactly.
fn compare_atlas(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    format: wgpu::TextureFormat,
) -> Result {
    let bridge = |budget| {
        Renderer::from_device(device, queue, format)
            .map(|gpu| FrameRenderer::with_text_atlas_budget(gpu, budget))
    };
    let mut packed = bridge(1 << 20)?;
    let mut direct = bridge(0)?;
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill().padding(8.0);
    let mut input = FrameInput::new(316.0, 515.0);
    input.scale = ScaleFactor::new(1.25)?;
    let mut draw = |generation| {
        ctx.frame(input, |ui| {
            ui.panel(Panel::column().width(67.3), |ui| {
                ui.add(Label::new("Persistent title").single_line());
            });
            for index in 1..20 {
                let text = format!("Status {index:02}   /   Пример   /   {generation:04}");
                ui.add_keyed(index, Label::new(text).single_line());
            }
        })
    };
    let first = draw(1)?;
    assert!(first.display_list.images()[0].uv.size.width < 0.8);
    let reference = direct.capture(&first)?;
    let optimized = packed.capture(&first)?;
    assert!(
        optimized.rgba8 == reference.rgba8,
        "atlas changed white-space or glyph pixels"
    );
    let count = packed.text_atlas_stats();
    assert_eq!(count.entries, 20);
    assert_eq!(count.pages, 1);
    assert_eq!(count.live_bytes, first.stats.texture_bytes as u64);
    assert_eq!(direct.text_atlas_stats().pages, 0);
    let a = direct.renderer().last_frame_stats().draw_calls;
    let b = packed.renderer().last_frame_stats().draw_calls;
    assert!(b < a);
    assert_eq!(b, 1, "the background shares the run of labels");
    for generation in 2..9 {
        let frame = draw(generation)?;
        assert!(packed.capture(&frame)?.rgba8 == direct.capture(&frame)?.rgba8);
        assert!(packed.text_atlas_stats().allocated_bytes <= 1 << 20);
    }
    assert!(packed.capture(&first)?.rgba8 == reference.rgba8);
    for layer in [&mut direct, &mut packed] {
        layer.trim_memory()?;
        layer.trim_memory()?;
        assert_eq!(layer.text_atlas_stats().allocated_bytes, 0);
        assert_eq!(layer.renderer().image_stats().live, 0);
        assert!(layer.capture(&first)?.rgba8 == reference.rgba8);
    }
    assert_eq!(packed.text_atlas_stats(), count);
    let empty = ctx.frame(input, |_| {})?;
    packed.capture(&empty)?;
    assert_eq!(packed.text_atlas_stats().pages, 0);
    assert_eq!(packed.renderer().image_stats().live, 0);
    println!(
        "Text atlas matched direct pixels at 125% DPI before and after eviction. {a} draws became {b}."
    );
    Ok(())
}
