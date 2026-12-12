//! The lines painted last (specs/13, "Code"): a line painted again with the same text, the
//! same tokens, on the same rows, under the same look gives the same instances, which are
//! copied and not worked out again. A letter typed costs the line it is typed in. The
//! numbers of the gutter are kept the same way, apart.

use quadra_render::{Clip, Instance};
use quadra_text::TextStyle;
use quadra_tree::GlyphTile;

use super::widget::Colors;
use crate::token::Token;

/// How many lines are kept: more than a window and the band around it show.
// ponytail: a fixed count; a window showing more lines than this paints those over it again
// every time. Size it by the lines painted last when a screen that tall matters.
const KEPT: usize = 256;

/// What every line's instances depend on besides its own text, tokens and rows.
#[derive(Clone, PartialEq)]
pub(super) struct Look {
    pub colors: Colors,
    pub style: TextStyle,
    /// The scale, the cell, the line's height, the tab's size, the x of the column 0, the
    /// top of the row 0, the text's area's left and right, and whether lines wrap.
    pub numbers: [f32; 9],
    pub clip: Clip,
    /// The clip around the text's area: the gutter's.
    pub outer: Clip,
    /// The atlases' epochs: a tile cleared is a tile to rasterize again.
    pub epochs: (u64, u64),
}

struct Line {
    line: usize,
    row: usize,
    text: String,
    tokens: Vec<Token>,
    instances: Vec<Instance>,
    tiles: Vec<GlyphTile>,
    widest: f32,
}

fn slot(line: usize, numbers: bool) -> usize {
    line % KEPT + if numbers { KEPT } else { 0 }
}

#[derive(Default)]
pub(super) struct Painted {
    look: Option<Look>,
    lines: Vec<Option<Line>>,
}

impl Painted {
    /// Starts a paint: under another look nothing kept holds.
    pub fn begin(&mut self, look: Look) {
        if self.look.as_ref() != Some(&look) {
            self.lines.clear();
            self.look = Some(look);
        }
        if self.lines.is_empty() {
            self.lines.resize_with(2 * KEPT, || None);
        }
    }

    /// The instances, the tiles and the width of `line` starting on `row`, when it was
    /// painted with this text and these tokens; of its number in the gutter with `numbers`.
    pub fn get(
        &self,
        (line, numbers): (usize, bool),
        row: usize,
        text: &str,
        tokens: &[Token],
    ) -> Option<(&[Instance], &[GlyphTile], f32)> {
        let kept = self.lines.get(slot(line, numbers))?.as_ref()?;
        let same = (kept.line, kept.row) == (line, row) && kept.text == text && kept.tokens == tokens;
        same.then_some((&kept.instances[..], &kept.tiles[..], kept.widest))
    }

    /// Keeps what `line` was painted with.
    pub fn put(
        &mut self,
        (line, numbers): (usize, bool),
        row: usize,
        text: &str,
        tokens: &[Token],
        painted: (&[Instance], &[GlyphTile], f32),
    ) {
        let Some(slot) = self.lines.get_mut(slot(line, numbers)) else { return };
        let kept = slot.get_or_insert_with(|| Line {
            line,
            row,
            text: String::new(),
            tokens: Vec::new(),
            instances: Vec::new(),
            tiles: Vec::new(),
            widest: 0.0,
        });
        (kept.line, kept.row, kept.widest) = (line, row, painted.2);
        kept.text.clear();
        kept.text.push_str(text);
        kept.tokens.clear();
        kept.tokens.extend_from_slice(tokens);
        kept.instances.clear();
        kept.instances.extend_from_slice(painted.0);
        kept.tiles.clear();
        kept.tiles.extend_from_slice(painted.1);
    }
}
