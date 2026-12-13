use super::*;
use accesskit::{TextPosition, TextSelection};
use zest_text::{Selection, TextBuffer};

fn draw(ctx: &mut Context, bridge: &mut Bridge, buffer: &mut TextBuffer) -> TreeUpdate {
    ctx.frame(
        FrameInput {
            scale: scale(),
            ..FrameInput::new(480., 420.)
        },
        |ui| {
            ui.add(
                TextEdit::new(buffer)
                    .named("Note")
                    .placeholder("Hint")
                    .width(260.)
                    .multiline(128.),
            );
            ui.add_enabled(
                false,
                TextEdit::new(&mut TextBuffer::new("other")).named("Disabled"),
            );
        },
    )
    .unwrap();
    bridge.update(ctx, scale(), "Text")
}

fn select(field: NodeId, anchor: TextPosition, focus: TextPosition) -> ActionRequest {
    request(
        field,
        Action::SetTextSelection,
        Some(ActionData::SetTextSelection(TextSelection {
            anchor,
            focus,
        })),
    )
}

#[test]
fn bidi_ranges_round_trip_with_graphemes_wrapping_and_dpi() {
    let mut ctx = Context::new();
    let mut bridge = Bridge::default();
    let mut buffer = TextBuffer::new("да a\u{301}👩🏽‍💻\nمرحبا мир");
    let start = buffer.text().find('a').unwrap();
    let end = buffer.text().find(" мир").unwrap();
    buffer.set_selection(Selection::new(end, start)).unwrap();
    let mut tree = Consumer::new(draw(&mut ctx, &mut bridge, &mut buffer), true);
    let field = id(&bridge, &ctx, "Note");
    let node = tree
        .state()
        .node_by_tree_local_id(field, TreeId::ROOT)
        .unwrap();
    assert!(node.supports_text_ranges());
    assert_eq!(node.document_range().text(), buffer.text());
    assert_eq!(node.text_selection().unwrap().text(), "a\u{301}👩🏽‍💻\nمرحبا");
    assert_eq!(
        node.text_selection_focus().unwrap().to_global_utf16_index(),
        3
    );
    assert_eq!(
        node.text_selection_anchor()
            .unwrap()
            .to_global_utf16_index(),
        buffer.text()[..end].encode_utf16().count()
    );
    let rects = node.text_selection().unwrap().bounding_boxes();
    assert!(rects.len() >= 2 && rects[0].height() > 16.);
    assert!(rects.last().unwrap().y0 > rects[0].y0);
    let range = *bridge.published[&field].1.text_selection().unwrap();
    let other = id(&bridge, &ctx, "Disabled");
    let foreign = bridge.published[&other].1.text_selection().unwrap().focus;
    assert!(!bridge.request(&mut ctx, select(field, range.anchor, foreign)));
    assert!(!bridge.request(&mut ctx, select(other, foreign, foreign)));
    assert!(!bridge.request(
        &mut ctx,
        select(
            field,
            range.anchor,
            TextPosition {
                node: range.focus.node,
                character_index: usize::MAX
            }
        )
    ));
    assert!(draw(&mut ctx, &mut bridge, &mut buffer).nodes.is_empty());
    assert!(bridge.request(&mut ctx, select(field, range.focus, range.anchor)));
    let update = draw(&mut ctx, &mut bridge, &mut buffer);
    assert_eq!(update.focus, field);
    assert!(update.nodes.iter().all(|(_, n)| n.role() != Role::TextRun));
    tree.update_and_process_changes(update, &mut Changes::default());
    assert_eq!(buffer.selection(), Selection::new(start, end));
    assert_eq!(ctx.selected_text(), Some("a\u{301}👩🏽‍💻\nمرحبا"));
    assert!(bridge.request(&mut ctx, select(field, range.focus, range.focus)));
    // Changes made by the application after a request invalidate those bytes.
    buffer = TextBuffer::new("replacement");
    let update = draw(&mut ctx, &mut bridge, &mut buffer);
    tree.update_and_process_changes(update, &mut Changes::default());
    assert_eq!(buffer.selection(), Selection::caret(buffer.text().len()));
    assert!(!bridge.request(&mut ctx, select(field, range.anchor, range.focus)));
    assert_eq!(
        tree.state()
            .node_by_tree_local_id(field, TreeId::ROOT)
            .unwrap()
            .document_range()
            .text(),
        "replacement"
    );
}

