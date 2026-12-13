//! A real device-loss exercise for --window-smoke. Only the device created
//! for this test window is destroyed. The renderer must create a new surface,
//! upload the UI again and let the viewport rebuild its custom WESL pass.
use super::*;
use std::time::Duration;
use zest::{
    gpu::{RendererId, wgpu},
    paint::ImageId,
    semantics::{SemanticQuery, SemanticTarget},
};

struct Lost {
    owner: RendererId,
    sentinel: ImageId,
    viewport: SemanticTarget,
    draws: usize,
}

pub fn check(options: WindowOptions, ctx: Context, mut app: Workbench) -> Result {
    let mut first = None;
    let mut lost: Option<Lost> = None;
    let mut recovered = false;
    let window = DesktopWindow::with_gpu(options, ctx, |ui, gpu| {
        app.ui(ui, Some(gpu))?;
        let elapsed = ui.time().saturating_sub(*first.get_or_insert(ui.time()));
        if elapsed > Duration::from_secs(15) {
            return Err("timed out waiting for a presented frame after device loss".into());
        }
        let presented = gpu.renderer().last_frame_stats().draw_calls > 0;
        if let Some(previous) = &lost {
            if gpu.renderer().id() == previous.owner {
                return Err("the destroyed renderer was reused".into());
            }
            if presented {
                if !previous.viewport.is_live(ui.previous_scene())
                    || app.viewport.preview.draws <= previous.draws
                    || gpu.text_atlas_stats().pages == 0
                    || gpu.remove_image(previous.sentinel)?
                {
                    return Err(
                        "device replacement did not preserve the UI and refresh GPU resources"
                            .into(),
                    );
                }
                recovered = true;
                ui.close();
                return Ok(());
            }
        } else if presented && elapsed >= Duration::from_millis(180) {
            let viewport = ui
                .previous_scene()
                .semantic_snapshot()
                .find_target(SemanticQuery::new().named("Material viewport"))?;
            let sentinel = gpu.upload_rgba8(1, 1, &[255; 4])?;
            gpu.wait_idle()?;
            let device = gpu.renderer().device().clone();
            device.destroy();
            device.poll(wgpu::PollType::Poll)?;
            if gpu.renderer().device_lost_reason() != Some(wgpu::DeviceLostReason::Destroyed) {
                return Err("wgpu did not report destruction of the test device".into());
            }
            lost = Some(Lost {
                owner: gpu.renderer().id(),
                sentinel,
                viewport,
                draws: app.viewport.preview.draws,
            });
        }
        ui.request_repaint_after(Duration::from_millis(40));
        Ok(())
    });
    run_windows([window])?;
    if !recovered {
        return Err("window closed before device recovery".into());
    }
    println!(
        "Window recovered. Viewport identity preserved, WESL pass and text atlas rebuilt, old texture rejected."
    );
    Ok(())
}
