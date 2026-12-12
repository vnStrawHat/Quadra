//! A block of HTML as a README means it (specs/13, "Markdown"): its paragraphs, headings,
//! rules, code and tables, and what stays open from one block of it to the next with
//! Markdown between (a tag that centres, a table whose cell holds paragraphs).

use super::{Piece, attr, entities, pieces};
use crate::block::{Align, Block, Kind, Nest};
use crate::inline::{Span, Words};

/// Tags that hold what a document does not show.
const DROPPED: [&str; 7] = ["script", "style", "textarea", "select", "template", "noscript", "iframe"];
/// Tags that start a paragraph and end one.
const BLOCKS: [&str; 24] = [
    "p",
    "div",
    "details",
    "summary",
    "center",
    "blockquote",
    "ul",
    "ol",
    "li",
    "picture",
    "figure",
    "figcaption",
    "section",
    "header",
    "footer",
    "nav",
    "article",
    "aside",
    "main",
    "dl",
    "dt",
    "dd",
    "caption",
    "address",
];

/// A table of HTML being read: where it starts, its rows of cells, whether its first row is
/// a head (of `<th>` alone), how its columns are aligned, and the cell open.
struct Grid {
    at: (usize, Nest),
    rows: Vec<Vec<Vec<Span>>>,
    head: bool,
    align: Vec<Align>,
    cell: Option<Vec<Span>>,
}

impl Grid {
    fn close_cell(&mut self) {
        if let Some(cell) = self.cell.take() {
            if self.rows.is_empty() {
                self.rows.push(Vec::new());
            }
            if let Some(row) = self.rows.last_mut() {
                row.push(cell);
            }
        }
    }

    fn block(mut self) -> Option<Block> {
        self.close_cell();
        self.rows.retain(|row| !row.is_empty());
        let ((line, nest), head) = (self.at, self.head && !self.rows.is_empty());
        let kind = Kind::Table { align: self.align, rows: self.rows, head };
        matches!(&kind, Kind::Table { rows, .. } if !rows.is_empty()).then_some(Block { line, kind, nest })
    }
}

/// What stays open from one block of HTML to the next: the tags that centre, and a table.
#[derive(Default)]
pub(crate) struct Html {
    centred: Vec<String>,
    grid: Option<Grid>,
    /// The lists open, the innermost last: the number of its next item, none when it has
    /// bullets. The item whose words come next, with its number.
    lists: Vec<Option<u64>>,
    item: Option<Option<u64>>,
}

impl Html {
    /// Whether what is read now is centred.
    pub(crate) fn centred(&self) -> bool {
        !self.centred.is_empty()
    }

    /// A block read while a cell of a table is open goes into the cell, a line of its own;
    /// any other is given back.
    pub(crate) fn place(&mut self, block: Block) -> Option<Block> {
        let Some(cell) = self.grid.as_mut().and_then(|grid| grid.cell.as_mut()) else { return Some(block) };
        let words = match block.kind {
            Kind::Paragraph { spans, .. } | Kind::Heading { spans, .. } => spans,
            Kind::Item { number, spans, .. } => {
                let mark = number.map_or("• ".to_string(), |number| format!("{number}. "));
                std::iter::once(Span { text: mark, ..Span::default() }).chain(spans).collect()
            }
            Kind::Code { text, .. } | Kind::Math { text } => {
                vec![Span { text, code: true, ..Span::default() }]
            }
            _ => Vec::new(),
        };
        if !cell.is_empty() && !words.is_empty() {
            cell.push(Span { text: "\n".into(), ..Span::default() });
        }
        cell.extend(words);
        None
    }

    /// A table the document left open, at its end.
    pub(crate) fn finish(&mut self) -> Option<Block> {
        self.grid.take().and_then(Grid::block)
    }
}

/// What a block of HTML has made so far, and the paragraph it is in.
struct Reading<'o> {
    out: &'o mut Vec<Block>,
    at: (usize, Nest),
    words: Words,
    heading: Option<u8>,
    html: &'o mut Html,
}

