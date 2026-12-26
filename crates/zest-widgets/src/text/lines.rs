//! Normalization shared by single-line labels and committed editor input.
use std::{borrow::Cow, ops::Range};
use zest_text::Selection;

fn breaks(text: &str, multiline: bool) -> impl Iterator<Item = Range<usize>> {
    // In multiline buffers preserve explicit Unicode separators. Normalize
    // CR and CRLF to LF, as for files read from Windows and older Mac systems.
    let is_break = move |c| {
        c == '\r'
            || (!multiline
                && matches!(
                    c,
                    '\n' | '\x0b' | '\x0c' | '\u{85}' | '\u{2028}' | '\u{2029}'
                ))
    };
    let bytes = text.as_bytes();
    text.match_indices(is_break).filter_map(move |(i, part)| {
        if part == "\n" && i > 0 && bytes[i - 1] == b'\r' {
            return None;
        }
        let end = if part == "\r" && bytes.get(i + 1) == Some(&b'\n') {
            i + 2
        } else {
            i + part.len()
        };
        Some(i..end)
    })
}

/// Check the committed size before allocating a normalized paste. Each break
/// consumes at most three UTF-8 bytes and becomes exactly one byte.
pub(crate) fn fits(text: &str, multiline: bool, available: usize) -> bool {
    if text.len() <= available {
        return true;
    }
    if text.len() > available.saturating_mul(if multiline { 2 } else { 3 }) {
        return false;
    }
    let saved: usize = breaks(text, multiline).map(|r| r.len() - 1).sum();
    text.len() - saved <= available
}

/// Borrow unchanged input. A replacement only needs one output buffer.
pub(crate) fn normalize(text: &str, multiline: bool) -> Cow<'_, str> {
    replacement(text, multiline, None).0
}

/// Keep anchor and head relative to the same input graphemes as bytes are
/// removed. The incoming endpoints have already been checked on the source.
pub(crate) fn replacement(
    text: &str,
    multiline: bool,
    selection: Option<Selection>,
) -> (Cow<'_, str>, Option<Selection>) {
    let mut breaks = breaks(text, multiline);
    let Some(first) = breaks.next() else {
        return (Cow::Borrowed(text), selection);
    };
    let mut mapped = selection;
    let mut out = String::with_capacity(text.len());
    let mut start = 0;
    for range in std::iter::once(first).chain(breaks) {
        if let (Some(original), Some(offsets)) = (selection, &mut mapped) {
            let saved = range.len() - 1;
            if original.anchor >= range.end {
                offsets.anchor -= saved;
            }
            if original.head >= range.end {
                offsets.head -= saved;
            }
        }
        out.push_str(&text[start..range.start]);
        out.push(if multiline { '\n' } else { ' ' });
        start = range.end;
    }
    out.push_str(&text[start..]);
    (Cow::Owned(out), mapped)
}

/// Keep both borrowed and owned labels unchanged when there are no breaks.
pub(crate) fn single_line(text: Cow<'_, str>) -> Cow<'_, str> {
    match normalize(&text, false) {
        Cow::Borrowed(_) => text,
        Cow::Owned(flattened) => Cow::Owned(flattened),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unchanged_labels_and_editor_input_reuse_source_text() {
        let source = String::from("Открыть · e\u{301} 👩🏽‍💻");
        let ptr = source.as_ptr();
        assert!(matches!(normalize(&source, false), Cow::Borrowed(_)));
        assert!(matches!(normalize("a\nb", true), Cow::Borrowed(_)));
        assert!(matches!(
            single_line(Cow::Borrowed(&source)),
            Cow::Borrowed(_)
        ));
        let output = single_line(Cow::Owned(source));
        assert_eq!(output.as_ptr(), ptr);
    }

    #[test]
    fn byte_limit_predicts_normalization_for_adjacent_breaks_and_multibyte_text() {
        let parts = [
            "", "\r", "\n", "\r\n", "\x0b", "\x0c", "\u{85}", "\u{2028}", "\u{2029}", "я",
            "a\u{301}",
        ];
        for first in parts {
            for second in parts {
                let input = format!("{first}{second}");
                for multiline in [false, true] {
                    let normalized = normalize(&input, multiline);
                    for limit in 0..=input.len() {
                        assert_eq!(
                            fits(&input, multiline, limit),
                            normalized.len() <= limit,
                            "{input:?}, multiline={multiline}, limit={limit}"
                        );
                    }
                }
            }
        }
    }
}
