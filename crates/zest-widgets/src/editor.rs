use crate::{
    input::Action,
    text::{Positioned, Run, lines},
    ui::Visual,
    *,
};
use std::ops::Range;
use zest_core::semantics::{SemanticProperties, SemanticRole, SemanticValue};
use zest_text::{
    EditError, Movement, Selection, TextBuffer,
    raster::{
        LayoutSelection, MAX_TEXT_BYTES, Navigation, PageDirection, ParagraphLayout, RasterError,
        SelectionGranularity, TextRect,
    },
};

/// Editable UTF-8. The caller owns the text, selection, composition and history.
#[must_use]
pub struct TextEdit<'a> {
    buffer: &'a mut TextBuffer,
    placeholder: String,
    search: bool,
    name: String,
    height: Option<f32>,
    width: Option<f32>,
    grow: bool,
    test_id: Option<String>,
    byte_limit: usize,
}
impl<'a> TextEdit<'a> {
    /// Edit a buffer on one line. Committed line breaks become spaces.
    /// Application-supplied text and in-progress IME offsets are preserved.
    pub fn new(buffer: &'a mut TextBuffer) -> Self {
        Self {
            buffer,
            placeholder: String::new(),
            search: false,
            name: String::new(),
            height: None,
            width: None,
            grow: false,
            test_id: None,
            byte_limit: MAX_TEXT_BYTES,
        }
    }
    /// Single-line search field with a leading magnifier. Keeps normal editor
    /// selection, IME, undo and accessibility behavior.
    pub fn search(buffer: &'a mut TextBuffer) -> Self {
        Self {
            search: true,
            ..Self::new(buffer)
        }
    }
    /// Set the accessible name, independent of the current value.
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
    /// Display a hint while the field is empty.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
    /// Enable wrapping, internal vertical scrolling and newline insertion.
    /// The height is in logical pixels.
    pub fn multiline(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }
    /// Set the field width in logical pixels.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
    /// Share available space with other growing siblings.
    pub fn grow(mut self) -> Self {
        self.grow = true;
        self
    }
    /// Set the stable identifier used by semantic test queries.
    pub fn test_id(mut self, id: impl Into<String>) -> Self {
        self.test_id = Some(id.into());
        self
    }
    /// Limit UTF-8 bytes after line normalization and selection replacement,
    /// up to the shaping budget (64 KiB).
    /// A paste or IME commit is accepted in full or rejected as a unit.
    /// Existing application text is never truncated. Check [Response::input_rejected].
    pub fn byte_limit(mut self, bytes: usize) -> Self {
        self.byte_limit = bytes.min(MAX_TEXT_BYTES);
        self
    }
}

impl Ui<'_> {
    /// Edit a single line with the supplied accessible name. Use [TextEdit::multiline] for paragraphs.
    #[track_caller]
    pub fn text_edit(&mut self, buffer: &mut TextBuffer, name: impl Into<String>) -> Response {
        self.add(TextEdit::new(buffer).named(name))
    }
}

type Drag = (LayoutSelection, SelectionGranularity);

pub(crate) struct EditorVisual {
    pub syntax: Option<crate::code::Syntax>,
    pub multiline: bool,
    pub search: bool,
    pub placeholder: bool,
    selection: Option<Selection>,
    visual: Option<LayoutSelection>,
    drag: Option<Drag>,
    preedit: Option<Range<usize>>,
    scroll: Point<Logical>,
    previous_viewport: Option<Size<Logical>>,
    reveal: bool,
}
pub(crate) struct EditorLayout {
    focused: bool,
    pub multiline: bool,
    viewport: Size<Logical>,
    pub selection: Option<LayoutSelection>,
    pub drag: Option<Drag>,
    pub scroll: Point<Logical>,
    pub max: Point<Logical>,
    pub highlights: Vec<TextRect>,
    pub underlines: Vec<TextRect>,
    pub caret: Option<TextRect>,
    pub composing: bool,
}

