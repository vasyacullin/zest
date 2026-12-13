//! Zest Workbench. Dockable browser, material editor and live WESL viewport.
#![cfg_attr(
    all(windows, feature = "windows-gui", not(test)),
    windows_subsystem = "windows"
)]
mod app;
mod browser;
mod gpu;
mod inspector;
mod model;
mod recovery;
#[cfg(test)]
mod tests;
mod viewport;

use app::Workbench;
use zest::{desktop::FrameRenderer, prelude::*};
use zest_demo::{Options, Result};

fn build(
    app: &mut Workbench,
    ctx: &mut Context,
    input: FrameInput,
    gpu: &mut FrameRenderer,
) -> Result<Frame> {
    let mut status = Ok(());
    let frame = ctx.frame(input, |ui| status = app.ui(ui, Some(gpu)))?;
    status?;
    Ok(frame)
}

fn main() -> Result {
    let mut args = std::env::args().skip(1);
    let mut app = Workbench::default();
    let mut ctx = app::context();
    let mut options = Options::new(1220., 840.);
    let mut menu = false;
    while let Some(arg) = args.next() {
        let value = || {
            args.next()
                .ok_or_else(|| format!("missing value after {arg}"))
        };
        match arg.as_str() {
            "--commands" => app.show_commands = true,
            "--menu" => menu = true,
            "--help" | "-h" => {
                println!(
                    "zest-workbench [--commands | --menu (offscreen)] {}",
                    zest_demo::USAGE
                );
                return Ok(());
            }
            _ => options.parse(&arg, value)?,
        }
    }

    if menu && (app.show_commands || !options.offscreen()) {
        return Err("Use --menu with --capture or --smoke and without --commands.".into());
    }
    if options.offscreen() {
        let (input, mut renderer) = options.headless()?;
        let mut first = build(&mut app, &mut ctx, input, &mut renderer)?;
        if menu {
            let owner = ctx
                .semantics()
                .find_target(zest::semantics::SemanticQuery::new().named("Material viewport"))?;
            let b = first
                .layout
                .visible_bounds(owner.id())
                .ok_or("viewport not visible")?;
            let at = Point::new(
                b.origin.x + b.size.width * 0.55,
                b.origin.y + b.size.height * 0.4,
            );
            if !ctx.handle_event(Event::ContextMenu(Some(at))) {
                return Err("could not open the viewport menu".into());
            }
            first = build(&mut app, &mut ctx, input, &mut renderer)?;
            ctx.semantics()
                .find_target(zest::semantics::SemanticQuery::new().role(SemanticRole::Menu))?;
        }
        options.capture(&mut renderer, &ctx, &first)?;
        if options.smoke {
            check_gpu(&mut renderer)?;
        }
        return Ok(renderer.wait_idle()?);
    }
    let window = options.window("Zest  /  Material Lab", 960., 620.);
    if options.window_smoke {
        return recovery::check(window, ctx, app);
    }
    let window = DesktopWindow::with_gpu(window, ctx, |ui, gpu| app.ui(ui, Some(gpu)));
    run_windows([window])
}

fn check_gpu(renderer: &mut FrameRenderer) -> Result {
    use zest::semantics::SemanticQuery;
    let mut ctx = app::context();
    let mut app = Workbench::default();
    let input = FrameInput::new(1100., 740.);
    let first = build(&mut app, &mut ctx, input, renderer)?;
    let before = renderer.capture(&first)?;
    let idle = build(&mut app, &mut ctx, input, renderer)?;
    assert!(renderer.capture(&idle)?.rgba8 == before.rgba8);
    assert_eq!(app.viewport.preview.draws, 1);
    assert!(!idle.stats.layout.performed);
    let target = ctx.semantics().find_target(
        SemanticQuery::new()
            .named("Roughness")
            .role(SemanticRole::Slider),
    )?;
    assert!(ctx.set_value(&target, 1.0));
    build(&mut app, &mut ctx, input, renderer)?;
    let next = build(&mut app, &mut ctx, input, renderer)?;
    let after = renderer.capture(&next)?;
    assert_eq!(app.viewport.preview.draws, 2);
    let mut changes = 0;
    for y in 190..390 {
        for x in 315..720 {
            let i = (y * 1100 + x) * 4;
            if before.rgba8[i..i + 3] != after.rgba8[i..i + 3] {
                changes += 1;
            }
        }
    }
    assert!(
        changes > 2500,
        "the shader did not update the visible viewport"
    );
    let smaller = build(&mut app, &mut ctx, FrameInput::new(960., 650.), renderer)?;
    renderer.capture(&smaller)?;
    assert_eq!(app.viewport.preview.draws, 3);
    assert!(
        renderer.capture(&first).is_err(),
        "replaced host texture IDs must be stale"
    );
    println!(
        "Workbench smoke passed. Idle pass reused, {changes} viewport pixels changed, resize retired the old texture."
    );
    Ok(())
}
