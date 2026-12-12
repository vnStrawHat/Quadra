//! The inlines of a block (specs/13, "Markdown"): the reader's events of a text made into
//! runs of one style each, with what GitHub adds to them (emoji by name, bare links and
//! addresses, `` $`..`$ `` math, the inline tags of HTML).

use std::collections::HashMap;
use std::rc::Rc;

mod event;

pub(crate) use event::is_inline;
pub use event::parse_inline;

use crate::html::attr;
use crate::text::{emoji, links, raised};

/// A run of a block's text in one style.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Span {
    /// What it says: the source of a formula for math, the words in place of an image.
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub code: bool,
    pub math: bool,
    /// Where it leads, when it is a link.
    pub link: Option<String>,
    /// Highlighted (`<mark>`).
    pub mark: bool,
    /// Underlined (`<ins>`, `<u>`).
    pub underline: bool,
    /// The source of an image.
    pub image: Option<String>,
    /// The width and the height an image is asked for in pixels (`<img width=..>`), when
    /// it is.
    pub width: Option<u32>,
    pub height: Option<u32>,
}

/// The numbers of footnotes, by their labels, in the order they were first referred to.
pub(crate) type Notes = HashMap<String, u32>;

/// The runs of a text as its events come.
#[derive(Default)]
pub(crate) struct Words {
    out: Vec<Span>,
    bold: u32,
    italic: u32,
    strike: u32,
    code: u32,
    mark: u32,
    underline: u32,
    /// Inside `<sup>`, inside `<sub>`.
    up: u32,
    down: u32,
    /// The links open, the innermost last, each with where it leads; a tag `<a>` without
    /// `href` leads where the one around it does, so the innermost is all there is to read.
    links: Vec<Option<Rc<str>>>,
    /// An image open: its source, and the words gathered for it; how deep images are in it.
    image: Option<(String, String, u32)>,
}

fn count(n: &mut u32, close: bool) {
    *n = if close { n.saturating_sub(1) } else { n.saturating_add(1) };
}

/// How a run looks, but for where it leads: two that look the same are one run.
fn look(span: &Span) -> [bool; 6] {
    [span.bold, span.italic, span.strike, span.code, span.mark, span.underline]
}

impl Words {
    /// How what is read now looks.
    fn now(&self) -> [bool; 6] {
        [self.bold, self.italic, self.strike, self.code, self.mark, self.underline].map(|n| n > 0)
    }

    fn styled(&self, text: &str) -> Span {
        let [bold, italic, strike, code, mark, underline] = self.now();
        let link = self.links.last().cloned().flatten().map(|link| link.to_string());
        Span { text: text.to_string(), bold, italic, strike, code, mark, underline, link, ..Span::default() }
    }

    /// Words in the style of now: onto the last run when it has that style, as most are, so
    /// that no run is made for them.
    fn words(&mut self, text: &str) {
        let (now, link) = (self.now(), self.links.last().and_then(|link| link.as_deref()));
        match self.out.last_mut() {
            _ if text.is_empty() => {}
            Some(last)
                if !last.math
                    && last.image.is_none()
                    && look(last) == now
                    && last.link.as_deref() == link =>
            {
                last.text.push_str(text)
            }
            _ => self.out.push(self.styled(text)),
        }
    }

    /// A run, joined to the one before when they look the same.
    fn push(&mut self, span: Span) {
        if span.text.is_empty() && span.image.is_none() {
            return;
        }
        match self.out.last_mut() {
            Some(last)
                if !span.math
                    && !last.math
                    && last.image.is_none()
                    && span.image.is_none()
                    && (look(last), &last.link) == (look(&span), &span.link) =>
            {
                last.text.push_str(&span.text)
            }
            _ => self.out.push(span),
        }
    }

