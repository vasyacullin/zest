use super::*;

#[derive(Default)]
struct View {
    items: std::collections::HashMap<&'static str, (V, V)>,
    selected: Vec<&'static str>,
    focused: Option<&'static str>,
    side: bool,
    disabled: bool,
    visible: bool,
}

impl View {
    fn mark(&mut self, ui: &Ui, label: &'static str) {
        self.items
            .insert(label, (ui.item_rect_min(), ui.item_rect_max()));
        if ui.is_item_focused() {
            self.focused = Some(label);
        }
    }

    fn commands(&mut self, ui: &Ui) {
        if self.visible {
            let _enabled = ui.begin_disabled_with_cond(self.disabled);
            ui.menu("File", || {
                if ui.menu_item_enabled_selected_no_shortcut("Locked", false, false) {
                    self.selected.push("Locked");
                }
                self.mark(ui, "Locked");
                ui.menu("Export", || {
                    ui.menu("Raster", || {
                        if ui.menu_item("PNG") {
                            self.selected.push("PNG");
                        }
                        self.mark(ui, "PNG");
                        if ui.menu_item("JPEG") {
                            self.selected.push("JPEG");
                        }
                        self.mark(ui, "JPEG");
                    });
                    self.mark(ui, "Raster");
                    if ui.menu_item("SVG") {
                        self.selected.push("SVG");
                    }
                    self.mark(ui, "SVG");
                });
                self.mark(ui, "Export");
                if ui.menu_item("Save") {
                    self.selected.push("Save");
                }
                self.mark(ui, "Save");
            });
            self.mark(ui, "File");
        }
        ui.menu("View", || {
            if ui.menu_item("Grid") {
                self.selected.push("Grid");
            }
            self.mark(ui, "Grid");
        });
        self.mark(ui, "View");
        if ui.menu_item("Help") {
            self.selected.push("Help");
        }
        self.mark(ui, "Help");
    }

    fn frame(&mut self, context: &mut Context) {
        self.items.clear();
        self.focused = None;
        let ui = context.frame();
        ui.window("Editor")
            .position([12., 14.], Condition::Always)
            .size(
                [ui.io().display_size()[0].min(452.) - 24., 410.],
                Condition::Always,
            )
            .flags(WindowFlags::NO_TITLE_BAR)
            .build(|| {
                if self.side {
                    ui.vertical_menu(|| self.commands(ui));
                } else {
                    ui.menu_bar(|| self.commands(ui));
                }
                if ui.button("Outside") {
                    self.selected.push("Outside");
                }
                self.mark(ui, "Outside");
            });
        context.render();
    }

    fn key(&mut self, context: &mut Context, key: Key) {
        context.io_mut().add_key_event(key, true);
        context.io_mut().add_key_event(key, false);
        self.frame(context);
    }

    fn click(&mut self, context: &mut Context, name: &str) {
        let (a, b) = self.items[name];
        self.click_at(context, [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]);
    }

    fn click_at(&mut self, context: &mut Context, pos: V) {
        context.io_mut().add_mouse_pos_event(pos);
        context
            .io_mut()
            .add_mouse_button_event(MouseButton::Left, true);
        self.frame(context);
        context
            .io_mut()
            .add_mouse_button_event(MouseButton::Left, false);
        self.frame(context);
    }

    fn new(side: bool, width: f32) -> (Self, Context) {
        let mut context = Context::create();
        context.io_mut().set_display_size([width, 540.]);
        let mut view = Self {
            side,
            visible: true,
            ..Self::default()
        };
        view.frame(&mut context);
        (view, context)
    }
}

