//! Window-independent UTF-8 editing. Grapheme/word commands preserve extended
//! grapheme boundaries in logical order; visual bidi motion needs a layout engine.
//! Preedit is transient and never changes committed text or history. No font,
//! shaping, rasterization or OS event dependencies are required by default.
//! The optional `raster` feature adds explicit-font paragraph layout and bitmaps.
//!
//! ```
//! use zest_text::{Movement, TextBuffer};
//! let mut buffer = TextBuffer::new("Привет 👩🏽‍💻");
//! buffer.backspace()?; // delete the whole emoji cluster
//! assert_eq!(buffer.text(), "Привет ");
//! buffer.set_preedit("に", Some(zest_text::Selection::caret("に".len())))?;
//! assert_eq!(buffer.text(), "Привет ");
//! assert_eq!(buffer.display_text(), "Привет に");
//! buffer.commit_preedit("日本");
//! buffer.undo()?;
//! assert_eq!(buffer.text(), "Привет ");
//! buffer.move_cursor(Movement::DocumentStart, false)?;
//! # Ok::<(), zest_text::EditError>(())
//! ```
use std::{borrow::Cow, fmt, ops::Range};
use unicode_segmentation::UnicodeSegmentation;

mod history;
mod words;
use history::{Edit, History};
pub use history::{HistoryLimits, HistoryStats};
use words::{next_word, previous_word};

#[cfg(feature = "raster")]
pub mod raster;

/// UTF-8 byte offsets, with direction preserved. A buffer accepts these only
/// at extended grapheme boundaries; IME cursors accept any scalar boundary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    /// Fixed byte offset when extending a selection.
    pub anchor: usize,
    /// Moving byte offset. A backward selection has a head before its anchor.
    pub head: usize,
}
impl Selection {
    /// Place both endpoints at `offset`. Validation is deferred to the receiving buffer.
    pub const fn caret(offset: usize) -> Self {
        Self {
            anchor: offset,
            head: offset,
        }
    }
    /// Keep the supplied direction without checking the offsets against a document.
    ///
    /// ```
    /// use zest_text::Selection;
    ///
    /// let text = "Aé";
    /// let backward = Selection::new(text.len(), 1);
    /// assert!(backward.is_valid_for(text));
    /// assert_eq!(backward.head, 1);
    /// assert_eq!(&text[backward.range()], "é");
    /// ```
    pub const fn new(anchor: usize, head: usize) -> Self {
        Self { anchor, head }
    }
    /// Return the ordered, half-open byte range, suitable for slicing after validation.
    pub fn range(self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }
    /// Return whether the two endpoints coincide.
    pub fn is_caret(self) -> bool {
        self.anchor == self.head
    }
    /// Both UTF-8 endpoints lie on extended grapheme boundaries in this text.
    pub fn is_valid_for(self, text: &str) -> bool {
        self.validate(text).is_ok()
    }
    fn validate(self, text: &str) -> Result<(), EditError> {
        if !boundary(text, self.anchor) {
            return Err(EditError::InvalidBoundary {
                offset: self.anchor,
            });
        }
        if !self.is_caret() && !boundary(text, self.head) {
            return Err(EditError::InvalidBoundary { offset: self.head });
        }
        Ok(())
    }
}

/// Logical document movement, independent of visual direction and wrapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Movement {
    /// Step to the preceding extended grapheme boundary.
    PreviousGrapheme,
    /// Step to the following extended grapheme boundary.
    NextGrapheme,
    /// Move to the start of the preceding non-whitespace segment.
    PreviousWord,
    /// Move to the end of the next non-whitespace segment.
    NextWord,
    /// Move to byte zero, regardless of the current line.
    DocumentStart,
    /// Move to the byte immediately after the last character.
    DocumentEnd,
}

/// An edit rejected before the buffer, composition or history changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditError {
    /// A document endpoint is out of range or splits an extended grapheme.
    InvalidBoundary {
        /// Rejected byte offset in the committed document.
        offset: usize,
    },
    /// An IME endpoint is out of range or splits a UTF-8 scalar in the preedit string.
    InvalidPreeditCursor {
        /// Rejected byte offset relative to the IME composition.
        offset: usize,
    },
    /// Commit or cancel the active IME composition before changing the document or selection.
    CompositionActive,
}
impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBoundary { offset } => {
                write!(f, "offset {offset} is not a document grapheme boundary")
            }
            Self::InvalidPreeditCursor { offset } => {
                write!(f, "offset {offset} is not a preedit UTF-8 boundary")
            }
            Self::CompositionActive => {
                f.write_str("commit or cancel preedit before editing the document")
            }
        }
    }
}
impl std::error::Error for EditError {}

