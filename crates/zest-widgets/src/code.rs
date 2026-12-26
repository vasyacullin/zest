use crate::{prelude::*, text::Positioned, ui::Visual};
use std::ops::Range;
const KEYWORDS: &str = "as async await break const continue crate dyn else enum extern false fn for gen if impl in let loop match mod move mut pub ref return self Self static struct super trait true type union unsafe use where while";
/// A Rust source editor using the ordinary TextBuffer for undo, IME and selection.
pub struct CodeEditor<'a> {
    buffer: &'a mut TextBuffer,
    height: f32,
    symbols: Vec<String>,
    name: String,
}
impl<'a> CodeEditor<'a> {
    /// Bind a Rust editor to an existing buffer, preserving selection and edit history.
    pub fn new(buffer: &'a mut TextBuffer) -> Self {
        Self {
            buffer,
            height: 260.,
            symbols: Vec::new(),
            name: "Source".to_owned(),
        }
    }
    /// Set the editor height in logical pixels. The default is 260.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
    /// Replace the default accessible name, `Source`.
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
    /// Add candidate identifiers to the suggestions collected from the source.
    pub fn completions(mut self, items: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.symbols.extend(items.into_iter().map(Into::into));
        self
    }
}
#[derive(Default)]
struct Source {
    ranges: Vec<(Range<usize>, Color)>,
    prefix: usize,
    completions: Vec<String>,
}

/// Token byte ranges correspond to the displayed string (including preedit).
/// Only suggest identifiers at a real insertion point in the source.
fn analyze(text: &str, theme: Theme, symbols: &[String], caret: Option<usize>) -> Source {
    use rustc_lexer::{LiteralKind, TokenKind};
    let mut source = Source::default();
    let p = theme.colors;
    let [r, g, b, _] = p.surface.linear();
    let dark = 0.2126 * r + 0.7152 * g + 0.0722 * b < 0.179;
    let high_contrast = theme.colors == Theme::high_contrast().colors;
    let token_color = |light, dark_value, fallback| {
        if high_contrast {
            fallback
        } else {
            Color::rgb(if dark { dark_value } else { light })
        }
    };
    let keyword = token_color(0x712593, 0xe4a8ff, p.accent);
    let string = token_color(0x006344, 0x7ee5b8, p.focus);
    let number = token_color(0x984300, 0xffbf7e, p.danger);
    let ty = token_color(0x1755b0, 0x8fc1ff, p.accent);
    let prefix = caret
        .map(|end| {
            let left = &text[..end];
            &left[left.trim_end_matches(rustc_lexer::is_id_continue).len()..]
        })
        .filter(|s| !s.is_empty());
    let mut matches = std::collections::BTreeSet::new();
    let mut offset = 0;
    for token in rustc_lexer::tokenize(text) {
        let start = offset;
        offset += token.len;
        let color = match token.kind {
            TokenKind::LineComment | TokenKind::BlockComment { .. } => p.muted,
            TokenKind::Literal {
                kind: LiteralKind::Int { .. } | LiteralKind::Float { .. },
                ..
            } => number,
            TokenKind::Literal { .. } => string,
            TokenKind::Lifetime { .. } => keyword,
            TokenKind::Ident => {
                let word = &text[start..offset];
                if let Some(prefix) = prefix {
                    if caret == Some(offset) {
                        source.prefix = prefix.len();
                    }
                    if word.len() > prefix.len() && word.starts_with(prefix) {
                        matches.insert(word);
                    }
                }
                if KEYWORDS.split_whitespace().any(|kw| kw == word) {
                    keyword
                } else if word.starts_with(char::is_uppercase) {
                    ty
                } else {
                    continue;
                }
            }
            _ => continue,
        };
        source.ranges.push((start..offset, color));
    }
    if let Some(prefix) = prefix
        && source.prefix > 0
    {
        matches.extend(
            KEYWORDS
                .split_whitespace()
                .chain(symbols.iter().map(String::as_str))
                .filter(|s| s.len() > prefix.len() && s.starts_with(prefix)),
        );
        source.completions = matches.into_iter().take(5).map(str::to_owned).collect();
    }
    source
}

