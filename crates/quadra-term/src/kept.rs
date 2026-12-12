//! The rows painted last (specs/18, "The view"): a row's text painted again as it was, by
//! the engine's id and stamp of its content, with the same classes, link, cursor and look, is
//! copied and not worked out again; moved to another line of the screen (output that
//! scrolls) it is moved by whole device pixels, which is what painting it there gives.

use std::collections::HashMap;
use std::ops::Range;

use oneterm_vt::{Palette, RowId, SeqNo, SnapshotRow};
use quadra_prim::FastBuild;
use quadra_render::{Clip, Instance};
use quadra_text::TextStyle;
use quadra_tree::{GlyphTile, PaintCx};

use crate::look::TermColors;
use crate::widget::TerminalWidget;

/// What every row's text depends on besides the row.
#[derive(Clone, PartialEq)]
pub(crate) struct Look {
    palette: Palette,
    colors: TermColors,
    style: TextStyle,
    fallbacks: Vec<String>,
    /// The minimum contrast, the cell, the line, the scale, the grid's left and top.
    numbers: [f32; 6],
    /// Ligatures, smoothing by pixel, semantic highlighting.
    flags: [bool; 3],
    clip: Clip,
    epochs: (u64, u64),
}

impl Look {
    pub fn of(w: &TerminalWidget, cx: &PaintCx, (left, top): (f32, f32)) -> Look {
        Look {
            palette: w.palette,
            colors: w.colors.clone(),
            style: w.style.clone(),
            fallbacks: w.fallbacks.clone(),
            numbers: [w.contrast.min(), w.cell, w.line, cx.scale, left, top],
            flags: [w.ligatures, w.grayscale, w.highlighting],
            clip: cx.clip,
            epochs: (cx.fonts.glyphs.epoch(), cx.fonts.color_glyphs.epoch()),
        }
    }
}

/// What a row's text is painted from: its content, the class of each column, the cells of a
/// link under the pointer, and the cells of the cursor that stop a token or fill a block.
#[derive(Clone, PartialEq)]
struct Key {
    id: RowId,
    seq: SeqNo,
    cols: usize,
    classes: Vec<Option<u8>>,
    hovered: Range<u16>,
    cursor: (Option<usize>, Option<usize>),
}

/// A cell: its row and column.
type Cell = (RowId, u16);

/// Paints the text of the row on the line `r` of the grid at (`left`, `top`), or pushes it
/// as it was painted.
pub(crate) fn text(
    kept: &mut Kept,
    (w, cx): (&mut TerminalWidget, &mut PaintCx),
    row: &SnapshotRow,
    (left, top, r): (f32, f32, usize),
    cursor: (Option<Cell>, Option<Cell>),
    class: &dyn Fn(usize) -> Option<u8>,
) {
    let on_row = |c: Option<Cell>| c.filter(|c| c.0 == row.id).map(|c| usize::from(c.1));
    let hovered = w.hover.iter().find(|it| it.0 == row.id).map(|it| it.1.clone()).unwrap_or_default();
    let classes = (0..row.cells.len()).map(class).collect();
    let cols = row.cells.len();
    let key = Key {
        id: row.id,
        seq: row.seq,
        cols,
        classes,
        hovered,
        cursor: (on_row(cursor.0), on_row(cursor.1)),
    };
    // The line is whole device pixels: a row painted lower is the same moved by its lines.
    let y = (r as f32 * w.line * cx.scale).round();
    if kept.paint(cx, &mut w.tiles, &key, y) {
        return;
    }
    let (from, tiled) = (cx.emitted(), w.tiles.len());
    crate::paint::text(w, cx, row, (left, top + r as f32 * w.line), cursor, class);
    kept.put(key, y, (cx.since(from), &w.tiles[tiled..]));
}

struct Row {
    key: Key,
    /// Its instances are kept: the row was painted twice as it is. A row whose content
    /// changes every frame (an animation) is not copied for nothing.
    kept: bool,
    /// The baseline it was painted at, in device pixels.
    y: f32,
    instances: Vec<Instance>,
    tiles: Vec<GlyphTile>,
    used: u64,
}

#[derive(Default)]
pub(crate) struct Kept {
    look: Option<Look>,
    rows: HashMap<RowId, Row, FastBuild>,
    paint: u64,
}

impl Kept {
    /// Starts a paint: under another look nothing kept holds.
    pub fn begin(&mut self, look: Look) {
        if self.look.as_ref() != Some(&look) {
            self.rows.clear();
            self.look = Some(look);
        }
        self.paint += 1;
    }

    /// Pushes the row's text as it was painted, moved to `y`; false when it is not kept.
    fn paint(&mut self, cx: &mut PaintCx, tiles: &mut Vec<GlyphTile>, key: &Key, y: f32) -> bool {
        let Some(row) = self.rows.get_mut(&key.id).filter(|row| row.kept && row.key == *key) else {
            return false;
        };
        let at = cx.emitted();
        cx.extend(&row.instances);
        if row.y != y {
            cx.move_since(at, y - row.y);
        }
        tiles.extend_from_slice(&row.tiles);
        row.used = self.paint;
        true
    }

    /// Keeps what the row's text was painted with at `y`.
    fn put(&mut self, key: Key, y: f32, (instances, tiles): (&[Instance], &[GlyphTile])) {
        let used = self.paint;
        // A row seen for the first time (output that scrolls in) is kept at once; one whose
        // content changed since it was painted, when it is painted again as it is.
        let fresh = !self.rows.contains_key(&key.id);
        let new = || Row { key: key.clone(), kept: false, y, instances: Vec::new(), tiles: Vec::new(), used };
        let row = self.rows.entry(key.id).or_insert_with(new);
        row.kept = fresh || row.key == key;
        (row.key, row.y, row.used) = (key, y, used);
        row.instances.clear();
        row.tiles.clear();
        if row.kept {
            row.instances.extend_from_slice(instances);
            row.tiles.extend_from_slice(tiles);
        }
    }

    /// Ends a paint: rows that did not show are forgotten.
    pub fn end(&mut self) {
        let paint = self.paint;
        self.rows.retain(|_, row| row.used == paint);
    }
}
