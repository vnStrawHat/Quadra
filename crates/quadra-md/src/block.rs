//! The blocks of a document (specs/13, "Markdown"; behaviour/21): what GitHub shows of one,
//! in the order of the document, each with where it is. `parse.rs` reads them.

use crate::inline::Span;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Align {
    None,
    Left,
    Center,
    Right,
}

/// What a quote that starts with `[!NOTE]` and the like is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Alert {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

impl Alert {
    /// Its title, as GitHub shows it.
    pub fn title(self) -> &'static str {
        match self {
            Alert::Note => "Note",
            Alert::Tip => "Tip",
            Alert::Important => "Important",
            Alert::Warning => "Warning",
            Alert::Caution => "Caution",
        }
    }
}

impl From<pulldown_cmark::Alignment> for Align {
    fn from(align: pulldown_cmark::Alignment) -> Align {
        match align {
            pulldown_cmark::Alignment::None => Align::None,
            pulldown_cmark::Alignment::Left => Align::Left,
            pulldown_cmark::Alignment::Center => Align::Center,
            pulldown_cmark::Alignment::Right => Align::Right,
        }
    }
}

impl From<pulldown_cmark::BlockQuoteKind> for Alert {
    fn from(kind: pulldown_cmark::BlockQuoteKind) -> Alert {
        use pulldown_cmark::BlockQuoteKind as Of;
        match kind {
            Of::Note => Alert::Note,
            Of::Tip => Alert::Tip,
            Of::Important => Alert::Important,
            Of::Warning => Alert::Warning,
            Of::Caution => Alert::Caution,
        }
    }
}

/// Where a block is: inside how many quotes, under how many items of lists (an item is
/// under those around it, not its own) and how many of those are outside its quotes, in
/// which alert; how many of its quotes start at it (the innermost). Past 255 is 255.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Nest {
    pub quotes: u8,
    pub items: u8,
    pub alert: Option<Alert>,
    pub opens: u8,
    pub outer_items: u8,
}

/// One deeper: past 255 is 255.
pub(crate) fn deeper(n: u8) -> u8 {
    n.saturating_add(1)
}

/// What a block is, with what it has. The texts are spans; that of code, math and the
/// front matter is as written.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// `center`: in a tag of HTML that centres it.
    Paragraph {
        spans: Vec<Span>,
        center: bool,
    },
    /// `level` is 1 to 6.
    Heading {
        level: u8,
        spans: Vec<Span>,
        center: bool,
    },
    /// The first paragraph of an item of a list: a numbered one has its number, counted from
    /// the list's first; a task whether it is done; `loose` when its list has blank lines
    /// between its items (they are as far apart as paragraphs). Its depth is `Nest::items`.
    Item {
        number: Option<u64>,
        task: Option<bool>,
        loose: bool,
        spans: Vec<Span>,
    },
    /// `lang` is the first word of the fence's info, in lower case; none for code indented.
    Code {
        lang: String,
        text: String,
    },
    Rule,
    /// The spans of the cells of each row, and how each column is aligned; `head` when the
    /// first row is its head (always, but in a table of HTML whose first row is not `<th>`).
    Table {
        align: Vec<Align>,
        rows: Vec<Vec<Vec<Span>>>,
        head: bool,
    },
    /// `$$ .. $$` or a fence of `math`: the source of a formula.
    Math {
        text: String,
    },
    /// The front matter: what is between the `---` a document starts with.
    Front {
        text: String,
    },
    /// The title line an alert starts with.
    Alert {
        kind: Alert,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// The source line it starts on, from 0.
    pub line: usize,
    pub kind: Kind,
    pub nest: Nest,
}

impl Block {
    /// Its spans, when it has words: a paragraph, a heading, an item.
    pub fn spans(&self) -> Option<&[Span]> {
        match &self.kind {
            Kind::Paragraph { spans, .. } | Kind::Heading { spans, .. } | Kind::Item { spans, .. } => {
                Some(spans)
            }
            _ => None,
        }
    }
}
