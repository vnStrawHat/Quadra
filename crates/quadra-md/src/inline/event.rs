//! The reader's events of a line's words, taken by the runs they make.

use std::rc::Rc;

use pulldown_cmark::utils::TextMergeStream;
use pulldown_cmark::{Event, LinkType, Parser, Tag, TagEnd};

use super::{Notes, Span, Words, count};
use crate::html::{Piece, entities, pieces};

impl Words {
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