pub(crate) struct Syntax {
    pub ranges: Vec<(Range<usize>, Color)>,
    digits: Vec<CanvasText>,
}
impl Syntax {
    pub fn gutter(
        &self,
        p: &mut Painter<'_>,
        text: &Positioned,
        bounds: Rect<Logical>,
        color: Color,
    ) -> Result<(), PaintError> {
        if self.digits.len() != 10 {
            return Ok(());
        }
        let step = self
            .digits
            .iter()
            .map(|d| d.size().width)
            .fold(0., f64::max);
        let origin = text.origin;
        let src = text.paragraph.text();
        let offsets = std::iter::once(0).chain(src.match_indices('\n').map(|(i, _)| i + 1));
        let area = Rect::from_xywh(
            bounds.origin.x,
            text.clip.origin.y,
            54.,
            text.clip.size.height,
        );
        p.with_clip(area, |p| {
            for (i, offset) in offsets.enumerate() {
                let Ok(r) = text.paragraph.caret(offset) else {
                    continue;
                };
                let y = origin.y + r.y;
                if y + r.height < area.origin.y {
                    continue;
                }
                if y >= area.origin.y + area.size.height {
                    break;
                }
                let mut x = bounds.origin.x + 51.;
                for b in (i + 1).to_string().bytes().rev() {
                    let digit = &self.digits[usize::from(b - b'0')];
                    x -= step;
                    digit.paint(
                        p,
                        Point::new(x, y + (r.height - digit.size().height) / 2.),
                        color,
                    )?;
                }
            }
            Ok(())
        })
    }
}
impl Widget for CodeEditor<'_> {
    fn ui(self, ui: &mut Ui<'_>) -> Response {
        let mut response = ui.add(
            TextEdit::new(self.buffer)
                .multiline(self.height)
                .named(self.name),
        );
        let theme = ui.theme();
        let digits = (0..10)
            .filter_map(|n| ui.canvas_text(n.to_string(), theme.caption).ok())
            .collect();
        let selection = self.buffer.selection();
        let caret =
            (selection.is_caret() && self.buffer.preedit().is_none()).then_some(selection.head);
        let source = analyze(&self.buffer.display_text(), theme, &self.symbols, caret);
        if let Some(node) = ui.build.nodes.get_mut(&response.id)
            && let Visual::Editor(e) = &mut node.visual
        {
            node.style.padding.left = 60.;
            e.syntax = Some(Syntax {
                ranges: source.ranges,
                digits,
            });
        }
        if !source.completions.is_empty() {
            ui.panel(Panel::row().wrap().gap(4.), |ui| {
                for symbol in &source.completions {
                    if ui
                        .add_keyed(
                            symbol,
                            Button::new(symbol).named(format!("Complete {symbol}")),
                        )
                        .clicked()
                        && self.buffer.text().len() + symbol.len() - source.prefix
                            <= zest_text::raster::MAX_TEXT_BYTES
                        && self
                            .buffer
                            .insert(&symbol[source.prefix..])
                            .unwrap_or(false)
                    {
                        response.mark_changed();
                        ui.request_focus(&response.id);
                        ui.request_repaint();
                        break;
                    }
                }
            });
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_tokens_include_nested_comments_and_raw_strings() {
        let text = r##"/* fn /* let */ trait */ let a = r#"quoted " fn"#; let ч = 'я'; 0x42u8"##;
        let source = analyze(text, Theme::light(), &[], None);
        let tokens: Vec<_> = source
            .ranges
            .iter()
            .map(|(r, _)| &text[r.clone()])
            .collect();
        assert_eq!(
            tokens,
            [
                "/* fn /* let */ trait */",
                "let",
                r##"r#"quoted " fn"#"##,
                "let",
                "'я'",
                "0x42u8"
            ]
        );
        assert_ne!(source.ranges[1].1, source.ranges[2].1);
        assert!(source.completions.is_empty());
    }

    #[test]
    fn completions_are_prefix_matches_at_identifier_boundaries() {
        let items = ["проба".into(), "printf".into(), "print".into()];
        for input in ["// pri", "/* pri", "\"pri", "42pri"] {
            assert!(
                analyze(input, Theme::dark(), &items, Some(input.len()))
                    .completions
                    .is_empty()
            );
        }
        let text = "let пример = 1; пр";
        let source = analyze(text, Theme::dark(), &items, Some(text.len()));
        assert_eq!(source.prefix, "пр".len());
        assert_eq!(source.completions, ["пример", "проба"]);
        let text = "let print = 1; pri";
        let source = analyze(text, Theme::light(), &items, Some(text.len()));
        assert_eq!(source.completions, ["print", "printf"]);
    }
}
