#![cfg(feature = "default-fonts")]
use zest_core::semantics::{SemanticQuery, SemanticTarget};
use zest_text::{Selection, raster::MAX_TEXT_BYTES};
use zest_widgets::prelude::*;

fn note(ctx: &Context) -> SemanticTarget {
    ctx.semantics()
        .find_target(SemanticQuery::new().named("Note"))
        .unwrap()
}
fn frame(
    ctx: &mut Context,
    buffer: &mut TextBuffer,
    multiline: bool,
    limit: usize,
) -> (Frame, Response) {
    let mut result = None;
    let mut input = FrameInput::new(380.0, 206.0);
    input.scale = ScaleFactor::new(1.35).unwrap();
    let f = ctx
        .frame(input, |ui| {
            let editor = TextEdit::new(buffer).named("Note").byte_limit(limit);
            result = Some(ui.add(if multiline {
                editor.multiline(150.0)
            } else {
                editor
            }));
        })
        .unwrap();
    (f, result.unwrap())
}

#[test]
fn external_selection_checks_current_text_focus_and_grapheme_boundaries() {
    let mut ctx = Context::new();
    let mut text = TextBuffer::new("a\u{301}👩🏽‍💻!");
    frame(&mut ctx, &mut text, false, MAX_TEXT_BYTES);
    let target = note(&ctx);
    let start = "a\u{301}".len();
    let end = text.text().len() - 1;
    for invalid in [1, 2, start + '👩'.len_utf8(), usize::MAX] {
        assert!(!ctx.select_text(&target, Selection::new(start, invalid)));
    }
    assert!(ctx.scene().focused().is_none());
    assert!(ctx.select_text(&target, Selection::new(end, start)));
    let (_, response) = frame(&mut ctx, &mut text, false, MAX_TEXT_BYTES);
    assert!(!response.changed() && !response.input_rejected());
    assert_eq!(ctx.selected_text(), Some("👩🏽‍💻"));
    assert_eq!(text.selection(), Selection::new(end, start));
    assert!(ctx.select_text(&target, Selection::caret(start)));
    text = TextBuffer::new("other");
    let (_, response) = frame(&mut ctx, &mut text, false, MAX_TEXT_BYTES);
    assert!(response.input_rejected());
    assert_eq!(text.selection(), Selection::caret(5));
    ctx.handle_event(Event::Preedit("abc".into(), None));
    frame(&mut ctx, &mut text, false, MAX_TEXT_BYTES);
    assert!(!ctx.select_text(&target, Selection::caret(0)));
    assert!(ctx.editor_snapshot(target.id()).is_none());
}

#[test]
fn trimming_releases_pixels_preserves_layout_and_keeps_composition_live() {
    let mut ctx = Context::new();
    let mut text = TextBuffer::new("Длинная строка ".repeat(150));
    frame(&mut ctx, &mut text, false, MAX_TEXT_BYTES);
    let target = note(&ctx);
    assert!(ctx.focus(&target));
    let (before, _) = frame(&mut ctx, &mut text, false, MAX_TEXT_BYTES);
    let refs: Vec<_> = before
        .textures()
        .map(|(_, t)| match t {
            zest_widgets::Texture::Text(t) => std::sync::Arc::downgrade(t),
            _ => unreachable!(),
        })
        .collect();
    assert!(!refs.is_empty());
    assert!(ctx.glyph_cache_stats().bytes > 0);
    ctx.trim_memory();
    ctx.trim_memory();
    assert_eq!(ctx.glyph_cache_stats().entries, 0);
    assert!(refs.iter().all(|r| r.strong_count() == 1));
    let (restored, _) = frame(&mut ctx, &mut text, false, MAX_TEXT_BYTES);
    assert!(ctx.glyph_cache_stats().bytes > 0);
    assert_eq!(before.ime_cursor, restored.ime_cursor);
    assert_eq!(restored.stats.shaped, 0);
    assert!(!restored.stats.layout.performed);
    assert_eq!(restored.stats.rasterized, refs.len());
    assert!(
        before
            .textures()
            .all(|(id, _)| restored.texture(id).is_none())
    );
    for (old, new) in before
        .display_list
        .images()
        .iter()
        .zip(restored.display_list.images())
    {
        assert_eq!(
            before.texture(old.id).unwrap().rgba8(),
            restored.texture(new.id).unwrap().rgba8()
        );
    }
    drop(before);
    assert!(refs.iter().all(|r| r.upgrade().is_none()));
    let (idle, _) = frame(&mut ctx, &mut text, false, MAX_TEXT_BYTES);
    assert_eq!(idle.stats.rasterized, 0);

    ctx.handle_event(Event::key(Key::SelectAll, true));
    frame(&mut ctx, &mut text, false, MAX_TEXT_BYTES);
    ctx.trim_memory();
    assert_eq!(ctx.selected_text(), Some(text.text()));
    ctx.handle_event(Event::Preedit("ми".into(), None));
    frame(&mut ctx, &mut text, false, MAX_TEXT_BYTES);
    ctx.trim_memory();
    assert_eq!(note(&ctx), target);
    assert!(ctx.composing());
    ctx.handle_event(Event::Commit("мир".into()));
    frame(&mut ctx, &mut text, false, MAX_TEXT_BYTES);
    assert_eq!(text.text(), "мир");
    assert!(!ctx.composing());
}

