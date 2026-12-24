use super::*;
use zest::semantics::{
    SemanticQuery as Query, SemanticRole as Role, SemanticTarget, SemanticValue as Value,
};

struct App {
    gallery: Gallery,
    ctx: Context,
}

#[test]
fn responsive_previews_do_not_scroll_sideways() {
    let mut ctx = Gallery::default().context();
    let mut app = Gallery::default();
    let mut overflow = Vec::new();
    for width in [
        1100.0, 959.0, 862.0, 780.0, 779.0, 540.0, 539.0, 360.0, 340.0,
    ] {
        for page in Page::ALL {
            app.page = page;
            let frame = ctx
                .frame(FrameInput::new(width, 740.0), |ui| app.ui(ui))
                .unwrap();
            for b in frame.layout.boxes() {
                if b.scroll.max_offset.x > 0.0 {
                    overflow.push((page, width, b.scroll.max_offset.x, b.bounds.size.width));
                }
            }
        }
    }
    assert!(
        overflow.is_empty(),
        "unexpected horizontal scroll {overflow:?}"
    );
}

impl App {
    fn page(page: Page) -> Self {
        let mut gallery = Gallery::default();
        gallery.page = page;
        let mut app = Self {
            ctx: gallery.context(),
            gallery,
        };
        app.render();
        app
    }
    fn render(&mut self) -> Frame {
        self.render_at(0)
    }
    fn render_at(&mut self, ms: u64) -> Frame {
        let mut input = FrameInput::new(1100.0, 740.0);
        input.time = std::time::Duration::from_millis(ms);
        self.ctx.frame(input, |ui| self.gallery.ui(ui)).unwrap()
    }
    fn find(&self, name: &str) -> SemanticTarget {
        self.ctx
            .semantics()
            .find_target(Query::new().named(name))
            .unwrap()
    }
    fn activate(&mut self, name: &str) -> Frame {
        assert!(self.ctx.activate(&self.find(name)), "can't activate {name}");
        self.render()
    }
    fn key(&mut self, key: Key) {
        self.ctx.handle_event(Event::key(key, true));
        self.render();
        self.ctx.handle_event(Event::key(key, false));
        self.render();
    }
}

#[test]
fn menu_bar_tools_and_context_menu_edit_the_same_rosette() {
    let mut app = App::page(Page::Controls);
    app.ctx
        .handle_event(Event::Shortcut(Shortcut::command('M')));
    app.render();
    assert_eq!(app.gallery.page, Page::Menus);
    let click = |app: &mut App, name: &str| {
        let target = app
            .ctx
            .semantics()
            .find_target(
                Query::new()
                    .role(Role::MenuItem)
                    .named(name)
                    .input_allowed(true),
            )
            .unwrap();
        assert!(app.ctx.activate(&target));
        app.render()
    };
    for name in [
        "Design", "Petals", "Count", "8 petals", "Palette", "Cool", "Tide",
    ] {
        click(&mut app, name);
    }
    let canvas = app.find("Rosette");
    assert!(app.ctx.show_context_menu(&canvas));
    app.render();
    click(&mut app, "Petals");
    click(&mut app, "Pointed tips");
    click(&mut app, "File");
    let copy = click(&mut app, "Copy recipe");
    assert_eq!(
        copy.clipboard.as_deref(),
        Some("Tide   /   8 petals   /   Pointed")
    );
    click(&mut app, "Reset");
    app.render();
    app.find("Citrus   /   12 petals   /   Round");
    assert!(app.ctx.scene().modal_root().is_none());
}

