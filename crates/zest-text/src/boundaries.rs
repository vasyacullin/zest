//! Local cursor queries over the complete UTF-8 document. Passing the full
//! chunk lets the segmenter look back as far as required for a boundary
//! (e.g. regional indicator parity) without restarting at byte zero.
use unicode_segmentation::GraphemeCursor;

pub(super) fn boundary(text: &str, offset: usize) -> bool {
    if offset == 0 || offset == text.len() {
        return true;
    }
    // GraphemeCursor expects a scalar boundary even when just testing one.
    text.is_char_boundary(offset)
        && matches!(
            GraphemeCursor::new(offset, text.len(), true).is_boundary(text, 0),
            Ok(true)
        )
}

// Round toward the starting side of the step so an offset inside a scalar
// still visits the nearest strict grapheme boundary in the requested direction.
pub(super) fn previous(text: &str, offset: usize) -> usize {
    if offset > text.len() {
        return text.len();
    }
    GraphemeCursor::new(text.ceil_char_boundary(offset), text.len(), true)
        .prev_boundary(text, 0)
        .ok()
        .flatten()
        .unwrap_or(0)
}

pub(super) fn next(text: &str, offset: usize) -> usize {
    GraphemeCursor::new(text.floor_char_boundary(offset), text.len(), true)
        .next_boundary(text, 0)
        .ok()
        .flatten()
        .unwrap_or(text.len())
}

pub(super) fn snap_backward(text: &str, offset: usize) -> usize {
    if boundary(text, offset) {
        offset
    } else {
        previous(text, offset)
    }
}

pub(super) fn snap_forward(text: &str, offset: usize) -> usize {
    if boundary(text, offset) {
        offset
    } else {
        next(text, offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use unicode_segmentation::UnicodeSegmentation;

    fn compare(text: &str) {
        let stops: Vec<_> = text
            .grapheme_indices(true)
            .map(|(i, _)| i)
            .chain([text.len()])
            .collect();
        for offset in (0..=text.len() + 1).chain([usize::MAX]) {
            let before = stops.partition_point(|&i| i < offset);
            let after = stops.partition_point(|&i| i <= offset);
            let valid = before != after;
            let left = stops[before.saturating_sub(1)];
            let right = stops.get(after).copied().unwrap_or(text.len());
            assert_eq!(boundary(text, offset), valid, "{text:?} at {offset}");
            assert_eq!(next(text, offset), right, "{text:?} at {offset}");
            assert_eq!(previous(text, offset), left, "{text:?} at {offset}");
            assert_eq!(
                snap_backward(text, offset),
                if valid { offset } else { left },
                "{text:?} at {offset}"
            );
            assert_eq!(
                snap_forward(text, offset),
                if valid { offset } else { right },
                "{text:?} at {offset}"
            );
        }
    }

    #[test]
    fn cursor_steps_and_snapping_match_full_segmentation_at_every_byte() {
        for sample in [
            "",
            "a\r\nb\rc\n",
            "\u{600}\u{600}a\u{301}\u{301}",
            "x👩🏽‍💻👨‍👩‍👧‍👦🌐\u{fe0f}z",
            "🇦🇧🇨🇩🇪🇫🇬🇭🇮",
            "각한글",
            "نَص עִבְרִית",
            "क्‍षक्षि",
            "a\u{0}\u{301}b",
        ] {
            compare(sample);
        }
    }

    #[test]
    fn boundary_context_crosses_joins_and_long_regional_sequences() {
        let fragments = [
            "🇦", "🇦🇧", "👩", "🏽", "\u{200d}", "क", "्", "ि", "\u{301}", "\r", "\n",
        ];
        for a in fragments {
            for b in fragments {
                for c in fragments {
                    compare(&format!("{a}{b}{c}"));
                }
            }
        }
        compare(&"🇵".repeat(129));
    }
}