/// Uncommitted IME text replacing the buffer's current selection in the display.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preedit {
    text: String,
    cursor: Option<Selection>,
}
impl Preedit {
    /// Borrow the transient text supplied by the input method.
    pub fn text(&self) -> &str {
        &self.text
    }
    /// Relative UTF-8 byte offsets supplied by the IME; None hides the cursor.
    pub fn cursor(&self) -> Option<Selection> {
        self.cursor
    }
}

/// A persistent editable document with bounded delta history. New buffers put
/// the caret at the end. Methods return whether text, selection or preedit
/// changed, allowing callers to avoid redundant redraws.
///
/// Document edits and cursor changes are rejected during preedit: the host must
/// commit or cancel composition first. An empty preedit cancels it. Each actual
/// replacement (including an IME commit) is one undo step; there is no typing
/// coalescing. Line endings and Unicode normalization are preserved verbatim.
#[derive(Clone, Debug)]
pub struct TextBuffer {
    text: String,
    selection: Selection,
    preedit: Option<Preedit>,
    history: History,
}
impl Default for TextBuffer {
    fn default() -> Self {
        Self::new("")
    }
}
impl TextBuffer {
    /// Start with the caret at the end and the default [`HistoryLimits`].
    pub fn new(text: impl Into<String>) -> Self {
        Self::with_history(text, HistoryLimits::default())
    }
    /// Start with the caret at the end and an empty history bounded by `limits`.
    /// An edit larger than the byte budget still applies and clears both stacks.
    ///
    /// ```
    /// use zest_text::{HistoryLimits, TextBuffer};
    ///
    /// let mut buffer = TextBuffer::with_history("", HistoryLimits { edits: 4, bytes: 2 });
    /// buffer.insert("a")?;
    /// buffer.insert("€")?; // three UTF-8 bytes
    /// assert_eq!(buffer.text(), "a€");
    /// assert!(!buffer.undo()?);
    /// # Ok::<(), zest_text::EditError>(())
    /// ```
    pub fn with_history(text: impl Into<String>, limits: HistoryLimits) -> Self {
        let text = text.into();
        Self {
            selection: Selection::caret(text.len()),
            text,
            preedit: None,
            history: History::new(limits),
        }
    }
    /// Borrow the committed document. See [`Self::display_text`] for the IME projection.
    pub fn text(&self) -> &str {
        &self.text
    }
    /// Return the directional selection in committed UTF-8 bytes.
    pub fn selection(&self) -> Selection {
        self.selection
    }
    /// Borrow the selected part of the committed document, or an empty slice at a caret.
    pub fn selected_text(&self) -> &str {
        &self.text[self.selection.range()]
    }
    /// Borrow the active IME composition, if any.
    pub fn preedit(&self) -> Option<&Preedit> {
        self.preedit.as_ref()
    }
    /// Display-only projection. Cursor offsets remain relative to committed
    /// text, while Preedit::cursor is relative to the preedit string.
    pub fn display_text(&self) -> Cow<'_, str> {
        match &self.preedit {
            None => Cow::Borrowed(&self.text),
            Some(preedit) => {
                let range = self.selection.range();
                let mut display = self.text.clone();
                display.replace_range(range, &preedit.text);
                Cow::Owned(display)
            }
        }
    }
    /// Selection in display-text byte coordinates. During composition this is
    /// the IME's scalar selection; None means the IME requests a hidden caret.
    pub fn display_selection(&self) -> Option<Selection> {
        match &self.preedit {
            None => Some(self.selection),
            Some(preedit) => preedit.cursor.map(|cursor| {
                let start = self.selection.range().start;
                Selection::new(start + cursor.anchor, start + cursor.head)
            }),
        }
    }
    /// Range to decorate as preedit, in display-text byte coordinates.
    pub fn preedit_range(&self) -> Option<Range<usize>> {
        self.preedit.as_ref().map(|preedit| {
            let start = self.selection.range().start;
            start..start + preedit.text.len()
        })
    }
    /// Report the current undo and redo counts and their combined payload.
    pub fn history_stats(&self) -> HistoryStats {
        self.history.stats()
    }
    /// Discard both history stacks, preserving text, selection and any active preedit.
    pub fn clear_history(&mut self) {
        self.history.clear();
    }
    /// Set the direction and endpoints in committed UTF-8 bytes. Returns `true` on change.
    /// Both endpoints must be grapheme boundaries. Active preedit blocks this operation.
    ///
    /// ```
    /// use zest_text::{EditError, Selection, TextBuffer};
    ///
    /// let accent = "e\u{301}";
    /// let mut buffer = TextBuffer::new(accent);
    /// let inside = Selection::caret(1);
    /// assert_eq!(buffer.set_selection(inside), Err(EditError::InvalidBoundary { offset: 1 }));
    /// buffer.select_all()?;
    /// buffer.set_preedit(accent, Some(inside))?;
    /// assert_eq!(buffer.display_selection(), Some(inside));
    /// assert_eq!(buffer.selected_text(), accent);
    /// # Ok::<(), EditError>(())
    /// ```
    pub fn set_selection(&mut self, selection: Selection) -> Result<bool, EditError> {
        self.ensure_editable()?;
        selection.validate(&self.text)?;
        let changed = self.selection != selection;
        self.selection = selection;
        Ok(changed)
    }
    /// Select the committed text from start to end, returning whether the selection changed.
    pub fn select_all(&mut self) -> Result<bool, EditError> {
        self.set_selection(Selection::new(0, self.text.len()))
    }
    /// Without extension, a previous/next movement collapses an existing range
    /// to its start/end. With extension, the anchor is retained when crossing it.
    /// Word steps skip whitespace toward the start of the previous Unicode word
    /// segment or the end of the next one. Punctuation and emoji remain segments;
    /// endpoints are normalized to extended grapheme boundaries.
    pub fn move_cursor(&mut self, movement: Movement, extend: bool) -> Result<bool, EditError> {
        self.ensure_editable()?;
        let range = self.selection.range();
        let head = match movement {
            Movement::PreviousGrapheme | Movement::PreviousWord
                if !extend && !self.selection.is_caret() =>
            {
                range.start
            }
            Movement::NextGrapheme | Movement::NextWord
                if !extend && !self.selection.is_caret() =>
            {
                range.end
            }
            Movement::PreviousGrapheme => previous(&self.text, self.selection.head),
            Movement::NextGrapheme => next(&self.text, self.selection.head),
            Movement::PreviousWord => previous_word(&self.text, self.selection.head),
            Movement::NextWord => next_word(&self.text, self.selection.head),
            Movement::DocumentStart => 0,
            Movement::DocumentEnd => self.text.len(),
        };
        self.set_selection(Selection::new(
            if extend { self.selection.anchor } else { head },
            head,
        ))
    }
    /// Replace the selection or insert at the caret. The new caret snaps forward
    /// if the edit joins graphemes. Returns whether text or selection changed.
    pub fn insert(&mut self, text: &str) -> Result<bool, EditError> {
        self.ensure_editable()?;
        Ok(self.replace(self.selection.range(), text))
    }
    /// Replace the document and its selection as one edit. The new selection
    /// uses UTF-8 byte offsets into `text` and must respect grapheme boundaries.
    /// An invalid selection or active composition leaves all state unchanged.
    /// Undo and redo restore both directional selections. Moving the selection
    /// alone does not add a history entry.
    pub fn replace_all(&mut self, text: &str, selection: Selection) -> Result<bool, EditError> {
        self.ensure_editable()?;
        selection.validate(text)?;
        Ok(self.replace_with_selection(0..self.text.len(), text, Some(selection)))
    }
    /// Delete the selection or the preceding grapheme. A caret at the start is a no-op.
    pub fn backspace(&mut self) -> Result<bool, EditError> {
        self.ensure_editable()?;
        let mut range = self.selection.range();
        if self.selection.is_caret() {
            range.start = previous(&self.text, range.start);
        }
        Ok(self.replace(range, ""))
    }
    /// Delete the selection or the following grapheme. A caret at the end is a no-op.
    pub fn delete_forward(&mut self) -> Result<bool, EditError> {
        self.ensure_editable()?;
        let mut range = self.selection.range();
        if self.selection.is_caret() {
            range.end = next(&self.text, range.end);
        }
        Ok(self.replace(range, ""))
    }
    /// Deletes the selection, or whitespace and the previous Unicode word
    /// segment in logical order. One undo step restores the original selection.
    pub fn delete_previous_word(&mut self) -> Result<bool, EditError> {
        self.ensure_editable()?;
        let mut range = self.selection.range();
        if self.selection.is_caret() {
            range.start = previous_word(&self.text, range.start);
        }
        Ok(self.replace(range, ""))
    }
    /// Deletes the selection, or whitespace and the next Unicode word segment
    /// in logical order. Punctuation/emoji are not skipped as whitespace.
    pub fn delete_next_word(&mut self) -> Result<bool, EditError> {
        self.ensure_editable()?;
        let mut range = self.selection.range();
        if self.selection.is_caret() {
            range.end = next_word(&self.text, range.end);
        }
        Ok(self.replace(range, ""))
    }
    /// Validate cursor offsets before changing any state. IMEs can legitimately
    /// position a cursor inside a grapheme, but never inside a UTF-8 scalar.
    pub fn set_preedit(
        &mut self,
        text: impl Into<String>,
        cursor: Option<Selection>,
    ) -> Result<bool, EditError> {
        let text = text.into();
        if let Some(cursor) = cursor {
            for offset in [cursor.anchor, cursor.head] {
                if !text.is_char_boundary(offset) {
                    return Err(EditError::InvalidPreeditCursor { offset });
                }
            }
        }
        if text.is_empty() {
            return Ok(self.cancel_preedit());
        }
        let preedit = Preedit { text, cursor };
        let changed = self.preedit.as_ref() != Some(&preedit);
        self.preedit = Some(preedit);
        Ok(changed)
    }
    /// Discard uncommitted text, returning whether a composition was active.
    pub fn cancel_preedit(&mut self) -> bool {
        self.preedit.take().is_some()
    }
    /// Commit the supplied text, which may differ from the last preedit. Also
    /// accepts commits without a preceding preedit (some input methods do this).
    pub fn commit_preedit(&mut self, text: &str) -> bool {
        let composed = self.cancel_preedit();
        self.replace(self.selection.range(), text) || composed
    }
    /// Restore the preceding text and selection. Returns `false` for an empty undo stack.
    pub fn undo(&mut self) -> Result<bool, EditError> {
        self.ensure_editable()?;
        let Some(edit) = self.history.undo.pop_back() else {
            return Ok(false);
        };
        self.text
            .replace_range(edit.start..edit.start + edit.inserted.len(), &edit.removed);
        self.selection = edit.before;
        self.history.redo.push(edit);
        Ok(true)
    }
    /// Reapply an undone edit and its selection. A new text edit discards redo steps.
    pub fn redo(&mut self) -> Result<bool, EditError> {
        self.ensure_editable()?;
        let Some(edit) = self.history.redo.pop() else {
            return Ok(false);
        };
        self.text
            .replace_range(edit.start..edit.start + edit.removed.len(), &edit.inserted);
        self.selection = edit.after;
        self.history.undo.push_back(edit);
        Ok(true)
    }
    fn ensure_editable(&self) -> Result<(), EditError> {
        if self.preedit.is_some() {
            Err(EditError::CompositionActive)
        } else {
            Ok(())
        }
    }
    fn replace(&mut self, range: Range<usize>, text: &str) -> bool {
        self.replace_with_selection(range, text, None)
    }
    fn replace_with_selection(
        &mut self,
        range: Range<usize>,
        text: &str,
        after: Option<Selection>,
    ) -> bool {
        let before = self.selection;
        let text_changed = &self.text[range.clone()] != text;
        let removed = if text_changed {
            let removed = self.text[range.clone()].to_owned();
            self.text.replace_range(range.clone(), text);
            removed
        } else {
            String::new()
        };
        // Insertion/deletion can merge clusters across either join (combining
        // marks, regional indicators, ZWJ). Re-segment the complete new document
        // and use forward affinity instead of keeping an interior byte offset.
        self.selection = after.unwrap_or_else(|| {
            Selection::caret(snap_forward(&self.text, range.start + text.len()))
        });
        if text_changed {
            self.history.record(Edit {
                start: range.start,
                removed,
                inserted: text.to_owned(),
                before,
                after: self.selection,
            });
        }
        text_changed || before != self.selection
    }
}

fn boundary(text: &str, offset: usize) -> bool {
    offset == text.len() || text.grapheme_indices(true).any(|(i, _)| i == offset)
}
fn previous(text: &str, offset: usize) -> usize {
    text.grapheme_indices(true)
        .map(|(i, _)| i)
        .take_while(|&i| i < offset)
        .last()
        .unwrap_or(0)
}
fn next(text: &str, offset: usize) -> usize {
    text.grapheme_indices(true)
        .map(|(i, _)| i)
        .find(|&i| i > offset)
        .unwrap_or(text.len())
}
fn snap_forward(text: &str, offset: usize) -> usize {
    text.grapheme_indices(true)
        .map(|(i, _)| i)
        .find(|&i| i >= offset)
        .unwrap_or(text.len())
}

#[cfg(test)]
mod tests;