#[test]
fn a_sampler_change_replaces_both_views_and_keeps_old_frames_immutable() {
    let mut app = App::page(Page::Images);
    let asset = |frame: &Frame| {
        let mut images = frame.textures().filter_map(|(id, tex)| match tex {
            zest::widgets::Texture::Image(image) => Some((id, image.filter())),
            _ => None,
        });
        let current = images.next().unwrap();
        assert!(images.next().is_none());
        assert_eq!(
            frame
                .display_list
                .images()
                .iter()
                .filter(|i| i.id == current.0)
                .count(),
            2
        );
        current
    };
    let original = app.render();
    let old = asset(&original);
    app.activate("Smooth sampling");
    let smooth = asset(&app.render());
    assert_ne!(smooth.0, old.0);
    assert_eq!(smooth.1, ImageFilter::Linear);
    assert_eq!(asset(&app.render()), smooth);
    assert_eq!(asset(&original).1, ImageFilter::Nearest);
    app.activate("Smooth sampling");
    assert_eq!(asset(&app.render()).1, ImageFilter::Nearest);

    let page = app
        .ctx
        .frame(FrameInput::new(360., 780.), |ui| app.gallery.ui(ui))
        .unwrap();
    for name in [
        "Color spectrum",
        "Copy hex",
        "Spectrum thumbnail",
        "Smooth sampling",
    ] {
        let target = app.find(name);
        let bounds = page.layout.bounds(target.id()).unwrap();
        assert_eq!(
            page.layout.visible_bounds(target.id()),
            Some(bounds),
            "{name}"
        );
    }
}

#[test]
fn map_reuses_labels_hits_station_names_and_zooms_without_scene_churn() {
    let mut app = App::page(Page::Map);
    let target = app.find("Transit network");
    let before = app.render();
    let bounds = before.layout.bounds(target.id()).unwrap();
    let center = Point::new(
        bounds.origin.x + bounds.size.width * 0.5,
        bounds.origin.y + bounds.size.height * 0.5,
    );
    // Inside the Museum label, outside its circular interchange marker.
    let label = Point::new(center.x - 44., center.y - 104.);
    assert!(app.ctx.handle_event(Event::press(label)));
    app.render();
    app.ctx.handle_event(Event::Release(label));
    app.render();
    let station = |app: &App, name| {
        app.ctx
            .semantics()
            .find_target(Query::new().named(name).value(&Value::Selected(true)))
            .unwrap()
    };
    station(&app, "Museum");
    assert!(app.ctx.handle_event(Event::Zoom {
        position: center,
        factor: 2.
    }));
    let after = app.render();
    assert_ne!(before.display_list, after.display_list);
    assert_eq!(after.stats.rasterized, 0);
    assert_eq!(after.layout.boxes().len(), before.layout.boxes().len());
    assert!(after.stats.primitives < before.stats.primitives);
    app.render();
    app.find("200%");
    app.activate("Harbor");
    app.render();
    station(&app, "Harbor");
    app.activate("Reset");
    app.render();
    app.find("100%");
    station(&app, "Central");
    assert!(target.is_live(app.ctx.scene()));
}

#[test]
fn timing_curve_and_spring_previews_are_interruptible_and_go_idle() {
    let mut app = App::page(Page::Canvas);
    app.activate("Play");
    let start = app.render_at(1);
    let moving = app.render_at(350);
    assert!(moving.layout.same_snapshot(&start.layout));
    assert_ne!(moving.display_list, start.display_list);
    assert!(moving.repaint_after.is_some());
    assert!(app.ctx.activate(&app.find("Reverse")));
    app.render_at(350);
    assert!(app.render_at(650).repaint_after.is_some());
    assert!(app.render_at(1300).repaint_after.is_none());
    assert!(app.ctx.activate(&app.find("Spring")));
    app.render_at(1310);
    assert!(app.ctx.activate(&app.find("Play")));
    app.render_at(1500);
    assert!(app.render_at(1750).repaint_after.is_some());
    assert!(app.render_at(4000).repaint_after.is_none());
}

#[test]
fn modal_captures_tabs_and_commits_or_discards_the_name() {
    let mut app = App::page(Page::Dialogs);
    let opener = app.find("Rename workspace");
    app.activate("Rename workspace");
    let field = app
        .ctx
        .semantics()
        .find_target(Query::new().named("Workspace name").role(Role::TextField))
        .unwrap();
    assert_eq!(app.ctx.scene().focused(), Some(field.id()));
    assert!(!app.ctx.activate(&opener));
    app.key(Key::Tab);
    assert_eq!(app.ctx.scene().focused(), Some(app.find("Cancel").id()));
    app.key(Key::Tab);
    assert_eq!(app.ctx.scene().focused(), Some(app.find("Save").id()));
    app.key(Key::Tab);
    assert_eq!(app.ctx.scene().focused(), Some(field.id()));
    app.key(Key::SelectAll);
    assert!(app.ctx.type_text(&field, "Студия"));
    app.render();
    app.key(Key::Enter);
    assert_eq!(app.ctx.scene().focused(), Some(opener.id()));
    assert!(app.ctx.scene().modal_root().is_none());
    assert!(!field.is_live(app.ctx.scene()));
    app.find("Студия");
    app.activate("Rename workspace");
    app.key(Key::SelectAll);
    app.key(Key::Delete);
    let save = app.find("Save");
    assert!(!app.ctx.activate(&save));
    app.key(Key::Escape);
    assert_eq!(app.ctx.scene().focused(), Some(opener.id()));
    app.find("Студия");
}

