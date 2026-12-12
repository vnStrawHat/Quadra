//! Shaping a paragraph: its text cut into words and spaces, each shaped with the face and
//! the size of the run it is in, on one endless line.

use super::{Kind, Paragraph, PositionedGlyph, Token};
use crate::grapheme::next_grapheme;
use crate::system::TextSystem;

fn separator(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n')
}

fn token_end(bytes: &[u8], i: usize) -> usize {
    if separator(bytes[i]) {
        return i + 1;
    }
    bytes[i..].iter().position(|&b| separator(b)).map_or(bytes.len(), |n| i + n)
}

impl Paragraph {
    /// The faces of the runs and the metrics of the lines: what the style and the runs say,
    /// whatever the text. Then the text is shaped.
    pub(super) fn restyle(&mut self, ts: &mut TextSystem) {
        (self.ascent, self.descent) = ts.line_metrics(&self.style);
        self.shaped.clear();
        for (end, says) in &self.runs {
            let style = says.over(&self.style);
            self.shaped.push((*end, ts.face_for(&style), style.size, says.advance));
        }
        self.face = ts.face_for(&self.style);
        self.shape(ts);
    }

    pub(super) fn shape(&mut self, ts: &mut TextSystem) {
        self.glyphs.clear();
        self.tokens.clear();
        self.wrapped_at = None;
        let bytes = self.text.as_bytes();
        // Room taken once and not as they come: a glyph and a caret stop a character, and
        // the tokens, which are no more than the separators and a word around each.
        let chars = self.text.chars().count();
        self.glyphs.reserve_exact(chars);
        self.stops = std::cell::OnceCell::new();
        self.tokens.reserve_exact(2 * bytes.iter().filter(|&&b| separator(b)).count() + 1);
        // Where each byte's first glyph starts: clusters need not come in order.
        let mut first_x = std::mem::take(&mut ts.firsts);
        first_x.clear();
        first_x.resize(bytes.len(), f32::NAN);
        let (mut i, mut x, mut run) = (0, 0.0, 0);
        while i < bytes.len() {
            let end = token_end(bytes, i);
            let kind = match bytes[i] {
                b' ' | b'\t' => Kind::Space,
                b'\n' => Kind::Newline,
                _ => Kind::Word,
            };
            let from = self.glyphs.len();
            let (mut width, mut at) = (0.0, i);
            // A token starts at its pen, whatever glyph is first in it (a right-to-left word).
            first_x[i] = x;
            // A word that goes over the end of a run is shaped in pieces, a piece a run.
            while at < end && kind != Kind::Newline {
                while self.shaped.get(run).is_some_and(|shaped| shaped.0 <= at) {
                    run += 1;
                }
                // Past the last run, and in a text without runs: as the style says.
                let plain = (usize::MAX, self.face, self.style.size, None);
                let (run_end, face, size, advance) = self.shaped.get(run).copied().unwrap_or(plain);
                let piece_end = end.min(run_end);
                if let Some(advance) = advance {
                    // A box: the pen goes past it, and nothing is shaped.
                    if first_x[at].is_nan() {
                        first_x[at] = x + width;
                    }
                    (width, at) = (width + advance, piece_end);
                    continue;
                }
                // A number is composed in a buffer kept for it: it is no word to keep.
                let (token, mut composed) = (&self.text[at..piece_end], std::mem::take(&mut ts.composed));
                composed.clear();
                let word;
                let (glyphs, word_width) = match ts.number(token, face, size, &mut composed) {
                    Some(width) => (&composed[..], width),
                    None => {
                        word = ts.kept_word(token, face, size);
                        (&word.glyphs[..], word.width)
                    }
                };
                for g in glyphs {
                    let (cluster, x) = (at + g.cluster as usize, x + width + g.x);
                    if first_x[cluster].is_nan() {
                        first_x[cluster] = x;
                    }
                    let (face, id, y, advance) = (g.face, g.id, g.y, g.advance);
                    self.glyphs.push(PositionedGlyph { face, id, x, y, advance, cluster: cluster as u32 });
                }
                (width, at) = (width + word_width, piece_end);
                ts.composed = composed;
            }
            self.tokens.push(Token { start: i, end, x, width, glyphs: from..self.glyphs.len(), kind });
            x += width;
            i = end;
        }
        // A box has no glyph to find its place by again: the stops of a text with one are
        // made now. (And of every text in a debug build, to hold the two ways to the same.)
        let boxes = self.shaped.iter().any(|run| run.3.is_some());
        if boxes || cfg!(debug_assertions) {
            let now = stops(&self.text, &first_x, x);
            debug_assert!(boxes || now == self.stops(), "the stops made later are others");
            _ = self.stops.set(now);
        }
        ts.firsts = first_x;
        self.bidi = ts.bidi_levels(&self.text);
    }

    /// [`Paragraph::x_at`] of where a line starts or its visible text ends. That is where a
    /// token starts, but in a word broken in itself, and there the token's pen says it
    /// without the caret stops: before an ASCII character every rule of [`next_grapheme`]
    /// has a boundary, but after a carriage return and after a joiner.
    pub(super) fn token_x(&self, index: usize) -> f32 {
        let token = self.tokens.get(self.tokens.partition_point(|token| token.start < index));
        let x = match token {
            None if index == self.text.len() => self.tokens.last().map(|token| token.x + token.width),
            Some(token) if token.start == index && self.text.as_bytes()[index].is_ascii() => {
                (!self.text[..index].ends_with(['\r', '\u{200D}'])).then_some(token.x)
            }
            _ => None,
        };
        debug_assert!(x.is_none_or(|x| x == self.x_at(index)), "the token's pen is no caret stop");
        x.unwrap_or_else(|| self.x_at(index))
    }

    /// The caret stops, made from the tokens and the glyphs when nobody asked before.
    pub(crate) fn stops(&self) -> &[(usize, f32)] {
        self.stops.get_or_init(|| {
            // Where each byte's first glyph starts, as shaping had it: a token at its pen,
            // then each cluster at its first glyph.
            let mut first_x = vec![f32::NAN; self.text.len()];
            for token in &self.tokens {
                first_x[token.start] = token.x;
                for g in &self.glyphs[token.glyphs.clone()] {
                    let at = &mut first_x[g.cluster as usize];
                    *at = if at.is_nan() { g.x } else { *at };
                }
            }
            stops(&self.text, &first_x, self.tokens.last().map_or(0.0, |token| token.x + token.width))
        })
    }
}

/// Every grapheme boundary and its x, and the end of the text at `end`. A boundary inside a
/// ligature has no glyph of its own: it takes the stop before it.
fn stops(text: &str, first_x: &[f32], end: f32) -> Vec<(usize, f32)> {
    let mut stops = Vec::with_capacity(text.chars().count() + 1);
    let (mut at, mut last) = (0, 0.0);
    while at < text.len() {
        if !first_x[at].is_nan() {
            last = first_x[at];
        }
        stops.push((at, last));
        at = next_grapheme(text, at);
    }
    stops.push((text.len(), end));
    stops
}
