//! The rich text widget: one paragraph of spans, each with what it has otherwise than the
//! text values that hold at the node (specs/05, "Rules"; specs/08, "Paragraphs").

use std::ops::Range;

use quadra_a11y::{Role, Semantics};
use quadra_layout::{Holds, Known};
use quadra_prim::{Color, Corners, Edges, Point, Rect, Size};
use quadra_render::Quad;
use quadra_text::{Paragraph, Shaping, TextStyle};

use crate::fonts::GlyphTile;
use crate::inherit::Inherited;
use crate::text::{cut, paint_runs};
use crate::theme::{Paint, Theme};
use crate::widget::{MeasureCx, PaintCx, Widget};

mod marks;
mod span;

pub use span::{InlineBox, LinkBoxes, RichSpan};

#[derive(Default)]
pub struct RichText {
    text: String,
    /// In the order of the text; they end where the next starts.
    spans: Vec<RichSpan>,
    /// The colour and the fill of each span under the tree's theme.
    colors: Vec<(Option<Color>, Option<Color>)>,
    /// The style and the colour that hold at its node.
    style: TextStyle,
    color: Color,
    /// The tree's text scale: the sizes runs say are so many times larger.
    scale: f32,
    /// Shaped at the first measure, and again when the style changed.
    paragraph: Option<Paragraph>,
    stale: bool,
    links: LinkBoxes,
    tiles: Vec<GlyphTile>,
    /// What is in its lines and is no text, each with the number of its span.
    boxes: Vec<(usize, Box<dyn InlineBox>)>,
    /// What is selected, by whoever selects across texts (a document), and its fill.
    selected: Range<usize>,
    selection: Color,
    /// The link the keyboard is on, by its number among the links: outlined.
    focused: Option<usize>,
    marks: marks::Marks,
    /// One line, cut where its box ends with an ellipsis, shaped at measure.
    ellipsis: Option<Option<std::rc::Rc<quadra_text::Word>>>,
    /// The available widths the last measure's size holds for; the height it never reads.
    holds: Option<(f32, f32)>,
}

impl RichText {
    pub fn new(text: impl Into<String>, spans: Vec<RichSpan>) -> RichText {
        // The colours of its spans come with the theme, when the node is added.
        let (color, selection) = (Color::BLACK, Color::TRANSPARENT);
        RichText { text: text.into(), spans, color, scale: 1.0, selection, ..RichText::default() }
    }

    /// One line, cut with an ellipsis where its box ends.
    pub fn one_line(mut self) -> Self {
        self.ellipsis = Some(None);
        self
    }

    /// Puts the keyboard's outline on a link, by its number among the links, or on none;
    /// true when that is another.
    pub fn focus_link(&mut self, link: Option<usize>) -> bool {
        std::mem::replace(&mut self.focused, link) != link
    }

    /// Puts a box in the place of a span, by the span's number.
    pub fn with_box(mut self, span: usize, inline: Box<dyn InlineBox>) -> Self {
        self.boxes.push((span, inline));
        self
    }

    /// Where a span starts and ends in the text.
    fn range(&self, span: usize) -> std::ops::Range<usize> {
        span.checked_sub(1).map_or(0, |before| self.spans[before].end)..self.spans[span].end
    }

    /// Where its links are: filled when it is painted.
    pub fn links(&self) -> LinkBoxes {
        self.links.clone()
    }

