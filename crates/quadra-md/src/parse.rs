//! A document read as GitHub reads it (specs/13, "Markdown"): `pulldown-cmark`'s events
//! made into Quadra's blocks in one pass, with a stack of where they are.

use pulldown_cmark::utils::TextMergeWithOffset;
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

use crate::block::{Alert, Align, Block, Kind, Nest, deeper};
use crate::inline::{Notes, Span, Words, is_inline};

/// What GitHub reads beside CommonMark.
pub(crate) const OPTIONS: Options = Options::ENABLE_TABLES
    .union(Options::ENABLE_FOOTNOTES)
    .union(Options::ENABLE_STRIKETHROUGH)
    .union(Options::ENABLE_TASKLISTS)
    .union(Options::ENABLE_MATH)
    .union(Options::ENABLE_GFM)
    .union(Options::ENABLE_YAML_STYLE_METADATA_BLOCKS);

/// A row of a table: the spans of its cells.
type Row = Vec<Vec<Span>>;

/// What a block that holds others is, while it is open.
enum Frame {
    Quote(Nest),
    /// A list, and the number its next item has.
    List(Option<u64>),
    /// An item, and where it is.
    Item(Nest),
    /// The definition of a footnote: the blocks read before it, and where they were.
    Note(String, Vec<Block>, Nest),
}

/// The block whose words are being read.
enum Open {
    Paragraph,
    Heading(u8),
    /// The words of a tight item, read where no paragraph was said.
    Loose,
    Cell,
    /// Code or the front matter: its text as written.
    Verbatim,
}

#[derive(Default)]
struct Reader {
    out: Vec<Block>,
    starts: Vec<usize>,
    nest: Nest,
    frames: Vec<Frame>,
    /// The item whose first block has not come yet: its number, where it is, its line.
    item: Option<(Option<u64>, Nest, usize)>,
    task: Option<bool>,
    open: Option<(Open, usize)>,
    words: Words,
    verbatim: String,
    /// The language of the code being read.
    lang: String,
    notes: Notes,
    /// The definitions of footnotes, by label.
    defined: Vec<(String, Vec<Block>)>,
    /// The table being read: how its columns are aligned, its rows of cells, its line.
    table: Option<(Vec<Align>, Vec<Row>, usize)>,
    /// The quotes started that no block is in yet.
    opening: u8,
    /// What HTML left open: the tags that centre what they hold, a table.
    html: crate::html::Html,
}

impl Reader {
    fn line(&self, offset: usize) -> usize {
        self.starts.partition_point(|&start| start <= offset).saturating_sub(1)
    }

    fn push(&mut self, line: usize, kind: Kind) {
        self.emit(Block { line, kind, nest: self.nest });
    }

    /// A block read: into the document, or into the cell of a table of HTML that is open.
    fn emit(&mut self, block: Block) {
        self.out.extend(self.html.place(block));
    }

    /// The item waiting for its words, with them. A task of no words is none: its box shows
    /// as it is written.
    fn item(&mut self, (number, nest, line): (Option<u64>, Nest, usize), mut spans: Vec<Span>, loose: bool) {
        let mut task = self.task.take();
        if let Some(done) = task.filter(|_| spans.is_empty()) {
            spans = vec![Span { text: (if done { "[x]" } else { "[ ]" }).into(), ..Span::default() }];
            task = None;
        }
        self.emit(Block { line, kind: Kind::Item { number, task, loose, spans }, nest });
    }

    /// A block starts: an item still waiting for its first block shows without words.
    fn starting(&mut self) {
        if let Some(item) = self.item.take() {
            self.item(item, Vec::new(), false);
        }
    }

    fn open(&mut self, open: Open, line: usize) {
        self.close_loose();
        if !matches!(open, Open::Paragraph | Open::Loose) {
            self.starting();
        }
        self.open = Some((open, line));
    }

    /// The words of a tight item end where a block starts in it.
    fn close_loose(&mut self) {
        if matches!(self.open, Some((Open::Loose, _))) {
            self.close();
        }
    }

    fn close(&mut self) {
        let Some((open, line)) = self.open.take() else { return };
        let (spans, center) = (self.words.take_trimmed(), self.html.centred());
        match open {
            Open::Paragraph | Open::Loose => match self.item.take() {
                Some(item) => self.item(item, spans, matches!(open, Open::Paragraph)),
                // A paragraph that is a formula alone is a formula of its own line.
                None if spans.len() == 1 && spans[0].math && !spans[0].code => {
                    let text = spans.into_iter().next().map(|span| span.text).unwrap_or_default();
                    self.push(line, Kind::Math { text: text.trim().to_string() });
                }
                None if !spans.is_empty() => self.push(line, Kind::Paragraph { spans, center }),
                None => {}
            },
            Open::Heading(level) => self.push(line, Kind::Heading { level, spans, center }),
            Open::Cell => {
                if let Some((_, rows, _)) = &mut self.table
                    && let Some(row) = rows.last_mut()
                {
                    row.push(spans);
                }
            }
            Open::Verbatim => {}
        }
    }