    /// Words of the document: emoji by their names, bare links and addresses.
    pub(crate) fn text(&mut self, text: &str) {
        if let Some((_, alt, _)) = &mut self.image {
            return alt.push_str(text);
        }
        // What follows a break of a line does not start with its spaces.
        let text = if self.out.last().is_some_and(|last| last.text.ends_with('\n')) {
            text.trim_start_matches(' ')
        } else {
            text
        };
        let small = (self.up > 0 || self.down > 0).then(|| raised(text, self.up > 0));
        let said = emoji(small.as_deref().unwrap_or(text));
        // Only what could hold a link is looked through for one.
        let linkable = said.contains("://") || said.contains("www.") || said.contains('@');
        if !linkable || self.code > 0 || self.links.last().is_some_and(Option::is_some) {
            return self.words(&said);
        }
        for (part, link) in links(&said) {
            let span = self.styled(part);
            self.push(Span { link: link.or(span.link.clone()), ..span });
        }
    }

    /// Text of HTML: its runs of white space are one space.
    pub(crate) fn text_html(&mut self, text: &str) {
        let mut said = String::with_capacity(text.len());
        for word in text.split_ascii_whitespace() {
            said.push_str(word);
            said.push(' ');
        }
        if !said.is_empty() && !text.ends_with(|c: char| c.is_ascii_whitespace()) {
            said.pop();
        }
        if text.starts_with(|c: char| c.is_ascii_whitespace()) && !said.is_empty() {
            said.insert(0, ' ');
        }
        if said.is_empty() && !text.is_empty() {
            said.push(' ');
        }
        self.text(&said);
    }

    /// A line break.
    fn line(&mut self) {
        if let Some(last) = self.out.last_mut().filter(|last| last.image.is_none()) {
            last.text.truncate(last.text.trim_end_matches(' ').len());
        }
        let span = self.styled("\n");
        self.push(span);
    }

    /// A tag of HTML in a line: what it styles, breaks, links or shows.
    pub(crate) fn tag(&mut self, name: &str, close: bool, attrs: &str) {
        match name {
            "br" => self.line(),
            "b" | "strong" => count(&mut self.bold, close),
            "i" | "em" | "cite" | "var" | "dfn" => count(&mut self.italic, close),
            "s" | "del" | "strike" => count(&mut self.strike, close),
            "code" | "kbd" | "tt" | "samp" => count(&mut self.code, close),
            "mark" => count(&mut self.mark, close),
            "ins" | "u" => count(&mut self.underline, close),
            "sup" => count(&mut self.up, close),
            "sub" => count(&mut self.down, close),
            "a" if close => _ = self.links.pop(),
            "a" => {
                let link = attr(attrs, "href").map(Rc::from).or_else(|| self.links.last().cloned().flatten());
                self.links.push(link)
            }
            "img" if !close => {
                let (source, alt) =
                    (attr(attrs, "src").unwrap_or_default(), attr(attrs, "alt").unwrap_or_default());
                let px = |name| {
                    attr(attrs, name).and_then(|value| value.trim().trim_end_matches("px").parse().ok())
                };
                let (width, height) = (px("width"), px("height"));
                let span = self.styled(&alt);
                self.push(Span { image: Some(source), code: false, width, height, ..span });
            }
            _ => {}
        }
    }

    /// The runs so far, taken.
    /// What the tags of HTML a block left open styled ends with it.
    pub(crate) fn take(&mut self) -> Vec<Span> {
        (self.bold, self.italic, self.strike, self.code, self.image) = (0, 0, 0, 0, None);
        (self.mark, self.underline, self.up, self.down) = (0, 0, 0, 0);
        self.links.clear();
        std::mem::take(&mut self.out)
    }

    /// The same, without the white space they start and end with.
    pub(crate) fn take_trimmed(&mut self) -> Vec<Span> {
        let mut out = self.take();
        if let Some(first) = out.first_mut().filter(|first| first.image.is_none()) {
            first.text.drain(..first.text.len() - first.text.trim_start().len());
        }
        if let Some(last) = out.last_mut().filter(|last| last.image.is_none()) {
            last.text.truncate(last.text.trim_end().len());
        }
        out.retain(|span| !span.text.is_empty() || span.image.is_some());
        out
    }
}
