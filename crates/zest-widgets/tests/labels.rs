#![cfg(feature = "default-fonts")]
use unicode_segmentation::UnicodeSegmentation;
use zest_core::semantics::SemanticQuery;
use zest_widgets::prelude::*;

fn render(ctx: &mut Context, text: &str, width: f64, dpi: f64) -> (Frame, Response) {
    let mut input = FrameInput::new(width, 60.);
    input.scale = ScaleFactor::new(dpi).unwrap();
    let mut response = None;
    let frame = ctx
        .frame(input, |ui| {
            response = Some(ui.add(Label::new(text).ellipsize()));
        })
        .unwrap();
    (frame, response.unwrap())
}

#[test]
fn borrowed_and_owned_controls_share_identity_layout_and_paint() -> Result<(), UiError> {
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill().gap(4.);
    let input = FrameInput::new(172., 280.);
    let title = "Доход · Café e\u{301} 👩🏽‍💻 · профиль";
    let body = "A long wrapped line in the report body.";
    let action = "Сохранить";
    let owned = ctx.frame(input, |ui| {
        ui.add_keyed_ref("title", Label::new(title).heading().ellipsize());
        ui.add_keyed_ref("body", Label::new(body).named("Body"));
        ui.add_keyed_ref("action", Button::new(action).primary().rounded(6.));
    })?;
    let button = ctx
        .semantics()
        .find_target(SemanticQuery::new().named(action))
        .unwrap();
    let mut ids = Vec::new();
    let borrowed = ctx.frame(input, |ui| {
        let mut scratch = String::from(title);
        let heading = ui.add_keyed_ref("title", Label::borrowed(&scratch).heading().ellipsize());
        assert!(heading.truncated());
        ids.push(heading.id);
        scratch.clear();
        scratch.push_str(body);
        ids.push(
            ui.add_keyed_ref("body", Label::borrowed(&scratch).named("Body"))
                .id,
        );
        scratch.clear();
        scratch.push_str(action);
        let response = ui.add_keyed_ref("action", Button::borrowed(&scratch).primary().rounded(6.));
        assert_eq!(&response.id, button.id());
        scratch.clear();
    })?;
    assert_eq!(owned.display_list, borrowed.display_list);
    assert_eq!(borrowed.stats.scene, zest_core::UpdateStats::default());
    assert!(!borrowed.stats.layout.performed);
    assert_eq!((borrowed.stats.shaped, borrowed.stats.rasterized), (0, 0));
    let shown = ctx.displayed_label(&ids[0]).unwrap();
    assert!(shown.ends_with('…'));
    assert_eq!(ctx.displayed_label(&ids[1]), Some(body));
    assert_eq!(
        ctx.semantics()
            .find(SemanticQuery::new().named(title))
            .unwrap()
            .id,
        ids[0]
    );
    assert_eq!(
        ctx.semantics()
            .find(SemanticQuery::new().named("Body"))
            .unwrap()
            .id,
        ids[1]
    );
    assert!(ctx.focus(&button));
    assert!(ctx.activate(&button));
    ctx.frame(input, |ui| {
        let response = ui.add_keyed_ref("action", Button::borrowed("Save").primary());
        assert!(response.clicked() && response.has_focus());
    })?;
    Ok(())
}

#[test]
fn borrowed_text_reuses_scratch_across_failed_frames_and_trimming() -> Result<(), UiError> {
    let mut ctx = Context::new();
    let input = FrameInput::new(440., 240.);
    let raw = "a\r\nб\u{2028}e\u{301}";
    let flat = "a б e\u{301}";
    let mut display = Vec::new();
    let mut declare = |ui: &mut Ui<'_>| {
        display.clear();
        display.push(ui.label_ref("first").id);
        display.push(ui.add(Label::borrowed(raw).single_line()).id);
        display.push(ui.add(Label::borrowed(raw).ellipsize()).id);
        display.push(ui.add(Label::borrowed("").no_wrap()).id);
        let caption = "next ".repeat(120);
        ui.button_ref(&caption);
    };
    let previous = ctx.frame(input, &mut declare)?;
    let bad = ctx.frame(input, |ui| {
        ui.label_ref("invalid");
        ui.panel(Panel::column().width(f32::NAN), |_| {});
    });
    assert!(matches!(bad, Err(UiError::Layout(_))));
    let next = ctx.frame(input, &mut declare)?;
    assert_eq!(previous.display_list, next.display_list);
    ctx.trim_memory();
    ctx.frame(input, declare)?;
    for (id, expected) in display.iter().zip(["first", flat, flat]) {
        assert_eq!(ctx.displayed_label(id), Some(expected));
    }
    let semantics = ctx.semantics();
    assert_eq!(
        semantics.find(SemanticQuery::new().named(flat)).unwrap().id,
        display[1]
    );
    assert_eq!(
        semantics.find(SemanticQuery::new().named(raw)).unwrap().id,
        display[2]
    );
    Ok(())
}