    fn start(&mut self, tag: Tag<'_>, line: usize) {
        match tag {
            Tag::Paragraph => self.open(Open::Paragraph, line),
            Tag::Heading { level, .. } => self.open(Open::Heading(level as u8), line),
            Tag::BlockQuote(kind) => {
                self.close_loose();
                self.starting();
                self.frames.push(Frame::Quote(self.nest));
                if self.nest.quotes == 0 {
                    self.nest.outer_items = self.nest.items;
                }
                self.nest.quotes = deeper(self.nest.quotes);
                self.opening = deeper(self.opening);
                if let Some(kind) = kind.map(Alert::from) {
                    self.nest.alert = Some(kind);
                    self.push(line, Kind::Alert { kind });
                }
            }
            Tag::CodeBlock(_) | Tag::HtmlBlock | Tag::MetadataBlock(_) => {
                self.lang = match tag {
                    Tag::CodeBlock(CodeBlockKind::Fenced(info)) => {
                        info.split_whitespace().next().unwrap_or("").to_lowercase()
                    }
                    _ => String::new(),
                };
                self.open(Open::Verbatim, line);
                self.verbatim.clear();
            }
            Tag::List(first) => {
                self.close_loose();
                self.starting();
                self.frames.push(Frame::List(first));
            }
            Tag::Item => {
                self.close_loose();
                self.starting();
                let number = match self.frames.last_mut() {
                    Some(Frame::List(Some(next))) => {
                        let number = *next;
                        *next = next.saturating_add(1);
                        Some(number)
                    }
                    _ => None,
                };
                self.item = Some((number, self.nest, line));
                self.frames.push(Frame::Item(self.nest));
                self.nest.items = deeper(self.nest.items);
            }
            Tag::FootnoteDefinition(label) => {
                self.close_loose();
                self.starting();
                let before = std::mem::take(&mut self.out);
                self.frames.push(Frame::Note(label.to_string(), before, self.nest));
                self.nest = Nest::default();
            }
            Tag::Table(align) => {
                self.starting();
                self.table = Some((align.into_iter().map(Align::from).collect(), Vec::new(), line));
            }
            Tag::TableHead | Tag::TableRow => {
                self.table.iter_mut().for_each(|(_, rows, _)| rows.push(Vec::new()));
            }
            Tag::TableCell => self.open = Some((Open::Cell, line)),
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::TableCell => self.close(),
            TagEnd::CodeBlock | TagEnd::HtmlBlock | TagEnd::MetadataBlock(_) => self.verbatim_end(tag),
            TagEnd::BlockQuote(_) | TagEnd::List(_) | TagEnd::Item | TagEnd::FootnoteDefinition => {
                self.close_loose();
                self.starting();
                match self.frames.pop() {
                    Some(Frame::Quote(nest)) => {
                        // A quote that held nothing opens none.
                        self.opening = self.opening.saturating_sub(1);
                        self.nest = nest;
                    }
                    Some(Frame::Item(nest)) => self.nest = nest,
                    Some(Frame::Note(label, before, nest)) => {
                        let blocks = std::mem::replace(&mut self.out, before);
                        self.defined.push((label, blocks));
                        self.nest = nest;
                    }
                    Some(Frame::List(_)) | None => {}
                }
            }
            TagEnd::Table => {
                if let Some((align, rows, line)) = self.table.take() {
                    self.push(line, Kind::Table { align, rows, head: true });
                }
            }
            _ => {}
        }
    }

    fn verbatim_end(&mut self, tag: TagEnd) {
        let Some((_, line)) = self.open.take() else { return };
        let text = std::mem::take(&mut self.verbatim);
        match tag {
            TagEnd::HtmlBlock => crate::html::blocks(&text, (line, self.nest), &mut self.out, &mut self.html),
            TagEnd::MetadataBlock(_) => self.push(line, Kind::Front { text: text.trim_end().to_string() }),
            _ => {
                let text = text.strip_suffix('\n').unwrap_or(&text).to_string();
                let lang = std::mem::take(&mut self.lang);
                match lang.as_str() {
                    "math" => self.push(line, Kind::Math { text }),
                    _ => self.push(line, Kind::Code { lang, text }),
                }
            }
        }
    }
}

/// The blocks of a document, in its order.
pub fn parse(source: &str) -> Vec<Block> {
    let starts = std::iter::once(0).chain(source.match_indices('\n').map(|(at, _)| at + 1)).collect();
    let mut r = Reader { starts, ..Reader::default() };
    // The reader may give one text in pieces (at `_`, `&`, `\`): it is read whole.
    for (event, range) in TextMergeWithOffset::new(Parser::new_ext(source, OPTIONS).into_offset_iter()) {
        // The line is looked for only where a block starts.
        let (line, before) = (|r: &Reader| r.line(range.start), r.out.len());
        let verbatim = matches!(r.open, Some((Open::Verbatim, _)));
        match event {
            ref event if is_inline(event) && !verbatim => {
                if r.open.is_none() {
                    r.open = Some((Open::Loose, line(&r)));
                }
                let Reader { words, notes, .. } = &mut r;
                words.event(event, notes);
            }
            Event::Start(tag) => r.start(tag, line(&r)),
            Event::End(tag) => r.end(tag),
            Event::Rule => {
                r.close_loose();
                r.starting();
                r.push(line(&r), Kind::Rule);
            }
            Event::TaskListMarker(done) => r.task = Some(done),
            Event::Text(text) | Event::Html(text) if verbatim => r.verbatim.push_str(&text),
            _ => {}
        }
        // The first block in the quotes just started is where they start.
        if r.opening > 0
            && let Some(first) = r.out.iter_mut().skip(before).find(|block| block.nest.quotes > 0)
        {
            first.nest.opens = r.opening.min(first.nest.quotes);
            r.opening = 0;
        }
    }
    r.close();
    r.starting();
    r.out.extend(r.html.finish());
    crate::notes::footnotes(&mut r.out, r.defined, &r.notes);
    r.out
}
