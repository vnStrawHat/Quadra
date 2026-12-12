//! The outline of a document: its headings, with their source lines and their anchors, and
//! what an app asks of a text beside (the block of a line, the count of words).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::block::{Block, Kind, Nest};
use crate::inline::{Span, parse_inline};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    pub level: u8,
    /// Without its marks.
    pub text: String,
    /// The source line.
    pub line: usize,
    /// Which of the blocks it is.
    pub block: usize,
    /// As GitHub makes them: `## Hello, World` is `hello-world`, and the second heading of
    /// one anchor is `-1`.
    pub anchor: String,
}

thread_local! {
    static LAST: RefCell<Option<(String, Rc<Vec<Block>>)>> = const { RefCell::new(None) };
}

/// The blocks of a text, read once for all that ask for the same text in turn: a view of a
/// document and its outline read it after each change. The text read last is kept.
pub fn parse_shared(source: &str) -> Rc<Vec<Block>> {
    LAST.with_borrow_mut(|last| match last {
        Some((text, blocks)) if text == source => blocks.clone(),
        _ => {
            let blocks = Rc::new(crate::parse::parse(source));
            *last = Some((source.to_string(), blocks.clone()));
            blocks
        }
    })
}

/// The headings of a document, in order.
pub fn outline(blocks: &[Block]) -> Vec<Heading> {
    let mut seen = HashMap::<String, usize>::new();
    let mut heading = |(block, of): (usize, &Block)| match &of.kind {
        Kind::Heading { level, spans, .. } => {
            let text = plain_spans(spans);
            let mut anchor = anchor(&text);
            let times = seen.entry(anchor.clone()).or_insert(0);
            if *times > 0 {
                anchor = format!("{anchor}-{times}");
            }
            *times += 1;
            Some(Heading { level: *level, anchor, text, line: of.line, block })
        }
        _ => None,
    };
    blocks.iter().enumerate().filter_map(&mut heading).collect()
}

/// The line an anchor of the document leads to: a heading's (`hello-world`), or a
/// footnote's (`footnote-1`), which are at the end below the last rule.
pub fn anchored(blocks: &[Block], anchor: &str) -> Option<usize> {
    if let Some(heading) = outline(blocks).into_iter().find(|heading| heading.anchor == anchor) {
        return Some(heading.line);
    }
    let number = anchor.strip_prefix("footnote-")?.parse::<u64>().ok()?;
    let top = |block: &&Block| block.nest == Nest::default();
    let rule = blocks.iter().rposition(|block| top(&block) && block.kind == Kind::Rule)?;
    let note = |block: &&Block| {
        top(block) && matches!(block.kind, Kind::Item { number: Some(n), .. } if n == number)
    };
    blocks[rule..].iter().find(note).map(|block| block.line)
}

/// The text of inlines without their marks (math keeps its source).
pub fn plain(text: &str) -> String {
    plain_spans(&parse_inline(text))
}

/// The text of spans without their marks.
pub fn plain_spans(spans: &[Span]) -> String {
    spans.iter().map(|span| span.text.as_str()).collect()
}

/// A text in lower case, its spaces dashes and its punctuation dropped.
pub fn anchor(text: &str) -> String {
    let kept = |c: char| match c {
        ' ' | '-' => Some('-'),
        c if c.is_alphanumeric() || c == '_' => Some(c),
        _ => None,
    };
    text.trim().to_lowercase().chars().filter_map(kept).collect()
}

/// Which block a source line is in: the last that starts on it or before it (so the one
/// before a blank line); 0 when there is none.
pub fn block_at(blocks: &[Block], line: usize) -> usize {
    blocks.partition_point(|block| block.line <= line).saturating_sub(1)
}

/// How many words a text has (runs of letters and digits): for the time it takes to read.
pub fn words(source: &str) -> usize {
    source.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()).count()
}