impl Reading<'_> {
    fn push(&mut self, kind: Kind) {
        let (line, mut nest) = self.at;
        // In the lists of HTML open: an item is under those around it, the rest under all.
        let lists = self.html.lists.len().min(255) as u8;
        let under = if matches!(kind, Kind::Item { .. }) { lists.saturating_sub(1) } else { lists };
        nest.items = nest.items.saturating_add(under);
        if let Some(block) = self.html.place(Block { line, kind, nest }) {
            self.out.push(block);
        }
    }

    /// The paragraph or heading read so far, if it says anything.
    fn flush(&mut self) {
        let (spans, center) = (self.words.take_trimmed(), self.html.centred());
        if !spans.is_empty() {
            let kind = match (self.html.item.take(), self.heading) {
                (Some(number), _) => Kind::Item { number, task: None, loose: false, spans },
                (None, Some(level)) => Kind::Heading { level, spans, center },
                (None, None) => Kind::Paragraph { spans, center },
            };
            self.push(kind);
        }
    }

    fn block_tag(&mut self, name: &str, close: bool, attrs: &str, level: Option<u8>) {
        self.flush();
        self.heading = if close { None } else { level.or(self.heading.filter(|_| name != "p")) };
        let centres =
            name == "center" || attr(attrs, "align").is_some_and(|a| a.eq_ignore_ascii_case("center"));
        match close {
            false if centres => self.html.centred.push(name.to_string()),
            true if self.html.centred.last().is_some_and(|last| last == name) => _ = self.html.centred.pop(),
            _ => {}
        }
        if name == "summary" {
            self.words.tag("b", close, "");
        }
        let html = &mut *self.html;
        match (name, close) {
            ("ul", false) => html.lists.push(None),
            ("ol", false) => {
                html.lists.push(Some(attr(attrs, "start").and_then(|s| s.parse().ok()).unwrap_or(1)))
            }
            ("ul" | "ol", true) => _ = html.lists.pop(),
            ("li", false) => {
                html.item = Some(match html.lists.last_mut() {
                    Some(Some(next)) => {
                        let number = *next;
                        *next = next.saturating_add(1);
                        Some(number)
                    }
                    _ => None,
                })
            }
            _ => {}
        }
    }

    /// The tags of a table; false for any other.
    fn table_tag(&mut self, name: &str, close: bool, attrs: &str) -> bool {
        if !matches!(name, "table" | "tr" | "td" | "th" | "thead" | "tbody" | "tfoot") {
            return false;
        }
        self.flush();
        let at = self.at;
        let grid = &mut self.html.grid;
        match (name, close, grid.as_mut()) {
            // A table in a table is read as the cells of the one around it.
            ("table", false, None) => {
                *grid = Some(Grid { at, rows: Vec::new(), head: true, align: Vec::new(), cell: None });
            }
            ("table", true, Some(_)) => self.out.extend(grid.take().and_then(Grid::block)),
            ("tr", _, Some(grid)) => {
                grid.close_cell();
                if !close {
                    grid.rows.push(Vec::new());
                }
            }
            ("td" | "th", _, Some(grid)) => {
                grid.close_cell();
                if !close {
                    grid.head &= name == "th" || grid.rows.len() > 1;
                    let column = grid.rows.last().map_or(0, Vec::len);
                    if grid.align.len() <= column {
                        grid.align.resize(column + 1, Align::None);
                    }
                    if grid.align[column] == Align::None {
                        grid.align[column] = match attr(attrs, "align").as_deref() {
                            Some("center") => Align::Center,
                            Some("right") => Align::Right,
                            Some("left") => Align::Left,
                            _ => Align::None,
                        };
                    }
                    grid.cell = Some(Vec::new());
                }
            }
            _ => {}
        }
        true
    }
}

/// A block of HTML as paragraphs, headings, rules, code and tables, at `nest`, all on `line`.
pub(crate) fn blocks(source: &str, at: (usize, Nest), out: &mut Vec<Block>, html: &mut Html) {
    let mut r = Reading { out, at, words: Words::default(), heading: None, html };
    let (mut dropped, mut pre) = (None::<String>, None::<String>);
    for piece in pieces(source) {
        match piece {
            Piece::Tag { name, close: true, .. } if dropped.as_deref() == Some(name.as_str()) => {
                dropped = None
            }
            _ if dropped.is_some() => {}
            Piece::Tag { name, close: true, .. } if name == "pre" && pre.is_some() => {
                let text = pre.take().unwrap_or_default();
                let text = text.strip_prefix('\n').unwrap_or(&text).trim_end().to_string();
                r.push(Kind::Code { lang: String::new(), text });
            }
            Piece::Text(text) if pre.is_some() => {
                pre.iter_mut().for_each(|pre| pre.push_str(&entities(text)))
            }
            _ if pre.is_some() => {}
            Piece::Nothing => {}
            Piece::Text(text) => r.words.text_html(&entities(text)),
            Piece::Tag { ref name, close, attrs } if r.table_tag(name, close, attrs) => {}
            Piece::Tag { name, close, attrs } => {
                let level =
                    name.strip_prefix('h').and_then(|n| n.parse::<u8>().ok()).filter(|n| (1..=6).contains(n));
                if level.is_some() || BLOCKS.contains(&name.as_str()) {
                    r.block_tag(&name, close, attrs, level);
                } else if name == "hr" {
                    r.flush();
                    r.push(Kind::Rule);
                } else if name == "pre" && !close {
                    r.flush();
                    pre = Some(String::new());
                } else if DROPPED.contains(&name.as_str()) && !close {
                    dropped = Some(name);
                } else {
                    r.words.tag(&name, close, attrs);
                }
            }
        }
    }
    r.flush();
}