impl EditorVisual {
    pub fn layout(
        &self,
        paragraph: &ParagraphLayout,
        rect: Rect<Logical>,
        focused: bool,
    ) -> Result<EditorLayout, RasterError> {
        let selection = if self.preedit.is_some() || self.placeholder {
            None
        } else if let Some(previous) = &self.visual
            && Some(previous.selection()) == self.selection
            && paragraph.selection_caret(previous).is_ok()
        {
            Some(previous.clone())
        } else {
            self.selection
                .map(|s| paragraph.layout_selection(s))
                .transpose()?
        };
        let drag = self
            .drag
            .clone()
            .filter(|(base, _)| paragraph.selection_caret(base).is_ok());
        let caret = if let Some(state) = &selection {
            Some(paragraph.selection_caret(state)?)
        } else {
            self.selection
                .map(|s| paragraph.caret(s.head))
                .transpose()?
        };
        let highlights = match (&selection, self.selection) {
            (_, Some(s)) if !s.is_caret() => match &selection {
                Some(visual) => paragraph.selection_geometry(visual)?,
                None => paragraph.selection_rects(s)?,
            },
            _ => Vec::new(),
        };
        let underlines = if let Some(range) = &self.preedit {
            paragraph.selection_rects(Selection::new(range.start, range.end))?
        } else {
            Vec::new()
        };
        let extent = paragraph.content_size();
        let max = if self.placeholder {
            Point::new(0.0, 0.0)
        } else {
            Point::new(
                (extent.0 - rect.size.width).max(0.0),
                (extent.1 - rect.size.height).max(0.0),
            )
        };
        let mut scroll = self.scroll;
        if focused
            && (self.reveal || self.previous_viewport != Some(rect.size))
            && let Some(caret) = caret
        {
            let nearest = |old: f64, start: f64, size: f64, port: f64| {
                old.min(start).max(start + size - port)
            };
            scroll.x = nearest(scroll.x, caret.x, caret.width, rect.size.width);
            scroll.y = nearest(scroll.y, caret.y, caret.height, rect.size.height);
        }
        scroll.x = scroll.x.clamp(0.0, max.x);
        scroll.y = scroll.y.clamp(0.0, max.y);
        Ok(EditorLayout {
            focused,
            multiline: self.multiline,
            viewport: rect.size,
            selection,
            drag,
            scroll,
            max,
            highlights,
            underlines,
            caret,
            composing: self.preedit.is_some(),
        })
    }
}

fn navigation(key: Key, m: Modifiers) -> Option<Navigation> {
    Some(match key {
        Key::Left if m.word => Navigation::WordLeft,
        Key::Right if m.word => Navigation::WordRight,
        Key::Left => Navigation::Left,
        Key::Right => Navigation::Right,
        Key::Up => Navigation::Up,
        Key::Down => Navigation::Down,
        Key::Home if m.command => Navigation::DocumentStart,
        Key::End if m.command => Navigation::DocumentEnd,
        Key::Home => Navigation::LineStart,
        Key::End => Navigation::LineEnd,
        _ => return None,
    })
}

fn pointer_action(
    text: &Positioned,
    action: &Action,
    visual: &EditorVisual,
    selection: Selection,
) -> Result<Option<(LayoutSelection, Option<Drag>)>, RasterError> {
    let paragraph = &text.paragraph;
    match *action {
        Action::Press(p, m, clicks) => {
            let unit = match clicks {
                2 => SelectionGranularity::Word,
                3.. => SelectionGranularity::Line,
                _ => SelectionGranularity::Grapheme,
            };
            let x = p.x - text.origin.x;
            let y = p.y - text.origin.y;
            let state = if m.shift {
                paragraph.extend_selection(&paragraph.layout_selection(selection)?, x, y)?
            } else {
                paragraph.selection_at_granularity(x, y, unit)?
            };
            Ok(Some((state.clone(), Some((state, unit)))))
        }
        Action::Drag(p) if visual.drag.is_some() => {
            let (base, unit) = visual.drag.as_ref().unwrap();
            let state = paragraph.extend_selection_granularity(
                base,
                p.x - text.origin.x,
                p.y - text.origin.y,
                *unit,
            )?;
            Ok(Some((state, visual.drag.clone())))
        }
        _ => Ok(None),
    }
}

