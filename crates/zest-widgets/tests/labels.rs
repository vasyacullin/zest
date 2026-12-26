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