#[test]
fn long_single_line_scrolls_to_caret_and_reuses_visible_tiles() {
    let mut ctx = Context::new();
    let mut text = TextBuffer::new("Длинная строка ".repeat(150));
    let (start, _) = frame(&mut ctx, &mut text, false, MAX_TEXT_BYTES);
    assert!(ctx.focus(&note(&ctx)));
    let (end, _) = frame(&mut ctx, &mut text, false, MAX_TEXT_BYTES);
    assert!(end.ime_cursor.is_some());
    let caret = end.ime_cursor.unwrap().origin;
    assert!(caret.x > 300.0 && caret.y < 70.0);
    assert!(
        end.textures()
            .all(|(_, p)| p.as_text().unwrap().metrics.lines == 1 && p.width() <= 512)
    );
    assert!(start.textures().all(|(id, _)| end.texture(id).is_none()));
    let (idle, _) = frame(&mut ctx, &mut text, false, MAX_TEXT_BYTES);
    assert_eq!(idle.stats.shaped, 0);
    assert_eq!(idle.stats.rasterized, 0);
    ctx.handle_event(Event::key(Key::Home, true));
    let (home, _) = frame(&mut ctx, &mut text, false, MAX_TEXT_BYTES);
    assert!(home.ime_cursor.unwrap().origin.x < 36.0);
    assert_eq!(text.selection().head, 0);
}

#[test]
fn multiline_tile_cache_is_bounded_by_the_viewport_and_selection_stays_live() {
    let mut ctx = Context::new();
    let mut text = TextBuffer::new("Пример abc مرحبا\n".repeat(750));
    let (first, _) = frame(&mut ctx, &mut text, true, MAX_TEXT_BYTES);
    assert!(ctx.focus(&note(&ctx)));
    let (last, _) = frame(&mut ctx, &mut text, true, MAX_TEXT_BYTES);
    assert!(last.ime_cursor.is_some());
    assert!(last.stats.texture_bytes <= 4 * 512 * 256 * 4);
    assert!(first.textures().all(|(id, _)| last.texture(id).is_none()));
    ctx.handle_event(Event::key(Key::SelectAll, true));
    frame(&mut ctx, &mut text, true, MAX_TEXT_BYTES);
    assert_eq!(ctx.selected_text(), Some(text.text()));
    ctx.handle_event(Event::Text("New".into()));
    let (small, r) = frame(&mut ctx, &mut text, true, MAX_TEXT_BYTES);
    assert!(r.changed());
    assert_eq!(text.text(), "New");
    assert!(small.stats.texture_bytes < 4096 * 4);
}

#[test]
fn large_paste_and_ime_commit_are_atomic_and_respect_selection_bytes() {
    let mut ctx = Context::new();
    let mut text = TextBuffer::new("x");
    frame(&mut ctx, &mut text, false, 5);
    assert!(ctx.type_text(&note(&ctx), "ай"));
    let (_, edit) = frame(&mut ctx, &mut text, false, 5);
    assert!(edit.changed() && !edit.input_rejected());
    assert_eq!(text.text(), "xай");
    ctx.handle_event(Event::key(Key::SelectAll, true));
    ctx.handle_event(Event::Text("界".repeat(30000)));
    let (_, edit) = frame(&mut ctx, &mut text, false, 5);
    assert!(edit.input_rejected() && !edit.changed());
    assert_eq!(text.selected_text(), "xай");
    ctx.handle_event(Event::Preedit("one".into(), None));
    frame(&mut ctx, &mut text, false, 5);
    ctx.handle_event(Event::Commit("123456".into()));
    let (_, edit) = frame(&mut ctx, &mut text, false, 5);
    assert!(edit.input_rejected() && !ctx.composing());
    assert_eq!(text.selected_text(), "xай");
    ctx.handle_event(Event::Commit("а\r\nя".into()));
    let (_, edit) = frame(&mut ctx, &mut text, false, 5);
    assert!(edit.changed() && !edit.input_rejected());
    assert_eq!(text.text(), "а я");
}