fn edit_key(
    buffer: &mut TextBuffer,
    key: Key,
    m: Modifiers,
    multiline: bool,
) -> Result<(), EditError> {
    match key {
        Key::SelectAll => buffer.select_all()?,
        Key::Cut if !buffer.selection().is_caret() => buffer.insert("")?,
        Key::Undo => buffer.undo()?,
        Key::Redo => buffer.redo()?,
        Key::Enter if multiline => buffer.insert("\n")?,
        Key::Backspace if m.word => buffer.delete_previous_word()?,
        Key::Backspace => buffer.backspace()?,
        Key::Delete if m.word => buffer.delete_next_word()?,
        Key::Delete => buffer.delete_forward()?,
        Key::Left if m.word => buffer.move_cursor(Movement::PreviousWord, m.shift)?,
        Key::Right if m.word => buffer.move_cursor(Movement::NextWord, m.shift)?,
        Key::Left => buffer.move_cursor(Movement::PreviousGrapheme, m.shift)?,
        Key::Right => buffer.move_cursor(Movement::NextGrapheme, m.shift)?,
        Key::Home => buffer.move_cursor(Movement::DocumentStart, m.shift)?,
        Key::End => buffer.move_cursor(Movement::DocumentEnd, m.shift)?,
        _ => false,
    };
    Ok(())
}

impl EditorVisual {
    fn accepts(&self, buffer: &TextBuffer, action: &Action, limit: usize) -> bool {
        let retained = if matches!(action, Action::ReplaceAll(..)) {
            0
        } else {
            buffer.text().len() - buffer.selection().range().len()
        };
        let available = limit.saturating_sub(retained);
        match action {
            Action::SelectText(expected, _) => {
                buffer.preedit().is_none() && buffer.text() == expected
            }
            Action::Text(s) | Action::Commit(s) | Action::ReplaceAll(s, _) => {
                lines::fits(s, self.multiline, available)
            }
            Action::Preedit(s, _) => s.len() <= available,
            Action::Key(Key::Enter, _) if self.multiline => available > 0,
            _ => true,
        }
    }

    fn apply(
        &mut self,
        buffer: &mut TextBuffer,
        action: &Action,
        old: Option<&Positioned>,
        submitted: &mut bool,
        rejected: &mut bool,
    ) -> Result<(), EditError> {
        self.reveal = true;
        if let Action::Scroll(delta) = action {
            self.scroll.x += delta.x;
            self.scroll.y += delta.y;
            self.reveal = false;
            return Ok(());
        }
        if let Action::Release(_) = action {
            self.drag = None;
            return Ok(());
        }
        if let Action::Preedit(s, cursor) = action {
            buffer.set_preedit(s, *cursor)?;
        } else if let Action::Commit(s) = action {
            buffer.commit_preedit(&lines::normalize(s, self.multiline));
        } else if matches!(action, Action::Key(Key::Escape, ..)) {
            buffer.cancel_preedit();
        } else if buffer.preedit().is_some() {
            // The IME owns the document until commit or cancellation.
            return Ok(());
        } else if let Action::ReplaceAll(s, selection) = action {
            let (text, selection) = lines::replacement(s, self.multiline, *selection);
            // A combining mark after a hard break can join the replacement
            // space. Validate before touching the document or its history.
            let after = selection.unwrap_or_else(|| Selection::caret(text.len()));
            match buffer.replace_all(&text, after) {
                Err(EditError::InvalidBoundary { .. }) => {
                    *rejected = true;
                    return Ok(());
                }
                result => {
                    result?;
                }
            }
        } else if let Action::SelectText(_, selection) = action {
            buffer.set_selection(*selection)?;
        } else if let Action::Text(s) = action {
            if !s.is_empty() {
                buffer.insert(&lines::normalize(s, self.multiline))?;
            }
        } else {
            let current = old.filter(|t| t.paragraph.text() == buffer.text());
            if let Some(text) = current
                && let Ok(Some((state, drag))) =
                    pointer_action(text, action, self, buffer.selection())
            {
                buffer.set_selection(state.selection())?;
                self.visual = Some(state);
                self.drag = drag;
                return Ok(());
            }
            let Action::Key(key, m) = *action else {
                return Ok(());
            };
            if let Some(text) = current {
                let p = &text.paragraph;
                let selection = self
                    .visual
                    .clone()
                    .filter(|v| v.selection() == buffer.selection())
                    .or_else(|| p.layout_selection(buffer.selection()).ok());
                if let Some(selection) = selection {
                    let next = if let Some(direction) = navigation(key, m) {
                        p.move_selection(&selection, direction, m.shift).ok()
                    } else if matches!(key, Key::PageUp | Key::PageDown) {
                        let dir = if key == Key::PageUp {
                            PageDirection::Up
                        } else {
                            PageDirection::Down
                        };
                        p.move_selection_page(&selection, dir, text.clip.size.height, m.shift)
                            .ok()
                    } else {
                        None
                    };
                    if let Some(state) = next {
                        buffer.set_selection(state.selection())?;
                        self.visual = Some(state);
                        self.drag = None;
                        return Ok(());
                    }
                }
            }
            if !self.multiline && key == Key::Enter {
                *submitted = true;
            }
            edit_key(buffer, key, m, self.multiline)?;
        }
        self.visual = None;
        self.drag = None;
        Ok(())
    }
}

