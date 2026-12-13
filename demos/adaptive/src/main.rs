//! An offline field journal. The same app handles one or two panes, touch,
//! keyboard and pointer input. All changes live in application memory.
#![cfg_attr(
    all(windows, feature = "windows-gui", not(test)),
    windows_subsystem = "windows"
)]
#[cfg(not(target_os = "ios"))]
use zest::prelude::*;
use zest_adaptive::{self as app, Journal};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use zest_demo::{Options, Result};

#[cfg(target_os = "ios")]
fn main() -> zest::ios::Result {
    use zest::ios::{WindowOptions, run};
    let mut app = Journal::new()?;
    let mut window = WindowOptions::new("Полевой дневник");
    window.renderer.sample_count = 4;
    run(window, app::context(), |ui| app.ui(ui))
}

// The APK enters through zest-android's NativeActivity. When launched directly
// via adb shell, exercise the same rendering path without creating an Activity.
#[cfg(target_os = "android")]
fn main() -> Result {
    use zest::gpu::{FrameRenderer, Renderer, RendererOptions};
    let gpu = Renderer::headless(RendererOptions {
        sample_count: 4,
        ..RendererOptions::default()
    })?;
    println!("{} / {}", gpu.backend(), gpu.adapter_name());
    let mut renderer = FrameRenderer::new(gpu);
    check_gpu(&mut renderer)?;
    Ok(renderer.wait_idle()?)
}

#[cfg(target_os = "android")]
type Result = std::result::Result<(), Box<dyn std::error::Error>>;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn main() -> Result {
    let mut app = Journal::new()?;
    let mut options = Options::new(1100., 780.).with_samples(4);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--detail" => app.detail = true,
            "--edit" => app.edit_selected(),
            "--help" | "-h" => {
                println!("zest-adaptive [--detail] [--edit] {}", zest_demo::USAGE);
                return Ok(());
            }
            _ => options.parse(&arg, || {
                args.next()
                    .ok_or_else(|| format!("missing value after {arg}"))
            })?,
        }
    }
    let mut ctx = app::context();
    if options.offscreen() {
        let (input, mut renderer) = options.headless()?;
        let frame = ctx.frame(input, |ui| app.ui(ui))?;
        options.capture(&mut renderer, &ctx, &frame)?;
        if options.smoke {
            check_gpu(&mut renderer)?;
        }
        return Ok(renderer.wait_idle()?);
    }
    let window = options.window("Zest  /  Полевой дневник", 320., 320.);
    run_with(window, ctx, |ui| {
        app.ui(ui);
        options.tick(ui);
    })
}

#[cfg(not(target_os = "ios"))]
fn check_gpu(renderer: &mut zest::gpu::FrameRenderer) -> Result {
    use zest::semantics::SemanticQuery;
    let mut ctx = app::context();
    let mut app = Journal::new()?;
    let input = FrameInput {
        scale: ScaleFactor::new(1.5)?,
        ..FrameInput::new(390., 844.)
    };
    let list = ctx.frame(input, |ui| app.ui(ui))?;
    let narrow = renderer.capture(&list)?;
    assert_eq!((narrow.width, narrow.height), (585, 1266));
    let target = ctx.semantics().find_target(
        SemanticQuery::new()
            .role(SemanticRole::Row)
            .test_id("entry-0"),
    )?;
    let rect = list
        .layout
        .visible_bounds(target.id())
        .ok_or("first record is hidden")?;
    for phase in [TouchPhase::Start, TouchPhase::End] {
        ctx.handle_event(Event::Touch {
            id: 1,
            phase,
            position: Point::new(rect.origin.x + 30., rect.origin.y + 20.),
        });
    }
    ctx.frame(input, |ui| app.ui(ui))?;
    let detail = ctx.frame(input, |ui| app.ui(ui))?;
    let image = renderer.capture(&detail)?;
    assert!(app.detail && narrow.rgba8 != image.rgba8);
    let still = ctx.frame(input, |ui| app.ui(ui))?;
    assert!(!still.stats.layout.performed && still.stats.rasterized == 0);
    let replay = renderer.capture(&still)?;
    check_replay(renderer.renderer(), &image, replay);
    ctx.trim_memory();
    renderer.trim_memory()?;
    assert_eq!(renderer.text_atlas_stats().allocated_bytes, 0);
    assert_eq!(renderer.renderer().image_stats().live, 0);
    let restored = ctx.frame(input, |ui| app.ui(ui))?;
    assert!(!restored.stats.layout.performed && restored.stats.rasterized > 0);
    let replay = renderer.capture(&restored)?;
    check_replay(renderer.renderer(), &image, replay);
    let wide = ctx.frame(FrameInput::new(1000., 690.), |ui| app.ui(ui))?;
    renderer.capture(&wide)?;
    let replay = renderer.capture(&list)?;
    check_replay(renderer.renderer(), &narrow, replay);
    println!(
        "Adaptive smoke passed. Touch navigation, 150% DPI, memory trim, layout reuse, resize and snapshot replay."
    );
    Ok(())
}

// On DX12 a 4x sRGB resolve can round a few edge colors either way, even
// when replaying identical buffers. Single-sample and Vulkan stay exact.
#[cfg(not(target_os = "ios"))]
fn check_replay(
    gpu: &zest::gpu::Renderer,
    expected: &zest::gpu::Capture,
    actual: zest::gpu::Capture,
) {
    assert_eq!(
        (actual.width, actual.height),
        (expected.width, expected.height)
    );
    assert_eq!(actual.rgba8.len(), expected.rgba8.len());
    if expected.rgba8 == actual.rgba8 {
        return;
    }
    assert_eq!(
        (gpu.backend(), gpu.sample_count()),
        (zest::gpu::Backend::Dx12, 4),
        "snapshot changed"
    );
    let mut changed = 0;
    for (index, (a, b)) in expected
        .rgba8
        .as_chunks::<4>()
        .0
        .iter()
        .zip(actual.rgba8.as_chunks::<4>().0)
        .enumerate()
    {
        if a != b {
            assert!(
                a[3] == b[3] && (0..3).all(|i| a[i].abs_diff(b[i]) <= 1),
                "pixel {index}: {a:?} vs {b:?}"
            );
            changed += 1;
        }
    }
    assert!(
        changed * 10_000 <= expected.rgba8.len() / 4,
        "{changed} pixels differ"
    );
    println!("DX12 4x MSAA replay differed by 1/255 in {changed} pixels.");
}