#[test]
fn stable_selection_across_list_jumps_and_reversal() {
    let mut app = App::page(Page::Lists);
    app.activate("Last");
    app.activate("Sample 100000");
    app.render();
    app.activate("First");
    assert!(
        app.ctx
            .semantics()
            .find(Query::new().named("Sample 100000"))
            .is_err()
    );
    app.activate("Reverse order");
    app.activate("Selected");
    app.render();
    let snap = app.ctx.semantics();
    let chosen = snap
        .find(
            Query::new()
                .named("Sample 100000")
                .value(&Value::Selected(true)),
        )
        .unwrap();
    let first = app
        .ctx
        .layout()
        .unwrap()
        .visible_bounds(&chosen.id)
        .unwrap();
    let next = app
        .ctx
        .layout()
        .unwrap()
        .visible_bounds(app.find("Sample 099999").id())
        .unwrap();
    assert!(first.origin.y < next.origin.y);
    assert!(snap.find_all(Query::new().role(Role::ProgressBar)).len() < 20);
}

#[test]
fn theme_code_and_inspector_share_the_running_example() {
    let mut app = App::page(Page::Canvas);
    let before = app.activate("Copy CSS").clipboard.unwrap();
    let curve = app.find("Bézier control points");
    assert!(app.ctx.focus(&curve));
    app.key(Key::Space);
    app.key(Key::Right);
    let after = app.activate("Copy CSS").clipboard.unwrap();
    assert_ne!(before, after);
    assert!(after.contains("0.49"), "{after}");
    app.activate("Dark");
    app.render();
    assert_eq!(app.ctx.theme, Theme::dark());
    app.activate("Source");
    assert_eq!(
        app.activate("Copy code").clipboard.as_deref(),
        Some(include_str!("canvas.rs"))
    );
    app.activate("Inspect");
    app.render();
    app.find("Frame inspector");
    app.activate("Preview");
    assert_eq!(app.activate("Copy CSS").clipboard, Some(after));
}

#[test]
fn dropdown_and_context_menu_share_current_workspace_actions() {
    let mut app = App::page(Page::Dialogs);
    app.activate("Actions");
    assert!(!app.ctx.activate(&app.find("Reset channels")));
    assert_eq!(
        app.activate("Copy name").clipboard.as_deref(),
        Some("Studio")
    );
    app.render();
    app.activate("Increase");
    app.render();
    assert!(app.ctx.show_context_menu(&app.find("Studio")));
    app.render();
    assert_eq!(
        app.activate("Copy setup").clipboard.as_deref(),
        Some("Studio · 4 channels")
    );
    app.render();
    app.activate("Actions");
    app.activate("Reset channels");
    app.render();
    app.find("03");
}

#[test]
fn preset_and_custom_widget_share_the_channel_count() {
    let mut app = App::page(Page::Dialogs);
    app.activate("Channel preset");
    app.activate("7.1.4 surround");
    app.render();
    app.find("12");
    assert!(!app.ctx.activate(&app.find("Increase")));
    app.activate("Decrease");
    app.render();
    app.find("11");
    assert_eq!(
        app.ctx
            .semantics()
            .node(app.find("Channel preset").id())
            .unwrap()
            .value,
        Some(Value::Choice {
            selected: None,
            expanded: false
        })
    );
}