    /// How long its text is, in bytes.
    pub fn len(&self) -> usize {
        self.text.len()
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// The offset in the text nearest a point from the node's corner.
    pub fn index_at(&self, at: Point) -> usize {
        let Some(paragraph) = &self.paragraph else { return 0 };
        paragraph.index_near(paragraph.line_at_y(at.y), at.x)
    }

    /// Selects a range of the text, empty for none; true when that is another.
    pub fn select(&mut self, range: Range<usize>) -> bool {
        std::mem::replace(&mut self.selected, range.clone()) != range
    }

    /// What is selected, a box said by what it says it is.
    pub fn selected(&self) -> String {
        let (range, mut from, mut out) = (self.selected.clone(), self.selected.start, String::new());
        for (span, inline) in &self.boxes {
            let at = self.range(*span);
            if at.start >= range.start && at.end <= range.end {
                out.extend([&self.text[from..at.start], inline.says()]);
                from = at.end;
            }
        }
        out.push_str(&self.text[from..range.end]);
        out
    }
}

impl Widget for RichText {
    fn is_leaf(&self) -> bool {
        true
    }

    fn measure(&mut self, cx: &mut MeasureCx, known: Known, avail: Size) -> Size {
        let stale = std::mem::take(&mut self.stale);
        // A box says how wide it is in the style of its span, before the text is shaped
        // around it: the first time, and when the style changed.
        let scale = self.scale;
        let sized =
            |shaping: &Shaping| Shaping { size: shaping.size.map(|px| px * scale), ..shaping.clone() };
        if !self.boxes.is_empty() && (stale || self.paragraph.is_none()) {
            for (span, inline) in &mut self.boxes {
                let shaping = &mut self.spans[*span].shaping;
                let (width, above, below) = inline.measure(cx, &sized(shaping).over(&self.style));
                (shaping.advance, shaping.reach) = (Some(width), (above, below));
            }
            self.paragraph = None;
        }
        let paragraph = match &mut self.paragraph {
            Some(paragraph) => {
                if stale {
                    paragraph.set_style(cx.text, &self.style);
                }
                paragraph
            }
            none => {
                let runs = self.spans.iter().map(|span| (span.end, sized(&span.shaping))).collect();
                none.insert(Paragraph::rich(cx.text, self.text.as_str(), self.style.clone(), runs))
            }
        };
        let width = known.width.unwrap_or(avail.width);
        // A known width is the only one read.
        let any = known.width.map(|_| (0.0, f32::INFINITY));
        let Some(dots) = &mut self.ellipsis else {
            let size = paragraph.wrap(cx.text, width);
            self.holds = any.or(Some(paragraph.kept_widths()));
            return size;
        };
        let face = cx.text.face_for(&self.style);
        *dots = Some(cx.text.word("\u{2026}", face, self.style.size));
        let whole = paragraph.wrap(cx.text, f32::INFINITY);
        self.holds = any.or((whole.width <= width).then_some((whole.width, f32::INFINITY)));
        Size::new(whole.width.min(width), whole.height)
    }

    fn holds(&self) -> Option<Holds> {
        self.holds.map(|width| Holds { width, any_height: true })
    }