#[test]
fn placeholder_and_composition_do_not_leak_into_committed_ranges() {
    let mut ctx = Context::new();
    let mut bridge = Bridge::default();
    let mut buffer = TextBuffer::new("");
    let mut tree = Consumer::new(draw(&mut ctx, &mut bridge, &mut buffer), true);
    let field = id(&bridge, &ctx, "Note");
    let node = &bridge.published[&field].1;
    assert_eq!(node.placeholder(), Some("Hint"));
    let pos = node.text_selection().unwrap().focus;
    assert_eq!(pos.character_index, 0);
    assert_eq!(
        tree.state()
            .node_by_tree_local_id(field, TreeId::ROOT)
            .unwrap()
            .document_range()
            .text(),
        ""
    );
    assert!(bridge.request(&mut ctx, select(field, pos, pos)));
    assert!(ctx.handle_event(Event::Preedit("draft".into(), None)));
    let update = draw(&mut ctx, &mut bridge, &mut buffer);
    tree.update_and_process_changes(update, &mut Changes::default());
    assert!(
        !tree
            .state()
            .node_by_tree_local_id(field, TreeId::ROOT)
            .unwrap()
            .supports_text_ranges()
    );
    assert_eq!(bridge.published[&field].1.value(), Some(""));
    assert!(!bridge.request(&mut ctx, select(field, pos, pos)));
    assert!(ctx.handle_event(Event::Commit("Кот\n".into())));
    tree.update_and_process_changes(
        draw(&mut ctx, &mut bridge, &mut buffer),
        &mut Changes::default(),
    );
    let node = tree
        .state()
        .node_by_tree_local_id(field, TreeId::ROOT)
        .unwrap();
    assert_eq!(node.document_range().text(), "Кот\n");
    assert_eq!(
        node.text_selection_focus().unwrap().to_global_utf16_index(),
        4
    );
    assert_eq!(
        bridge.published[&field]
            .1
            .text_selection()
            .unwrap()
            .focus
            .character_index,
        0
    );
}

#[test]
fn long_lines_split_word_indices_without_splitting_a_grapheme() {
    let mut ctx = Context::new();
    let mut bridge = Bridge::default();
    let mut buffer = TextBuffer::new("a\u{301}".repeat(600));
    let single = |ctx: &mut Context, bridge: &mut Bridge, value: &mut TextBuffer| {
        ctx.frame(FrameInput::new(420., 220.), |ui| {
            ui.text_edit(value, "Line");
        })
        .unwrap();
        bridge.update(ctx, Default::default(), "Tests")
    };
    let update = single(&mut ctx, &mut bridge, &mut buffer);
    let field = id(&bridge, &ctx, "Line");
    let runs = bridge.published[&field].1.children();
    assert_eq!(runs.len(), 3);
    let first = TextPosition {
        node: runs[0],
        character_index: 255,
    };
    let last = TextPosition {
        node: runs[2],
        character_index: 2,
    };
    let mut tree = Consumer::new(update, true);
    assert_eq!(
        tree.state()
            .node_by_tree_local_id(field, TreeId::ROOT)
            .unwrap()
            .document_range()
            .text(),
        buffer.text()
    );
    assert!(bridge.request(&mut ctx, select(field, first, last)));
    tree.update_and_process_changes(
        single(&mut ctx, &mut bridge, &mut buffer),
        &mut Changes::default(),
    );
    assert_eq!(buffer.selected_text(), "a\u{301}".repeat(259));
    assert_eq!(
        tree.state()
            .node_by_tree_local_id(field, TreeId::ROOT)
            .unwrap()
            .text_selection()
            .unwrap()
            .text(),
        buffer.selected_text()
    );
    assert!(bridge.request(&mut ctx, select(field, first, first)));
    // An exceptional grapheme too large for AccessKit's u8 size must not
    // generate a malformed range, corrupt the text or break SetValue.
    buffer = TextBuffer::new(format!("a{}", "\u{301}".repeat(128)));
    single(&mut ctx, &mut bridge, &mut buffer);
    let node = &bridge.published[&field].1;
    assert!(node.supports_action(Action::SetValue));
    assert!(!node.supports_action(Action::SetTextSelection));
    assert_eq!(node.value(), Some(buffer.text()));
}
