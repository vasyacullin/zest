//! Zest component gallery. All controls, layout and interaction go through
//! the public facade. The same application runs with a window or offscreen.
#![cfg_attr(
    all(windows, feature = "windows-gui", not(test)),
    windows_subsystem = "windows"
)]
mod canvas;
mod colors;
mod controls;
mod demo;
mod dialogs;
mod gpu_checks;
mod gradients;
mod icons;
mod images;
mod layers;
mod lists;
mod map;
mod menus;
#[cfg(test)]
mod tests;
mod text;
mod theme;

use demo::{Gallery, Page, Scheme, Tab};
use std::{path::PathBuf, time::Duration};
use zest::prelude::*;
use zest_demo::{Options, Result};

fn main() -> Result {
    let mut args = std::env::args().skip(1);
    let mut gallery = Gallery::default();
    let mut options = Options::new(1100., 740.);
    let mut theme_path = None;
    let mut menu_path = None;
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("missing value after {arg}"))
        };
        match arg.as_str() {
            "--commands" => gallery.show_commands = true,
            "--open-menu" => menu_path = Some(value()?),
            "--theme-editor" => gallery.themes.requested = true,
            "--theme-file" => theme_path = Some(PathBuf::from(value()?)),
            "--tab" => {
                gallery.tab = match value()?.as_str() {
                    "preview" => Tab::Preview,
                    "source" => Tab::Source,
                    "inspect" => Tab::Inspect,
                    t => return Err(format!("unknown tab {t}").into()),
                }
            }
            "--theme" => {
                gallery.scheme = match value()?.as_str() {
                    "dark" => Scheme::Dark,
                    "contrast" => Scheme::Contrast,
                    "light" => Scheme::Light,
                    t => return Err(format!("unknown theme {t}").into()),
                }
            }
            "--page" => {
                gallery.page = match value()?.as_str() {
                    "controls" => Page::Controls,
                    "text" => Page::Text,
                    "lists" => Page::Lists,
                    "canvas" => Page::Canvas,
                    "images" => Page::Images,
                    "dialogs" => Page::Dialogs,
                    "map" => Page::Map,
                    "colors" => Page::Colors,
                    "gradients" => Page::Gradients,
                    "layers" => Page::Layers,
                    "menus" => Page::Menus,
                    p => return Err(format!("unknown page {p}").into()),
                }
            }
            "--help" | "-h" => {
                println!(
                    "zest-gallery [--theme light|dark|contrast] [--theme-file path.json] [--theme-editor]
  [--page controls|text|lists|canvas|images|dialogs|map|colors|gradients|layers|menus] [--tab preview|source|inspect]
  [--commands] [--open-menu Design/Petals] {}",zest_demo::USAGE
                );
                return Ok(());
            }
            _ => options.parse(&arg, value)?,
        }
    }
    if menu_path.is_some()
        && (!options.offscreen() || gallery.page != Page::Menus || gallery.tab != Tab::Preview)
    {
        return Err("--open-menu needs --page menus in an offscreen preview".into());
    }
    let mut ctx = gallery.context();
    if let Some(path) = theme_path {
        if options.offscreen() {
            ctx.theme = Theme::read_json(&path)?;
            gallery.themes.custom = true;
        } else {
            gallery.themes.watch(path, ctx.theme, ctx.repaint_signal());
        }
    }
    if options.offscreen() {
        let (input, mut renderer) = options.headless()?;
        if gallery.tab == Tab::Inspect {
            ctx.frame(input, |ui| gallery.ui(ui))?;
        }
        if let Some(path) = menu_path {
            for label in path.split('/') {
                ctx.frame(input, |ui| gallery.ui(ui))?;
                let query = zest::semantics::SemanticQuery::new()
                    .role(SemanticRole::MenuItem)
                    .named(label)
                    .input_allowed(true);
                let target = ctx.semantics().find_target(query)?;
                if !ctx.activate(&target) {
                    return Err(format!("cannot activate menu item {label}").into());
                }
            }
        }
        let frame = ctx.frame(input, |ui| gallery.ui(ui))?;
        options.capture(&mut renderer, &ctx, &frame)?;
        if options.smoke {
            demo::smoke(&mut renderer)?;
            gpu_checks::embedded(&mut renderer)?;
            println!(
                "Embedded wgpu bundle, host texture updates and transparent composition passed."
            );
        }
        renderer.wait_idle()?;
        return Ok(());
    }
    let window = options.window("Zest  /  Component gallery", 340., 380.);
    if !options.window_smoke {
        return run_with(window, ctx, |ui| gallery.ui(ui));
    }
    check_windows(window, ctx, gallery)
}

// Close one native window, notify its sibling, then verify the surviving
// window still processes a delayed redraw and a worker completion.
fn check_windows(window: WindowOptions, ctx: Context, mut gallery: Gallery) -> Result {
    let mut peer = WindowOptions::new("Zest  /  Multi-window check");
    peer.renderer = window.renderer;
    peer.size = Size::new(380.0, 160.0);
    let peer_ctx = Context::new();
    let peer_signal = peer_ctx.repaint_signal();
    let main_signal = ctx.repaint_signal();
    let mut first = None;
    let mut second = None;
    let mut worker = AsyncResource::<(), ()>::new();
    let mut worker_observed = false;
    let mut peer_closed = false;
    let main = DesktopWindow::new(window, ctx, |ui| {
        gallery.ui(ui);
        let start = *first.get_or_insert(ui.time());
        let elapsed = ui.time().saturating_sub(start);
        let timeout = Duration::from_secs(10);
        if elapsed >= timeout {
            ui.close();
            return;
        }
        if matches!(worker.poll(), LoadState::Idle) {
            let task = worker.begin(ui.repaint_signal());
            std::thread::spawn(move || task.finish(Ok(())));
        }
        worker_observed = matches!(worker.state(), LoadState::Ready(()));
        peer_closed = !peer_signal.request();
        let remaining = Duration::from_millis(600).saturating_sub(elapsed);
        if worker_observed && peer_closed && remaining.is_zero() {
            ui.close();
        } else {
            ui.request_repaint_after(if remaining.is_zero() {
                timeout - elapsed
            } else {
                remaining
            });
        }
    });
    let other = DesktopWindow::with_gpu(peer, peer_ctx, |ui, gpu| {
        ui.heading("Second window");
        ui.caption(gpu.renderer().adapter_name());
        let start = *second.get_or_insert(ui.time());
        let remaining = Duration::from_millis(240).saturating_sub(ui.time().saturating_sub(start));
        if remaining.is_zero() {
            main_signal.request();
            ui.close();
        } else {
            ui.request_repaint_after(remaining);
        }
        Ok(())
    });
    run_windows([main, other])?;
    if !worker_observed || !peer_closed || second.is_none() {
        return Err("worker or second window did not complete its wake and close sequence".into());
    }
    println!("Two native windows, independent close, worker wake and scheduled redraw passed.");
    Ok(())
}
