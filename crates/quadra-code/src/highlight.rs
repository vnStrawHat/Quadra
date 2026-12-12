//! The highlighter (behaviour/18, "Highlighting"): the state each line ends in, read again
//! from the first line a change touched, and only as far as a view asks. A letter typed
//! deep in a large file costs the lines that show, not the file.

use crate::buffer::Buffer;
use crate::doc::Doc;
use crate::token::{Token, Tokenizer};

/// What colours the lines of a document for the editor. The highlighter of line states is
/// one; one that parses the whole text and keeps a tree of it (fed the changes since the
/// last look) can be another, giving the tokens of a line from its tree.
pub trait Highlight {
    /// Takes what changed in the document since the last look.
    fn sync(&mut self, doc: &mut Doc);
    /// Puts the tokens of `line` in `out` (cleared first), in order, none over another.
    fn tokens(&mut self, buffer: &Buffer, line: usize, out: &mut Vec<Token>);
}

impl Highlight for Highlighter {
    fn sync(&mut self, doc: &mut Doc) {
        Highlighter::sync(self, doc);
    }

    fn tokens(&mut self, buffer: &Buffer, line: usize, out: &mut Vec<Token>) {
        Highlighter::tokens(self, buffer, line, out);
    }
}

pub struct Highlighter {
    pub tokenizer: Tokenizer,
    /// The state each line ends in, for the lines before `valid`.
    ends: Vec<u32>,
    /// Lines from here on are stale.
    valid: usize,
    /// The lines whose tokens were asked for last, at their number modulo `KEPT`.
    kept: Vec<Kept>,
    /// How many lines the tokenizer read for their tokens.
    pub read: usize,
}

/// How many lines keep their tokens: more than a window and the band around it show.
// ponytail: a fixed count; a window that shows more lines than this reads those over it
// again every paint. Size it by the lines painted last when a screen that tall matters.
const KEPT: usize = 256;

/// A line as it was read: reading the same text in the same state gives the same again.
struct Kept {
    tokenizer: Tokenizer,
    /// The state the line started in; `None`: no line is kept here.
    state: Option<u32>,
    text: String,
    tokens: Vec<Token>,
    end: u32,
}

impl Highlighter {
    pub fn new(tokenizer: Tokenizer) -> Highlighter {
        Highlighter { tokenizer, ends: Vec::new(), valid: 0, kept: Vec::new(), read: 0 }
    }

    /// Takes the first line the document changed since the last look.
    pub fn sync(&mut self, doc: &mut Doc) {
        self.invalidate(doc.dirty);
        doc.dirty = usize::MAX;
    }

    /// Lines from `line` on are read again when asked for.
    pub fn invalidate(&mut self, line: usize) {
        self.valid = self.valid.min(line);
        self.ends.truncate(self.valid);
    }

    /// The lines whose end states are known.
    pub fn valid(&self) -> usize {
        self.valid
    }

    /// The state `line` starts in, reading the stale lines before it.
    pub fn start_state(&mut self, buffer: &Buffer, line: usize) -> u32 {
        let line = line.min(buffer.line_count());
        if self.tokenizer == Tokenizer::Plain {
            return 0; // nothing is open at the end of a line
        }
        let mut out = Vec::new();
        for text in buffer.lines_from(self.valid).take(line.saturating_sub(self.valid)) {
            let state = self.ends.last().copied().unwrap_or(0);
            out.clear();
            let end = self.tokenizer.tokenize(&text, state, &mut out);
            self.ends.push(end);
            self.valid += 1;
        }
        if line == 0 { 0 } else { self.ends[line - 1] }
    }

    /// Puts the tokens of `line` in `out` (cleared first).
    pub fn tokens(&mut self, buffer: &Buffer, line: usize, out: &mut Vec<Token>) {
        let state = self.start_state(buffer, line);
        out.clear();
        let (text, tokenizer) = (buffer.line(line), self.tokenizer);
        if self.kept.is_empty() {
            let none = || Kept { tokenizer, state: None, text: String::new(), tokens: Vec::new(), end: 0 };
            self.kept.resize_with(KEPT, none);
        }
        let kept = &mut self.kept[line % KEPT];
        if tokenizer == Tokenizer::Plain {
            (kept.state, kept.end) = (None, 0); // no tokens, and nothing to keep
        } else if (kept.tokenizer, kept.state) == (tokenizer, Some(state)) && kept.text == *text {
            out.extend_from_slice(&kept.tokens);
        } else {
            let end = tokenizer.tokenize(&text, state, out);
            self.read += 1;
            kept.text.clear();
            kept.text.push_str(&text);
            kept.tokens.clear();
            kept.tokens.extend_from_slice(out);
            (kept.tokenizer, kept.state, kept.end) = (tokenizer, Some(state), end);
        }
        let end = kept.end;
        if self.valid == line && line < buffer.line_count() {
            self.ends.push(end);
            self.valid += 1;
        }
    }
}