impl Widget for TextEdit<'_> {
    fn ui(self, ui: &mut Ui<'_>) -> Response {
        let mut response = ui.interact(SemanticRole::TextField, &self.name);
        let previous = ui.previous.text.get(&response.id);
        let old = previous.and_then(|p| p.editor.as_ref());
        let mut visual = EditorVisual {
            syntax: None,
            multiline: self.height.is_some(),
            search: self.search && self.height.is_none(),
            placeholder: false,
            selection: None,
            preedit: None,
            visual: old.and_then(|e| e.selection.clone()),
            drag: old.and_then(|e| e.drag.clone()),
            scroll: old.map_or(Point::new(0.0, 0.0), |e| e.scroll),
            previous_viewport: old.map(|e| e.viewport),
            reveal: old.is_none_or(|e| !e.focused) || ui.build.focus.as_ref() == Some(&response.id),
        };
        let buffer = self.buffer;
        let before = (!response.input.actions.is_empty()).then(|| buffer.text().to_owned());
        for action in &response.input.actions {
            if !visual.accepts(buffer, action, self.byte_limit) {
                if matches!(action, Action::Commit(_) | Action::Preedit(..)) {
                    buffer.cancel_preedit();
                }
                response.input_rejected = true;
                continue;
            }
            if let Err(error) = visual.apply(
                buffer,
                action,
                previous,
                &mut response.submitted,
                &mut response.input_rejected,
            ) {
                ui.build.error = Some(UiError::Edit(response.id.clone(), error));
            }
            if buffer.text().len() > MAX_TEXT_BYTES {
                // A buffer may arrive with history created outside this editor.
                match action {
                    Action::Key(Key::Undo, _) => {
                        let _ = buffer.redo();
                    }
                    Action::Key(Key::Redo, _) => {
                        let _ = buffer.undo();
                    }
                    _ => continue,
                }
                response.input_rejected = true;
            }
        }
        if !response.has_focus() {
            buffer.cancel_preedit();
            visual.drag = None;
        }
        if before.is_some_and(|s| s != buffer.text()) {
            response.mark_changed();
            ui.request_repaint();
        }
        visual.selection = buffer.display_selection();
        visual.preedit = buffer.preedit_range();
        // Clipped fields may have no positioned paragraph this frame.
        if visual.preedit.is_some() {
            ui.build.composition = Some(response.id.clone());
        }
        let display = buffer.display_text();
        visual.placeholder = display.is_empty() && !self.placeholder.is_empty();
        let text = if visual.placeholder {
            self.placeholder
        } else {
            display.into_owned()
        };
        let mut run = Run::new(text, ui.theme.body);
        run.wrap = visual.multiline;
        if visual.placeholder {
            run.color = Some(ui.theme.colors.muted);
        }
        let mac = ui.theme.is_macos() && !visual.multiline;
        let side = if mac { 8. } else { 12. };
        let vertical = if mac { 3. } else { 6. };
        let style = Style {
            width: self.width.map_or(Length::Auto, Length::Px),
            height: Length::Px(
                self.height
                    .or(ui.theme.components.editor_height)
                    .unwrap_or(ui.theme.control_height),
            ),
            intrinsic_size: Size::new(180.0, 0.0),
            padding: Edges {
                left: if visual.search { 26. } else { side },
                right: side,
                top: vertical,
                bottom: vertical,
            },
            shrink: if self.grow { 1.0 } else { 0.0 },
            grow: if self.grow { 1.0 } else { 0.0 },
            ..Default::default()
        };
        let properties = SemanticProperties {
            test_id: self.test_id,
            value: Some(SemanticValue::Text(buffer.text().to_owned())),
            ..Default::default()
        };
        ui.semantics(&response.id, properties);
        ui.install(
            &response.id,
            style,
            Visual::Editor(Box::new(visual)),
            Some(run),
        );
        response
    }
}