#[test]
fn fits_visible_graphemes_and_keeps_complete_semantic_name() {
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill();
    for text in [
        "Путешествие по Карелии",
        "e\u{301}a\u{30a}e\u{301}a\u{30a}e\u{301}a\u{30a}e\u{301}a\u{30a}e\u{301}a\u{30a}",
        "👩🏽‍💻👩🏽‍💻👩🏽‍💻👩🏽‍💻👩🏽‍💻👩🏽‍💻",
        "العربية والكتابة الجميلة",
        "🇷🇺🇩🇪🇮🇹🇳🇱🇨🇿🇫🇷🇺🇸🇳🇴🇦🇺",
    ] {
        for dpi in [1., 1.25, 2.] {
            for width in [28., 44., 58., 76.] {
                let (_, r) = render(&mut ctx, text, width, dpi);
                let shown = ctx.displayed_label(&r.id).unwrap();
                let prefix = shown
                    .strip_suffix('…')
                    .unwrap_or_else(|| panic!("expected shortened {text:?}, got {shown:?}"));
                assert!(text.starts_with(prefix));
                assert!(text.grapheme_indices(true).any(|(i, _)| i == prefix.len()));
                assert_eq!(
                    ctx.semantics()
                        .find(SemanticQuery::new().named(text))
                        .unwrap()
                        .id,
                    r.id
                );
            }
        }
    }
}

#[test]
fn hard_line_breaks_are_flattened_without_joining_adjacent_words() {
    let mut ctx = Context::new();
    let mut responses = Vec::new();
    let raw = "a\r\nб\u{85}c\u{2028}d\u{2029}e\x0bf\x0cg\r\n\nh";
    let plain = "a б c d e f g  h";
    let frame = ctx
        .frame(FrameInput::new(620., 180.), |ui| {
            responses.push(ui.add(Label::new(raw).single_line()));
            responses.push(ui.add(Label::new(raw).ellipsize()));
        })
        .unwrap();
    for r in &responses {
        assert_eq!(ctx.displayed_label(&r.id), Some(plain));
    }
    assert_eq!(frame.stats.shaped, 1);
    assert_eq!(
        ctx.semantics()
            .find(SemanticQuery::new().named(raw))
            .unwrap()
            .id,
        responses[1].id
    );
}

#[test]
fn width_and_mode_are_part_of_the_cache_key() {
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill();
    let text = "one very long name needs space";
    let (a, r) = render(&mut ctx, text, 72., 1.);
    let shortened = ctx.displayed_label(&r.id).unwrap().to_owned();
    assert!(!r.truncated());
    assert!(shortened.ends_with('…'));
    let (b, r) = render(&mut ctx, text, 72., 1.);
    assert!(r.truncated());
    assert_eq!(b.stats.shaped + b.stats.rasterized, 0);
    assert_eq!(a.display_list, b.display_list);
    let (_, r) = render(&mut ctx, text, 1., 1.);
    assert_eq!(ctx.displayed_label(&r.id), Some(""));
    let (_, r) = render(&mut ctx, text, 500., 1.);
    assert_eq!(ctx.displayed_label(&r.id), Some(text));
    let (_, r) = render(&mut ctx, "A\r\nB\u{2028}C", 500., 1.);
    assert_eq!(ctx.displayed_label(&r.id), Some("A B C"));

    let mut labels = Vec::new();
    ctx.frame(FrameInput::new(72., 400.), |ui| {
        labels.push(ui.add(Label::new(text)));
        labels.push(ui.add(Label::new(text).ellipsize()));
        labels.push(ui.add(Label::new(text).no_wrap()));
    })
    .unwrap();
    for (response, expected) in labels.iter().zip([text, &shortened, text]) {
        assert_eq!(ctx.displayed_label(&response.id), Some(expected));
    }
}