    fn paint(&mut self, cx: &mut PaintCx) {
        let Some(paragraph) = &self.paragraph else { return };
        let (spans, colors, text) = (&self.spans, &self.colors, self.color);
        let color = |run: usize| colors.get(run).and_then(|of| of.0).unwrap_or(text);
        // A line under each link, two pixels under the baseline, on every line it is on; a
        // line through what is struck, a third of the ascent over it.
        // Each line has its baseline: one with a box higher than its text is higher.
        let (ascent, _) = paragraph.metrics();
        let base = |part: &Rect| {
            let lines = paragraph.lines();
            lines.iter().find(|line| line.y == part.y).map_or(0.0, |line| line.baseline)
        };
        let under = |part: &Rect| base(part).round() + 2.0;
        let through = |part: &Rect| (base(part) - ascent * 0.3).round();
        let (mut start, mut links, mut nth) = (0, self.links.borrow_mut(), 0);
        links.clear();
        for (run, span) in spans.iter().enumerate() {
            if let Some(background) = colors.get(run).and_then(|of| of.1) {
                for part in paragraph.spans(start..span.end, 0.0) {
                    let bounds = Rect::new(cx.rect.x + part.x, cx.rect.y + part.y, part.width, part.height);
                    cx.quad(Quad { bounds, background, ..Quad::default() });
                }
            }
            for part in paragraph.spans(start..span.end, 0.0).filter(|_| span.strike) {
                let bounds =
                    Rect::new(cx.rect.x + part.x, cx.rect.y + part.y + through(&part), part.width, 1.0);
                cx.quad(Quad { bounds, background: color(run), ..Quad::default() });
            }
            for part in
                paragraph.spans(start..span.end, 0.0).filter(|_| span.underline && span.link.is_none())
            {
                let bounds =
                    Rect::new(cx.rect.x + part.x, cx.rect.y + part.y + under(&part), part.width, 1.0);
                cx.quad(Quad { bounds, background: color(run), ..Quad::default() });
            }
            let parts = span
                .link
                .iter()
                .flat_map(|link| paragraph.spans(start..span.end, 0.0).map(move |part| (part, link)));
            for (part, link) in parts {
                let bounds =
                    Rect::new(cx.rect.x + part.x, cx.rect.y + part.y + under(&part), part.width, 1.0);
                cx.quad(Quad { bounds, background: color(run), ..Quad::default() });
                links.push((part, link.clone()));
                if self.focused == Some(nth) {
                    // The outline of the keyboard's focus, a pixel out of the words.
                    let bounds = Rect::new(
                        cx.rect.x + part.x - 2.0,
                        cx.rect.y + part.y,
                        part.width + 4.0,
                        part.height,
                    );
                    let (border_widths, border_color) = (Edges::all(1.0), color(run));
                    let radii = Corners::all(2.0);
                    cx.quad(Quad { bounds, border_widths, border_color, radii, ..Quad::default() });
                }
            }
            nth += span.link.is_some() as usize;
            start = span.end;
        }
        drop(links);
        self.marks.paint(cx, paragraph);
        for part in paragraph.spans(self.selected.clone(), 0.0) {
            let bounds = Rect::new(cx.rect.x + part.x, cx.rect.y + part.y, part.width, part.height);
            cx.quad(Quad { bounds, background: self.selection, ..Quad::default() });
        }
        for k in 0..self.boxes.len() {
            let span = self.boxes[k].0;
            if let Some(part) = paragraph.spans(self.range(span), 0.0).next() {
                let origin = Point::new(cx.rect.x + part.x, cx.rect.y + part.y + base(&part));
                self.boxes[k].1.paint(cx, origin, color(span));
            }
        }
        self.tiles.clear();
        match &self.ellipsis {
            Some(Some(dots)) if paragraph.size().width > cx.rect.width + 0.5 => {
                cut(cx, paragraph, (dots, false), (color, text), &mut self.tiles)
            }
            _ => paint_runs(cx, paragraph, cx.rect.origin(), color, &mut self.tiles),
        }
    }

    fn inherit(&mut self, inherited: &Inherited) {
        (self.color, self.selection) = (inherited.color, inherited.selection);
        if self.scale != inherited.scale {
            (self.scale, self.paragraph) = (inherited.scale, None); // its runs are shaped again
        }
        if self.style != inherited.style {
            self.style.clone_from(&inherited.style);
            self.stale = true;
        }
    }

    fn theme(&mut self, theme: &Theme) -> bool {
        let under = |paint: Option<Paint>| paint.map(|paint| theme.resolve(paint));
        let colors = self.spans.iter().map(|span| (under(span.color), under(span.background))).collect();
        std::mem::replace(&mut self.colors, colors) != self.colors
    }

    fn semantics(&self, says: &mut Semantics) {
        if says.role == Role::None {
            says.role = Role::Text;
        }
        if says.name.is_empty() {
            // A box is said in its place, by what it says it is.
            let mut from = 0;
            for (span, inline) in &self.boxes {
                let at = self.range(*span);
                says.name.extend([&self.text[from..at.start], inline.says()]);
                from = at.end;
            }
            says.name.push_str(&self.text[from..]);
        }
    }
}
