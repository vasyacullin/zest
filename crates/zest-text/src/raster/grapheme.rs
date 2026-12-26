use super::{ParagraphLayout, TextRect};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

/// One selectable character in document order. Bounds are logical advances
/// relative to the paragraph, including whitespace, rather than glyph ink.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphemeBox {
    /// Half-open UTF-8 byte range of the extended grapheme in the display string.
    pub bytes: Range<usize>,
    /// Logical advance rectangle, including this grapheme's share of a ligature.
    pub bounds: TextRect,
    /// Zero-based displayed line index after wrapping.
    pub line: usize,
    /// Whether the grapheme begins in a right-to-left run.
    pub rtl: bool,
    /// Whether the first shaping cluster flags a word boundary at this grapheme.
    pub word_start: bool,
}

impl ParagraphLayout {
    /// Measure all extended graphemes using the existing shaping and line breaks.
    /// Useful for accessibility and text annotations. Unlike glyphs or shaping
    /// clusters, these ranges use the same boundaries as the editing model.
    pub fn grapheme_boxes(&self) -> Vec<GraphemeBox> {
        let mut boxes: Vec<_> = self
            .text
            .grapheme_indices(true)
            .map(|(start, text)| GraphemeBox {
                bytes: start..start + text.len(),
                line: 0,
                bounds: TextRect {
                    x: 0.,
                    y: 0.,
                    width: 0.,
                    height: 0.,
                },
                rtl: false,
                word_start: false,
            })
            .collect();
        let scale = f64::from(self.scale);
        for (line_index, line) in self.layout.lines().enumerate() {
            let metrics = line.metrics();
            let top = f64::from(metrics.block_min_coord) / scale;
            let height = f64::from(metrics.block_max_coord - metrics.block_min_coord) / scale;
            let mut left = f64::from(metrics.offset) / scale;
            for run in line.runs() {
                // Runs are placed visually, but clusters inside each run are
                // enumerated in document order, including in RTL scripts.
                let rtl = run.is_rtl();
                let right = left + f64::from(run.advance()) / scale;
                let mut x = if rtl { right } else { left };
                let mut start = boxes.partition_point(|b| b.bytes.end <= run.text_range().start);
                for cluster in run.clusters() {
                    let range = cluster.text_range();
                    let width = f64::from(cluster.advance()) / scale;
                    let begin = if rtl { x - width } else { x };
                    x += if rtl { -width } else { width };
                    while start < boxes.len() && boxes[start].bytes.end <= range.start {
                        start += 1;
                    }
                    let count = boxes[start..]
                        .iter()
                        .take_while(|b| b.bytes.start < range.end)
                        .count();
                    if count == 0 {
                        continue;
                    }
                    // Some fonts give a shared advance to several graphemes.
                    // Divide that advance equally where finer stops are absent.
                    let step = width / count as f64;
                    for (i, b) in boxes[start..start + count].iter_mut().enumerate() {
                        let index = if rtl { count - i - 1 } else { i };
                        let x = begin + index as f64 * step;
                        if b.bytes.start >= range.start {
                            b.line = line_index;
                            b.rtl = rtl;
                            b.word_start = i == 0 && cluster.is_word_boundary();
                            b.bounds = TextRect {
                                x,
                                y: top,
                                width: step,
                                height,
                            };
                        } else if b.line == line_index {
                            // A font fallback can split a single emoji sequence
                            // into several clusters, even across font runs.
                            let end = (b.bounds.x + b.bounds.width).max(x + step);
                            b.bounds.x = b.bounds.x.min(x);
                            b.bounds.width = end - b.bounds.x;
                        }
                    }
                }
                left = right;
            }
        }
        boxes
    }
}