#[test]
fn f10_and_arrows_traverse_the_menu_and_escape_only_pops_one_level() {
    let (mut view, mut ctx) = View::new(false, 1140.);
    assert_eq!(view.items["File"].0[1], view.items["View"].0[1]);
    assert!(view.items["File"].1[0] < view.items["View"].0[0]);
    for (key, focus) in [
        (Key::F10, "File"),
        (Key::RightArrow, "View"),
        (Key::LeftArrow, "File"),
        (Key::DownArrow, "Export"),
        (Key::RightArrow, "Raster"),
        (Key::Enter, "PNG"),
        (Key::DownArrow, "JPEG"),
        (Key::Escape, "Raster"),
        (Key::LeftArrow, "Export"),
        (Key::End, "Save"),
        (Key::RightArrow, "Grid"),
        (Key::LeftArrow, "Export"),
        (Key::RightArrow, "Raster"),
        (Key::Space, "PNG"),
    ] {
        view.key(&mut ctx, key);
        assert_eq!(view.focused, Some(focus), "{key:?}");
    }
    view.key(&mut ctx, Key::Enter);
    view.frame(&mut ctx);
    assert_eq!(view.selected, ["PNG"]);
    assert_eq!(view.focused, Some("File"));
    assert!(ctx.ui.state.borrow().popups.is_empty());
    assert!(ctx.ui.draw.borrow().layers.len() >= 6);
}

#[test]
fn side_menu_anchors_nested_popups_and_restores_normal_window_input() {
    let (mut view, mut ctx) = View::new(true, 1160.);
    assert!(view.items["File"].1[1] < view.items["View"].0[1]);
    for (opener, child) in [("File", "Export"), ("Export", "Raster"), ("Raster", "JPEG")] {
        view.click(&mut ctx, opener);
        view.frame(&mut ctx);
        assert!(view.items[child].0[0] > view.items[opener].1[0]);
    }
    view.click(&mut ctx, "JPEG");
    assert_eq!(view.selected, ["JPEG"]);
    assert!(ctx.ui.state.borrow().popups.is_empty());
    view.frame(&mut ctx);
    view.click(&mut ctx, "File");
    view.click(&mut ctx, "Outside");
    assert_eq!(view.selected, ["JPEG"]);
    assert!(ctx.ui.state.borrow().popups.is_empty());
    view.click(&mut ctx, "Outside");
    assert_eq!(view.selected, ["JPEG", "Outside"]);
}

#[test]
fn header_switching_and_removed_branches_do_not_trap_clicks() {
    let (mut view, mut ctx) = View::new(false, 960.);
    view.click(&mut ctx, "File");
    let (a, b) = view.items["View"];
    ctx.io_mut()
        .add_mouse_pos_event([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]);
    view.frame(&mut ctx);
    assert!(view.items.contains_key("Grid"));
    assert!(!view.items.contains_key("Save"));
    view.click(&mut ctx, "File");
    assert!(view.items.contains_key("Save"));
    view.disabled = true;
    view.frame(&mut ctx);
    assert!(ctx.ui.state.borrow().popups.is_empty());
    view.disabled = false;
    view.frame(&mut ctx);
    view.click(&mut ctx, "File");
    view.visible = false;
    view.frame(&mut ctx);
    assert!(ctx.ui.state.borrow().popups.is_empty());
}

#[test]
fn narrow_cascade_keeps_the_innermost_popup_on_screen() {
    let (mut view, mut ctx) = View::new(false, 300.);
    for key in [Key::F10, Key::DownArrow, Key::RightArrow, Key::RightArrow] {
        view.key(&mut ctx, key);
    }
    view.frame(&mut ctx);
    let (a, b) = view.items["PNG"];
    assert!(a[0] >= 0. && b[0] <= 300.);
    assert!(a[1] >= 0. && b[1] <= 540.);
    view.click(&mut ctx, "PNG");
    assert_eq!(view.selected, ["PNG"]);
}

#[test]
fn a_third_column_cannot_flip_on_top_of_the_first_one() {
    let (mut view, mut ctx) = View::new(false, 540.);
    for key in [Key::F10, Key::DownArrow, Key::RightArrow, Key::RightArrow] {
        view.key(&mut ctx, key);
    }
    view.frame(&mut ctx);
    let top = ctx.ui.state.borrow().popups[2].origin;
    let first = view.items["Export"];
    assert!(top[0] > first.1[0]);
    assert_eq!(top[0], ctx.ui.state.borrow().popups[1].origin[0]);
    view.click_at(&mut ctx, add(top, [24., 16.]));
    view.frame(&mut ctx);
    assert!(!view.items.contains_key("PNG"));
    assert_eq!(view.focused, Some("Raster"));
    assert!(view.selected.is_empty());
}