#[test]
fn commands_filter_navigate_and_respect_the_active_dialog() {
    let mut app = App::page(Page::Controls);
    assert!(
        app.ctx
            .handle_event(Event::Shortcut(Shortcut::command('k')))
    );
    app.render();
    let search = app.find("Find a command");
    assert_eq!(app.ctx.scene().focused(), Some(search.id()));
    assert!(app.ctx.type_text(&search, "tHeMe"));
    app.render();
    app.key(Key::Down);
    app.key(Key::Enter);
    app.render();
    assert_eq!(app.ctx.theme, Theme::dark());
    assert!(app.ctx.scene().modal_root().is_none());
    app.activate("Command palette");
    app.activate("Go to Dialogs");
    app.render();
    app.activate("Rename workspace");
    app.ctx
        .handle_event(Event::Shortcut(Shortcut::command('1')));
    app.render();
    app.ctx
        .handle_event(Event::Shortcut(Shortcut::command('k')));
    app.render();
    assert_eq!(app.gallery.page, Page::Dialogs);
    app.find("Save");
    app.key(Key::Escape);
    app.ctx
        .handle_event(Event::Shortcut(Shortcut::command('2')));
    app.render();
    assert_eq!(app.gallery.page, Page::Text);
    app.ctx
        .handle_event(Event::Shortcut(Shortcut::command('i').shift()));
    app.render();
    app.find("Frame inspector");
}

