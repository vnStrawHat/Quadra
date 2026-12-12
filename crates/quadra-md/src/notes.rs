//! Footnotes as GitHub shows them (specs/13, "Markdown"): after the document, below a rule,
//! numbered in the order they are first referred to.

use crate::block::{Block, Kind, Nest};
use crate::inline::Notes;

/// The definitions of the footnotes referred to, after the document below a rule, in the
/// order of their numbers; each its number's item. Their lines are never before the last
/// block's: the blocks stay in the order of their lines.
pub(crate) fn footnotes(out: &mut Vec<Block>, defined: Vec<(String, Vec<Block>)>, notes: &Notes) {
    let mut defined: Vec<(u32, Vec<Block>)> =
        defined.into_iter().filter_map(|(label, blocks)| Some((*notes.get(&label)?, blocks))).collect();
    defined.sort_by_key(|(number, _)| *number);
    defined.dedup_by_key(|(number, _)| *number);
    let mut last = out.last().map_or(0, |block| block.line);
    if let Some((_, blocks)) = defined.first() {
        last = last.max(blocks.first().map_or(0, |block| block.line));
        out.push(Block { line: last, kind: Kind::Rule, nest: Nest::default() });
    }
    for (number, mut blocks) in defined {
        let number = Some(u64::from(number));
        // Its first paragraph is the item's words; anything else comes under an item of none.
        let words = match blocks.first() {
            Some(Block { kind: Kind::Paragraph { .. }, nest, .. }) if *nest == Nest::default() => {
                match blocks.remove(0) {
                    Block { line, kind: Kind::Paragraph { spans, .. }, .. } => (line, spans),
                    _ => (last, Vec::new()),
                }
            }
            first => (first.map_or(last, |block| block.line), Vec::new()),
        };
        last = last.max(words.0);
        let kind = Kind::Item { number, task: None, loose: false, spans: words.1 };
        out.push(Block { line: last, kind, nest: Nest::default() });
        for mut block in blocks {
            last = last.max(block.line);
            block.line = last;
            block.nest.items = crate::block::deeper(block.nest.items);
            if block.nest.quotes > 0 {
                block.nest.outer_items = crate::block::deeper(block.nest.outer_items);
            }
            out.push(block);
        }
    }
}
