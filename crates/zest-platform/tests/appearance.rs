use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use zest_platform::{WindowOptions, native_theme};
use zest_widgets::prelude::*;

#[test]
fn changing_fonts_wakes_the_host_without_losing_focus_or_cache_policy() {
    let mut ctx = Context::new();
    let input = FrameInput::new(500., 350.);
    let view = |ui: &mut Ui<'_>| {
        ui.button("Проверка");
    };
    ctx.frame(input, view).unwrap();
    ctx.handle_event(Event::press(Point::new(30., 30.)));
    ctx.handle_event(Event::Release(Point::new(30., 30.)));
    ctx.frame(input, view).unwrap();
    let focused = ctx.scene().focused().unwrap().clone();
    let wake = Arc::new(AtomicUsize::new(0));
    let hits = wake.clone();
    ctx.set_repaint_callback(move || {
        hits.fetch_add(1, Ordering::SeqCst);
    });
    ctx.set_glyph_cache_budget(8192);
    assert!(ctx.set_fonts(&[b"not a font"]).is_err());
    assert!(ctx.layout().is_some());
    ctx.set_fonts(&[include_bytes!("../../../assets/fonts/NotoSans.ttf")])
        .unwrap();
    assert!(ctx.repaint_requested());
    assert!(wake.load(Ordering::SeqCst) > 0);
    assert_eq!(ctx.glyph_cache_stats().budget, 8192);
    let frame = ctx.frame(input, view).unwrap();
    assert!(frame.stats.textures > 0);
    assert_eq!(ctx.scene().focused(), Some(&focused));
}

#[test]
fn appearance_is_opt_in_and_keeps_accent_text_legible() {
    let defaults = WindowOptions::new("Editor");
    assert!(!defaults.native_theme);
    assert!(defaults.decorations);
    assert!(defaults.with_native_theme(true).native_theme);
    let luminance = |color: Color| {
        let [r, g, b, _] = color.linear();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    for dark in [false, true] {
        let theme = native_theme(dark);
        let c = theme.colors;
        let a = luminance(c.accent);
        let b = luminance(c.on_accent);
        assert!((a.max(b) + 0.05) / (a.min(b) + 0.05) > 4.49);
        assert_eq!(luminance(c.text) > luminance(c.background), dark);
        assert!(theme.control_height > theme.body.size);
    }
}

#[test]
fn caption_emits_single_frame_commands() {
    let mut ctx = Context::new();
    let input = FrameInput::new(770., 300.);
    let draw = |ctx: &mut Context| ctx.frame(input, |ui| ui.title_bar("Workspace")).unwrap();
    let first = draw(&mut ctx);
    assert_eq!(first.window_commands.title.as_deref(), Some("Workspace"));
    let title = first.window_commands.title_region.as_ref().unwrap();
    let b = first.layout.bounds(title).unwrap();
    let p = Point::new(b.origin.x + 10., b.origin.y + 10.);
    ctx.handle_event(Event::press(p));
    assert!(draw(&mut ctx).window_commands.drag);
    ctx.handle_event(Event::Release(p));
    assert!(!draw(&mut ctx).window_commands.drag);
    ctx.handle_event(Event::Press {
        position: p,
        modifiers: Default::default(),
        clicks: 2,
    });
    assert!(draw(&mut ctx).window_commands.toggle_maximize);
    ctx.handle_event(Event::Release(p));
    for (name, cmd) in [
        ("Minimize", 0),
        ("Maximize or restore", 1),
        ("Close window", 2),
    ] {
        let frame = draw(&mut ctx);
        let tree = ctx.semantics();
        let id = &tree.nodes().iter().find(|n| n.name == name).unwrap().id;
        let r = frame.layout.visible_bounds(id).unwrap();
        let p = Point::new(
            r.origin.x + r.size.width / 2.,
            r.origin.y + r.size.height / 2.,
        );
        ctx.handle_event(Event::press(p));
        ctx.handle_event(Event::Release(p));
        let frame = draw(&mut ctx);
        assert_eq!(frame.minimize_requested, cmd == 0);
        assert_eq!(frame.window_commands.toggle_maximize, cmd == 1);
        assert_eq!(frame.close_requested, cmd == 2);
    }
    let frame = ctx.frame(input, |ui| ui.show_window_menu(p)).unwrap();
    assert_eq!(frame.window_commands.system_menu, Some(p));
}

#[test]
fn platform_style_and_legacy_switch_share_one_setting() {
    use zest_platform::PlatformStyle;
    let native = WindowOptions::new("Preferences").with_platform_style(PlatformStyle::Native);
    assert!(native.native_theme && native.decorations);
    assert!(
        !native
            .with_platform_style(PlatformStyle::Classic)
            .native_theme
    );
    for dark in [true, false] {
        assert_eq!(
            native_theme(dark).components.control_style == ControlStyle::MacOS,
            cfg!(target_os = "macos")
        );
    }
}