#[test]
fn compact_back_stays_clickable_while_keyboard_scrolls_to_either_end() {
    fn frame(ctx: &mut Context, key: Option<Key>) -> Option<(V, V, V)> {
        if let Some(key) = key {
            ctx.io_mut().add_key_event(key, true);
            ctx.io_mut().add_key_event(key, false);
        }
        let ui = ctx.frame();
        let mut bounds = None;
        ui.menu_bar(|| {
            ui.menu("File", || {
                ui.menu("Recent", || {
                    let back = ui.item_rect_min();
                    let first = ui.cursor_screen_pos();
                    for i in 0..36 {
                        assert!(!ui.menu_item(format!("Document {i}")));
                    }
                    bounds = Some((back, first, ui.item_rect_max()));
                });
            });
        });
        ctx.render();
        bounds
    }
    let mut ctx = Context::create();
    ctx.io_mut().set_display_size([310., 270.]);
    frame(&mut ctx, None);
    frame(&mut ctx, Some(Key::F10));
    frame(&mut ctx, Some(Key::DownArrow));
    frame(&mut ctx, Some(Key::RightArrow));
    let (back, first, _) = frame(&mut ctx, None).unwrap();
    frame(&mut ctx, Some(Key::End));
    let (bottom_back, scrolled, last) = frame(&mut ctx, None).unwrap();
    assert_eq!(bottom_back, back);
    assert!(scrolled[1] < first[1] && last[1] <= 270.);
    frame(&mut ctx, Some(Key::Home));
    assert_eq!(frame(&mut ctx, None).unwrap().1, first);
    frame(&mut ctx, Some(Key::End));
    frame(&mut ctx, None);
    ctx.io_mut().add_mouse_pos_event(add(back, [10., 6.]));
    for down in [true, false] {
        ctx.io_mut().add_mouse_button_event(MouseButton::Left, down);
        frame(&mut ctx, None);
    }
    assert!(frame(&mut ctx, None).is_none());
    assert_eq!(ctx.ui.state.borrow().popups.len(), 1);
}

#[test]
fn a_regular_popup_blocks_the_previous_menu_selection() {
    let mut ctx = Context::create();
    ctx.io_mut().set_display_size([960., 540.]);
    let mut invoked = false;
    for (i, key) in [None, Some(Key::F10), None, Some(Key::Enter)]
        .into_iter()
        .enumerate()
    {
        if let Some(key) = key {
            ctx.io_mut().add_key_event(key, true);
            ctx.io_mut().add_key_event(key, false);
        }
        let ui = ctx.frame();
        if i == 2 {
            ui.open_popup("Confirm");
        }
        ui.menu_bar(|| {
            if ui.menu_item("Delete") {
                invoked = true;
            }
            if i == 1 {
                assert!(ui.is_item_focused());
            }
        });
        ui.popup("Confirm", || ui.text("Confirm operation"));
        ctx.render();
    }
    assert!(!invoked);
    assert!(ctx.ui.is_popup_open("Confirm"));
}

#[test]
fn a_custom_editor_keeps_function_keys_until_text_input_ends() {
    let mut ctx = Context::create();
    ctx.io_mut().set_display_size([800., 600.]);
    for i in 0..3 {
        if i != 0 {
            ctx.io_mut().add_key_event(Key::F10, true);
            ctx.io_mut().add_key_event(Key::F10, false);
        }
        let ui = ctx.frame();
        assert_eq!(ui.io().has_keyboard_input(), i != 0);
        if i == 0 {
            ui.io().request_text_input();
        }
        ui.menu_bar(|| {
            assert!(!ui.menu_item("Edit"));
            assert_eq!(ui.is_item_focused(), i == 2);
        });
        ctx.render();
        assert!(!ctx.io_mut().has_keyboard_input());
    }
}