#[test]
fn layer_mixer_shortcut_selection_copy_and_original_preview() {
    use zest::paint::Primitive;
    let mut app = App::page(Page::Controls);
    app.ctx
        .handle_event(Event::Shortcut(Shortcut::command('0')));
    let first = app.render();
    assert_eq!(app.gallery.page, Page::Layers);
    let layers = |frame: &Frame| {
        frame
            .display_list
            .primitives()
            .filter_map(|cmd| {
                if let Primitive::Layer { layer, .. } = cmd {
                    Some(layer)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        layers(&first),
        [Layer::IDENTITY.saturation(1.08), Layer::opacity(0.84)]
    );
    let set = |app: &mut App, name, value| {
        let id = app
            .ctx
            .semantics()
            .find_target(Query::new().role(Role::Slider).named(name))
            .unwrap();
        assert!(app.ctx.set_value(&id, value));
        app.render();
    };
    let copy = |app: &mut App| app.activate("Copy layer Rust").clipboard.unwrap();
    let default = copy(&mut app);
    app.activate("Boats");
    set(&mut app, "Opacity", 47.);
    set(&mut app, "Brightness", 125.);
    set(&mut app, "Saturation", 0.);
    set(&mut app, "Contrast", 86.);
    let settings = copy(&mut app);
    assert_eq!(
        settings,
        "let layer = Layer::opacity(0.47)\n    .saturation(0.00)\n    .brightness(1.25)\n    .contrast(0.86);"
    );
    assert_eq!(layers(&app.render()).len(), 3);
    app.activate("Original");
    assert!(layers(&app.render()).is_empty());
    app.activate("Original");
    assert_eq!(copy(&mut app), settings);
    app.activate("Peaks");
    assert_eq!(copy(&mut app), default);
    app.activate("Boats");
    assert_eq!(copy(&mut app), settings);
    app.activate("Reset");
    assert_eq!(copy(&mut app), default);
    assert_eq!(layers(&app.render()), layers(&first));
    app.activate("Source");
    assert_eq!(
        app.activate("Copy code").clipboard.as_deref(),
        Some(include_str!("layers.rs"))
    );
}

#[test]
fn gradient_editor_exports_current_geometry_and_colors_and_keeps_source_available() {
    let mut app = App::page(Page::Controls);
    app.ctx
        .handle_event(Event::Shortcut(Shortcut::command('9')));
    let first = app.render();
    assert_eq!(app.gallery.page, Page::Gradients);
    assert_eq!(first.display_list.gradients().len(), 5);
    let code = |app: &mut App| app.activate("Copy gradient Rust").clipboard.unwrap();
    let original = code(&mut app);
    assert!(original.starts_with("let fill = Gradient::conic("));
    assert!(original.contains("0x11d6d1"));
    app.activate("Linear");
    assert!(app.ctx.set_value(&app.find("Angle"), 45.));
    app.render();
    let linear = code(&mut app);
    assert!(linear.starts_with("let fill = Gradient::angled(0.7853982, ["));
    app.activate("Radial");
    assert!(app.ctx.set_value(&app.find("Radius"), 40.));
    app.render();
    app.activate("Next stop");
    app.render();
    assert!(
        app.ctx
            .replace_text(&app.find("Stop color hex"), "#1f203080")
    );
    app.render();
    let radial = code(&mut app);
    assert!(radial.contains("Gradient::radial([0.5, 0.5], [0.4, 0.4]"));
    assert!(radial.contains("Color::rgb(0x1f2030).alpha(128).linear()"));
    assert!(!radial.contains("0xffec99"));
    app.activate("Add stop");
    assert_eq!(code(&mut app).lines().count(), radial.lines().count() + 1);
    app.activate("Remove stop");
    assert_eq!(code(&mut app), radial);
    app.activate("Layers");
    assert_eq!(app.render().display_list.gradients().len(), 2);
    app.activate("Reset");
    assert_eq!(code(&mut app), original);
    app.activate("Source");
    assert_eq!(
        app.activate("Copy code").clipboard.as_deref(),
        Some(include_str!("gradients.rs"))
    );
}

#[test]
fn gradient_slider_stays_put_and_hex_drafts_belong_to_one_stop() {
    let mut app = App::page(Page::Gradients);
    for (mode, name, min, max) in [
        ("Linear", "Angle", 0., 360.),
        ("Radial", "Radius", 10., 100.),
    ] {
        app.activate(mode);
        for width in [340., 375., 720., 952., 1100.] {
            let render = |app: &mut App| {
                app.ctx
                    .frame(FrameInput::new(width, 740.), |ui| app.gallery.ui(ui))
                    .unwrap()
            };
            // Switching between one and two columns replaces the slider.
            render(&mut app);
            let id = app.find(name);
            let mut track = None;
            for value in [min, max] {
                assert!(app.ctx.set_value(&id, value));
                render(&mut app);
                let frame = render(&mut app);
                let rect = frame.layout.bounds(id.id()).unwrap();
                assert_eq!(*track.get_or_insert(rect), rect, "{name} at {width}");
                assert!(rect.size.width >= 88., "{name} at {width}: {rect:?}");
                assert_eq!(frame.layout.visible_bounds(id.id()), Some(rect));
            }
        }
    }
    // The end stops have matching colors to close the conic gradient.
    app.activate("Previous stop");
    app.activate("Previous stop");
    let hex = |app: &App, text: &str| {
        app.ctx
            .semantics()
            .find_target(
                Query::new()
                    .named("Stop color hex")
                    .value(&Value::Text(text.into())),
            )
            .is_ok()
    };
    assert!(hex(&app, "#2a166c"));
    assert!(app.ctx.replace_text(&app.find("Stop color hex"), "#12"));
    app.render();
    assert!(hex(&app, "#12"));
    app.render();
    assert!(!app.ctx.activate(&app.find("Copy gradient Rust")));
    app.activate("Previous stop");
    assert!(hex(&app, "#2a166c"));
    app.render();
    assert!(app.activate("Copy gradient Rust").clipboard.is_some());
}

#[test]
fn gradient_toolbar_and_preview_fit_on_small_screens() {
    let mut app = App::page(Page::Gradients);
    for (w, h) in [(340., 640.), (375., 812.), (1100., 740.)] {
        let frame = app
            .ctx
            .frame(FrameInput::new(w, h), |ui| app.gallery.ui(ui))
            .unwrap();
        let mut toolbar_y = None;
        for name in [
            "Add stop",
            "Remove stop",
            "Reset",
            "Copy gradient Rust",
            "Layered gradient",
        ] {
            let target = app.find(name);
            let bounds = frame.layout.bounds(target.id()).unwrap();
            assert_eq!(
                frame.layout.visible_bounds(target.id()),
                Some(bounds),
                "{name} at {w}"
            );
            if name != "Layered gradient" {
                assert!(bounds.size.width >= 44. && bounds.size.height >= 44.);
                assert_eq!(*toolbar_y.get_or_insert(bounds.origin.y), bounds.origin.y);
            }
        }
    }
}

#[test]
fn palette_and_preview_fit_on_a_phone_and_the_sidebar_fits_on_desktop() {
    let mut app = App::page(Page::Colors);
    for (w, h) in [(360., 780.), (1100., 740.)] {
        let frame = app
            .ctx
            .frame(FrameInput::new(w, h), |ui| app.gallery.ui(ui))
            .unwrap();
        for name in ["Sunset over water", "Copy Swatch hex", "High contrast"] {
            if w < 780. && name == "High contrast" {
                continue;
            }
            let target = app.find(name);
            let b = frame.layout.bounds(target.id()).unwrap();
            assert!(!b.is_empty());
            assert_eq!(
                frame.layout.visible_bounds(target.id()),
                Some(b),
                "{name} at {w}x{h}"
            );
        }
    }
}

#[test]
fn a_custom_palette_round_trips_into_css_and_a_draft_theme() {
    let mut app = App::page(Page::Colors);
    let initial = app.activate("Copy palette CSS").clipboard.unwrap();
    assert!(initial.contains("--water: #15529e;"));
    app.activate("Edit Water");
    assert!(app.ctx.replace_text(&app.find("Swatch hex"), "#b32c67aa"));
    app.render();
    let css = app.activate("Copy palette CSS").clipboard.unwrap();
    assert_eq!(css, initial.replace("#15529e", "#b32c67aa"));
    app.activate("Reset");
    assert_eq!(app.activate("Copy palette CSS").clipboard.unwrap(), initial);

    app.activate("Edit theme");
    app.activate("Custom color");
    let input = app.find("Accent color hex");
    assert!(app.ctx.replace_text(&input, "#12"));
    app.render();
    assert!(!app.ctx.activate(&app.find("Apply")));
    assert!(!app.ctx.activate(&app.find("Copy JSON")));
    assert!(app.ctx.replace_text(&input, "#ff9933"));
    app.render();
    let output = app.activate("Copy JSON").clipboard.unwrap();
    let custom = Theme::from_json(&output).unwrap();
    assert_eq!(custom.colors.accent, Color::rgb(0xff9933));
    assert_eq!(custom.colors.on_accent, Color::BLACK);
    app.activate("Apply");
    app.render();
    assert_eq!(app.ctx.theme, custom);
}

#[test]
fn theme_preview_can_be_cancelled_exported_applied_and_reset() {
    let mut app = App::page(Page::Controls);
    let original = app.ctx.theme;
    app.activate("Edit theme");
    app.activate("Accent Jade");
    assert_eq!(app.ctx.theme.colors.accent, Color::rgb(0x008765));
    app.key(Key::Escape);
    app.render();
    assert_eq!(app.ctx.theme, original);
    assert_eq!(app.ctx.scene().focused(), Some(app.find("Edit theme").id()));

    assert!(
        app.ctx
            .handle_event(Event::Shortcut(Shortcut::command('T').shift()))
    );
    app.render();
    let radius = app.find("Corner radius");
    assert!(app.ctx.set_value(&radius, 17.0));
    app.render();
    app.activate("Animate transitions");
    let output = app.activate("Copy JSON").clipboard.unwrap();
    let custom = Theme::from_json(&output).unwrap();
    assert_eq!(custom.radius, 17.0);
    assert!(custom.transition.is_zero());
    app.activate("Apply");
    app.render();
    assert_eq!(app.ctx.theme, custom);
    assert!(app.gallery.themes.custom);
    app.activate("Light");
    app.render();
    assert_eq!(app.ctx.theme, original);
    assert!(!app.gallery.themes.custom);
}

#[test]
fn dragging_a_theme_over_the_gallery_never_reads_it_until_drop() {
    let mut app = App::page(Page::Controls);
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("themes/orchard.json");
    app.ctx.handle_event(Event::HoveredFile(path.clone()));
    app.render();
    app.find("Drop a JSON theme to preview it here.");
    assert!(!app.gallery.themes.custom);
    let (tx, rx) = std::sync::mpsc::channel();
    app.ctx.set_repaint_callback(move || {
        let _ = tx.send(());
    });
    app.ctx.handle_event(Event::DroppedFile(path.clone()));
    app.render();
    rx.recv_timeout(Duration::from_secs(8)).unwrap();
    app.render();
    app.render();
    assert_eq!(app.ctx.theme, Theme::read_json(&path).unwrap());
    app.find("Live theme    /    orchard.json");
    app.activate("Dark");
    app.render();
    assert_eq!(app.ctx.theme, Theme::dark());
}
