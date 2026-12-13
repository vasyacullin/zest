//! AccessKit indexes characters within text runs. The editor indexes UTF-8
//! bytes in the whole field. Only expose positions it can actually select.
use super::*;
use accesskit::{Rect, TextDirection, TextPosition, TextSelection};
use std::sync::{Arc, Weak};
use zest_text::{
    Selection,
    raster::{GraphemeBox, ParagraphLayout, TextRect},
};
use zest_widgets::EditorSnapshot;

struct Run {
    id: NodeId,
    first: usize,
    count: usize,
}

pub(super) struct TextRuns {
    layout: Weak<ParagraphLayout>,
    origin: Point<Logical>,
    scale: ScaleFactor,
    placeholder: bool,
    offsets: Vec<usize>,
    runs: Vec<Run>,
}

impl TextRuns {
    pub(super) fn update(
        previous: Option<Self>,
        field: &EditorSnapshot<'_>,
        scale: ScaleFactor,
        mut next_id: impl FnMut() -> NodeId,
        nodes: &mut Vec<(NodeId, Node)>,
    ) -> Option<Self> {
        let layout = Arc::downgrade(field.paragraph);
        let previous = previous
            .filter(|old| old.layout.ptr_eq(&layout) && old.placeholder == field.placeholder);
        if previous
            .as_ref()
            .is_some_and(|old| old.origin == field.origin && old.scale == scale)
        {
            return previous;
        }

        let text = field.text();
        let boxes = if text.is_empty() {
            Vec::new()
        } else {
            field.paragraph.grapheme_boxes()
        };
        // Character lengths are u8. Keep the whole-field Value interface
        // for a longer grapheme instead of exposing a broken UTF-8 boundary.
        if boxes.iter().any(|b| b.bytes.len() > u8::MAX as usize) {
            return None;
        }
        let last_caret = if text.is_empty() || text.ends_with('\n') {
            Some(field.paragraph.caret(text.len()).ok()?)
        } else {
            None
        };
        let mut old_ids = previous
            .iter()
            .flat_map(|old| old.runs.iter().map(|r| r.id));
        let mut allocate = || old_ids.next().unwrap_or_else(&mut next_id);
        let mut offsets: Vec<_> = boxes.iter().map(|b| b.bytes.start).collect();
        offsets.push(text.len());
        let mut runs = Vec::new();
        let mut first = 0;
        while first < boxes.len() {
            let b = &boxes[first];
            // A word start is indexed by u8 within a run. Longer lines are
            // linked across runs, just like changes of writing direction.
            let count = boxes[first..]
                .iter()
                .take(256)
                .take_while(|g| g.line == b.line && g.rtl == b.rtl)
                .count();
            let id = allocate();
            let mut node = make_run(field, scale, &boxes[first..first + count]);
            if first > 0 && boxes[first - 1].line == b.line {
                let (previous_id, previous_node) = nodes.last_mut().unwrap();
                previous_node.set_next_on_line(id);
                node.set_previous_on_line(*previous_id);
            }
            nodes.push((id, node));
            runs.push(Run { id, first, count });
            first += count;
        }
        if let Some(caret) = last_caret {
            // An empty field and the blank line after a hard break are
            // addressable caret stops. Placeholder glyphs are never editable.
            let id = allocate();
            let mut node = Node::new(Role::TextRun);
            node.set_text_direction(TextDirection::LeftToRight);
            node.set_value("");
            node.set_character_lengths([]);
            node.set_character_widths([]);
            node.set_character_positions([]);
            node.set_bounds(bounds(field.origin, caret, scale));
            nodes.push((id, node));
            runs.push(Run {
                id,
                first,
                count: 0,
            });
        }
        Some(Self {
            layout,
            origin: field.origin,
            scale,
            placeholder: field.placeholder,
            offsets,
            runs,
        })
    }

    pub(super) fn attach(&self, node: &mut Node, field: &EditorSnapshot<'_>) {
        node.set_clips_children();
        if field.placeholder {
            node.set_placeholder(field.paragraph.text());
        }
        for run in &self.runs {
            node.push_child(run.id);
        }
        if node.supports_action(Action::SetValue) {
            node.add_action(Action::SetTextSelection);
        }
        if let (Some(anchor), Some(focus)) = (
            self.position(field.selection.anchor),
            self.position(field.selection.head),
        ) {
            node.set_text_selection(TextSelection { anchor, focus });
        }
    }

    fn position(&self, byte: usize) -> Option<TextPosition> {
        let index = self.offsets.binary_search(&byte).ok()?;
        let run = self.runs.iter().rev().find(|run| run.first <= index)?;
        Some(TextPosition {
            node: run.id,
            character_index: index - run.first,
        })
    }

    pub(super) fn selection(&self, selection: TextSelection) -> Option<Selection> {
        let byte = |pos: TextPosition| {
            let run = self.runs.iter().find(|r| r.id == pos.node)?;
            (pos.character_index <= run.count)
                .then(|| self.offsets[run.first + pos.character_index])
        };
        Some(Selection::new(
            byte(selection.anchor)?,
            byte(selection.focus)?,
        ))
    }
}

fn bounds(origin: Point<Logical>, rect: TextRect, scale: ScaleFactor) -> Rect {
    let x = origin.x + rect.x;
    let y = origin.y + rect.y;
    let dpi = scale.get();
    Rect::new(
        x * dpi,
        y * dpi,
        (x + rect.width) * dpi,
        (y + rect.height) * dpi,
    )
}

fn make_run(field: &EditorSnapshot<'_>, scale: ScaleFactor, boxes: &[GraphemeBox]) -> Node {
    let first = &boxes[0];
    let mut rect = first.bounds;
    let mut right = rect.x + rect.width;
    for g in &boxes[1..] {
        rect.x = rect.x.min(g.bounds.x);
        right = right.max(g.bounds.x + g.bounds.width);
    }
    rect.width = right - rect.x;
    let dpi = scale.get();
    let mut node = Node::new(Role::TextRun);
    node.set_text_direction(if first.rtl {
        TextDirection::RightToLeft
    } else {
        TextDirection::LeftToRight
    });
    node.set_value(&field.text()[first.bytes.start..boxes.last().unwrap().bytes.end]);
    node.set_bounds(bounds(field.origin, rect, scale));
    node.set_character_lengths(
        boxes
            .iter()
            .map(|g| g.bytes.len() as u8)
            .collect::<Vec<_>>(),
    );
    node.set_character_widths(
        boxes
            .iter()
            .map(|g| (g.bounds.width * dpi) as f32)
            .collect::<Vec<_>>(),
    );
    node.set_character_positions(
        boxes
            .iter()
            .map(|g| {
                let x = if first.rtl {
                    right - g.bounds.x - g.bounds.width
                } else {
                    g.bounds.x - rect.x
                };
                (x.max(0.) * dpi) as f32
            })
            .collect::<Vec<_>>(),
    );
    node.set_word_starts(
        boxes
            .iter()
            .enumerate()
            .filter(|(_, g)| g.word_start)
            .map(|(i, _)| i as u8)
            .collect::<Vec<_>>(),
    );
    node
}
