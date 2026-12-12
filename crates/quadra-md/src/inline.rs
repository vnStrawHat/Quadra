//! The inlines of a block (specs/13, "Markdown"): the reader's events of a text made into
//! runs of one style each, with what GitHub adds to them (emoji by name, bare links and
//! addresses, `` $`..`$ `` math, the inline tags of HTML).

use std::collections::HashMap;
use std::rc::Rc;

use pulldown_cmark::utils::TextMergeStream;
use pulldown_cmark::{Event, LinkType, Parser, Tag, TagEnd};

use crate::html::{Piece, attr, entities, pieces};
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

impl Words {
    fn styled(&self, text: &str) -> Span {
        Span {
            text: text.to_string(),
            bold: self.bold > 0,
            italic: self.italic > 0,
            strike: self.strike > 0,
            code: self.code > 0,
            mark: self.mark > 0,
            link: self.links.last().cloned().flatten().map(|link| link.to_string()),
            ..Span::default()
        }
    }

    /// A run, joined to the one before when they look the same.
    fn push(&mut self, span: Span) {
        if span.text.is_empty() && span.image.is_none() {
            return;
        }
        match self.out.last_mut() {
            Some(last)
                if !span.math && !last.math && last.image.is_none() && span.image.is_none() && {
                    let (a, b) = (&*last, &span);
                    (a.bold, a.italic, a.strike, a.code, a.mark, &a.link)
                        == (b.bold, b.italic, b.strike, b.code, b.mark, &b.link)
                } =>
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
        if self.code > 0 || self.links.last().is_some_and(Option::is_some) {
            return self.push(self.styled(&said));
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

    fn html(&mut self, html: &str) {
        for piece in pieces(html) {
            match piece {
                Piece::Text(text) => self.text(&entities(text)),
                Piece::Tag { name, close, attrs } => self.tag(&name, close, attrs),
                Piece::Nothing => {}
            }
        }
    }

    /// Takes an inline event; false when it is not one.
    pub(crate) fn event(&mut self, event: &Event<'_>, notes: &mut Notes) -> bool {
        match event {
            Event::Text(text) => self.text(text),
            Event::Code(code) => self.push(Span { code: true, ..self.styled(code) }),
            // `` $`..`$ `` is GitHub's other way to write a formula in a line.
            Event::InlineMath(math) | Event::DisplayMath(math) => {
                let math = math.strip_prefix('`').and_then(|m| m.strip_suffix('`')).unwrap_or(math);
                self.push(Span { math: true, code: false, ..self.styled(math) })
            }
            Event::InlineHtml(html) => self.html(html),
            Event::SoftBreak => self.text(" "),
            Event::HardBreak => self.line(),
            Event::FootnoteReference(label) => {
                let next = notes.len() as u32 + 1;
                let number = *notes.entry(label.to_string()).or_insert(next);
                let span = self.styled(&format!("[{number}]"));
                self.push(Span { link: Some(format!("#footnote-{number}")), ..span });
            }
            Event::Start(Tag::Emphasis) => self.italic += 1,
            Event::Start(Tag::Strong) => self.bold += 1,
            Event::Start(Tag::Strikethrough) => self.strike += 1,
            Event::End(TagEnd::Emphasis) => count(&mut self.italic, true),
            Event::End(TagEnd::Strong) => count(&mut self.bold, true),
            Event::End(TagEnd::Strikethrough) => count(&mut self.strike, true),
            Event::Start(Tag::Link { link_type: LinkType::Email, dest_url, .. }) => {
                self.links.push(Some(Rc::from(format!("mailto:{dest_url}"))))
            }
            Event::Start(Tag::Link { dest_url, .. }) => self.links.push(Some(Rc::from(&**dest_url))),
            Event::End(TagEnd::Link) => _ = self.links.pop(),
            Event::Start(Tag::Image { dest_url, .. }) => match &mut self.image {
                Some((_, _, deeper)) => *deeper += 1,
                None => self.image = Some((dest_url.to_string(), String::new(), 0)),
            },
            Event::End(TagEnd::Image) => match self.image.take() {
                Some((source, alt, deeper @ 1..)) => self.image = Some((source, alt, deeper - 1)),
                Some((source, alt, 0)) => {
                    let span = self.styled(&alt);
                    self.push(Span { image: Some(source), code: false, ..span });
                }
                None => {}
            },
            _ => return false,
        }
        true
    }

    /// The runs so far, taken.
    /// What the tags of HTML a block left open styled ends with it.
    pub(crate) fn take(&mut self) -> Vec<Span> {
        (self.bold, self.italic, self.strike, self.code, self.image) = (0, 0, 0, 0, None);
        (self.mark, self.up, self.down) = (0, 0, 0);
        self.links.clear();
        std::mem::take(&mut self.out)
    }

    /// The same, without the white space they start and end with.
    pub(crate) fn take_trimmed(&mut self) -> Vec<Span> {
        let mut out = self.take();
        if let Some(first) = out.first_mut().filter(|first| first.image.is_none()) {
            first.text = first.text.trim_start().to_string();
        }
        if let Some(last) = out.last_mut().filter(|last| last.image.is_none()) {
            last.text = last.text.trim_end().to_string();
        }
        out.retain(|span| !span.text.is_empty() || span.image.is_some());
        out
    }
}

/// Whether an event is one of a line's words, not of its blocks.
pub(crate) fn is_inline(event: &Event<'_>) -> bool {
    matches!(
        event,
        Event::Start(Tag::Emphasis | Tag::Strong | Tag::Strikethrough | Tag::Link { .. } | Tag::Image { .. })
            | Event::End(
                TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough | TagEnd::Link | TagEnd::Image
            )
            | Event::Text(_)
            | Event::Code(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::InlineHtml(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::FootnoteReference(_)
    )
}

/// The spans of one text read alone: bold, italic, struck, code, math, links and images.
pub fn parse_inline(source: &str) -> Vec<Span> {
    let (mut words, mut notes, mut paragraphs) = (Words::default(), Notes::new(), 0);
    for event in TextMergeStream::new(Parser::new_ext(source, crate::parse::OPTIONS)) {
        match &event {
            Event::Start(Tag::Paragraph | Tag::Heading { .. }) => {
                paragraphs += 1;
                if paragraphs > 1 {
                    words.text(" ");
                }
            }
            _ => _ = words.event(&event, &mut notes),
        }
    }
    words.take()
}
