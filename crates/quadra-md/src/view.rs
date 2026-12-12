//! The view of a document (specs/13, "Markdown"; its look is specs/design, "Type"): the
//! blocks in a column, each a child of its own that stays while its source does.

mod code;
mod doc;
mod find;
mod hint;
mod nest;
mod picture;
mod select;
mod table;

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::rc::Rc;

use quadra_design::{fonts, icon, icons, size, token};
use quadra_layout::{Align as Across, Justify};
use quadra_prim::{FastBuild, FastHasher};
use quadra_reactive::signal;
use quadra_text::find_urls;
use quadra_tree::Role;
use quadra_view::{
    Div, Span as Run, View, by_text, column, div, inline, inline_image, rich_text, row, scroll_x, span, text,
};

use crate::block::{Kind, Nest};
use crate::inline::Span as Part;
use crate::mermaid::diagram;
use crate::outline::parse_shared;
use crate::outline::plain_spans;
use crate::tex::formula;
use code::code_box;
pub use doc::{Markdown, Place, markdown};
pub use find::Find;
use table::Table;

/// The size of the text of a document, and of the code in it.
const BODY: f32 = 16.0;
const CODE: f32 = 14.0;
/// How deep items and quotes are shown nested: a document that is not ours does not say
/// how wide the page is.
const DEEPEST: usize = 12;

type OnLink = Rc<dyn Fn(&str)>;

/// The line each block starts on, by its key.
type Lines = HashMap<u64, usize, FastBuild>;

/// A block as the column knows it: by what it says, and which of those that say the same
/// it is. How far it is from the one before may change under it. It holds its own kind, not
/// the reading it came from: a row kept across changes keeps no old document alive.
#[derive(Clone)]
struct Entry {
    key: u64,
    gap: f32,
    /// The room above it inside the bars of the quotes it shares with the block before.
    inside: f32,
    kind: Rc<Kind>,
    nest: Nest,
}

/// Two entries of one key say the same: the key is made of what they say. Only the room
/// before them is told apart, without comparing their words.
impl PartialEq for Entry {
    fn eq(&self, other: &Entry) -> bool {
        (self.key, self.gap.to_bits(), self.inside.to_bits())
            == (other.key, other.gap.to_bits(), other.inside.to_bits())
    }
}

/// The blocks of a source, and the line each starts on by its key. Blocks are 16 px apart,
/// an item 4 from what is in its list before it. A block `before` had too is not copied
/// again: the key says it is the same.
fn entries(source: &str, before: &[Entry]) -> (Vec<Entry>, Lines) {
    let blocks = parse_shared(source);
    let had: HashMap<u64, &Rc<Kind>, FastBuild> = before.iter().map(|e| (e.key, &e.kind)).collect();
    let alone = blocks.len() == 1;
    let (mut seen, mut out, mut listed_before, mut quotes_before) =
        (HashMap::<u64, u64, FastBuild>::default(), Vec::<Entry>::new(), false, 0);
    let mut lines = Lines::default();
    // The front matter says things about the document: it shows when there is nothing else.
    for block in blocks.iter().filter(|block| alone || !matches!(block.kind, Kind::Front { .. })) {
        // An item of a tight list is 4 after what is in the list before it; what else an item
        // holds, and the items of a loose list, 16.
        let listed = matches!(block.kind, Kind::Item { .. }) || block.nest.items > 0;
        let item = matches!(block.kind, Kind::Item { loose: false, .. });
        let gap: f32 = match (out.is_empty(), item && listed_before) {
            (true, _) => 0.0,
            (false, true) => 4.0,
            (false, false) => 16.0,
        };
        let shared = quotes_before.min(block.nest.quotes - block.nest.opens.min(block.nest.quotes));
        let (gap, inside) = if shared > 0 { (0.0, gap) } else { (gap, 0.0) };
        quotes_before = block.nest.quotes;
        let mut hasher = FastHasher::default();
        // The room inside its quotes is drawn behind their bars: it is part of what it is.
        (&block.kind, block.nest, inside.to_bits()).hash(&mut hasher);
        let nth = seen.entry(hasher.finish()).or_insert(0u64);
        *nth += 1;
        let key = hasher.finish().wrapping_add(*nth);
        lines.insert(key, block.line);
        let kind = had.get(&key).map_or_else(|| Rc::new(block.kind.clone()), |&kind| kind.clone());
        out.push(Entry { key, gap, inside, kind, nest: block.nest });
        listed_before = listed;
    }
    (out, lines)
}

/// A text of a document: its links are links while Ctrl is held, and say where they go when
/// the pointer rests on them.
fn rich(spans: Vec<Run>, on_link: &Option<OnLink>) -> hint::Hinted {
    let words = rich_text(spans).ctrl_links();
    hint::Hinted(match on_link.clone() {
        Some(open) => words.on_link(move |target| open(target)),
        None => words,
    })
}

/// `text` in the style `styled` gives, cut where its URLs are: each is a link that keeps
/// the colour around it.
fn cut(text: &str, styled: impl Fn(&str) -> Run, out: &mut Vec<Run>) {
    let mut from = 0;
    for url in find_urls(text) {
        out.extend((url.range.start > from).then(|| styled(&text[from..url.range.start])));
        out.push(styled(&text[url.range.clone()]).link(&url.url));
        from = url.range.end;
    }
    out.extend((from < text.len()).then(|| styled(&text[from..])));
}

/// The runs of a block's spans.
fn spans(parts: &[Part]) -> Vec<Run> {
    spans_with(parts, &Vec::new())
}

/// The same, with the images among the words as `shown` says, in their order; one it does
/// not say yet is its words in brackets.
fn spans_with(parts: &[Part], shown: &picture::Shown) -> Vec<Run> {
    let (mut out, mut images) = (Vec::new(), shown.iter());
    for part in parts {
        if part.image.is_some()
            && let Some(Some((size, pixels))) = images.next()
        {
            out.push(inline(inline_image(*size, pixels.clone(), part.text.clone())));
            continue;
        }
        let said = if part.image.is_some() { format!("[{}]", part.text) } else { part.text.clone() };
        let styled = |text: &str| {
            let run = span(text);
            let run = if part.bold { run.bold() } else { run };
            let run = if part.italic { run.italic() } else { run };
            let run = if part.mark { run.background(token::WARN_TINT) } else { run };
            let run = if part.underline { run.underline() } else { run };
            let run = if part.strike { run.strike().color(token::TEXT_3) } else { run };
            let code = part.code || part.math;
            if code { run.family(fonts::MONO).color(token::SYNTAX_STRING).size(BODY * 0.875) } else { run }
        };
        match (&part.link, part.code) {
            _ if said.is_empty() => {}
            // A formula is drawn in the line; one with a fault is its source, in the colour
            // of what is wrong.
            _ if part.math => out.push(formula(&said).span().size(BODY)),
            (Some(link), _) => out.push(styled(&said).link(link).color(token::ACCENT_TEXT)),
            (None, true) => cut(&said, styled, &mut out),
            (None, false) => out.push(styled(&said)),
        }
    }
    out
}

fn heading(level: u8, parts: &[Part], center: bool, on_link: &Option<OnLink>) -> Div {
    // 28, 22.4, 19.2, 16, 14 and 13.6 px, semibold; the first two over a line.
    let scale = [1.75, 1.4, 1.2, 1.0, 0.875, 0.85][usize::from(level.clamp(1, 6)) - 1];
    let head = column().role(Role::Heading).label(plain_spans(parts)).padding_top(8.0).line_height(1.25);
    let head = head.text_size(BODY * scale).font_weight(size::WEIGHT_STRONG);
    let head = head.text_color(if level == 6 { token::TEXT_2 } else { token::TEXT });
    let words = rich(spans(parts), on_link);
    let head =
        if center { head.child(nest::centred(column().child(words), true)) } else { head.child(words) };
    match level {
        1 | 2 => head
            .padding_bottom(if level == 1 { 8.0 } else { 4.0 })
            .border_bottom(1.0)
            .border_color(token::LINE),
        _ => head,
    }
}

fn item(number: Option<u64>, task: Option<bool>, parts: &[Part], on_link: &Option<OnLink>) -> Div {
    let mark = row().width(by_text(22.0)).shrink(0.0).height(by_text(BODY * 1.5)).align_items(Across::Center);
    let mark = match (task, number) {
        (Some(done), _) => {
            // A box that is read, not clicked: outlined, with a check in the accent.
            let tick = row().width(16.0).height(16.0).radius(token::RADIUS_SM).border(1.0);
            let tick =
                tick.border_color(token::LINE_STRONG).align_items(Across::Center).justify(Justify::Center);
            let tick = tick.role(Role::Checkbox).label(plain_spans(parts)).checked(done);
            mark.child(if done { tick.child(icon(icons::CHECK).color(token::ACCENT_TEXT)) } else { tick })
        }
        (None, Some(number)) => mark.child(text(format!("{number}.")).color(token::TEXT_3)),
        (None, None) => mark.child(text("•").color(token::TEXT_3)),
    };
    let body = column().width(0.0).grow(1.0).child(rich(spans(parts), on_link));
    let body = if task == Some(true) { body.text_color(token::TEXT_3) } else { body };
    row().child(mark).child(body)
}

/// What is drawn from a source, a formula or a diagram, as a line of its own, in the
/// middle; one wider than the page scrolls sideways. One with a fault is its source in a
/// box, and what is wrong under it.
fn figure(drawn: impl View + 'static, fault: Option<String>, source: &str) -> Div {
    if let Some(fault) = fault {
        let note = column().text_size(size::TEXT_SM.size).text_color(token::TEXT_3).child(text(fault));
        return column().gap(6.0).child(code_box("", source, &None)).child(note);
    }
    let line = row().justify(Justify::Center).padding_y(6.0).child(drawn);
    column().child(scroll_x(signal(0.0), line))
}

fn math(source: &str) -> Div {
    let formula = formula(source).display();
    let fault = formula.fault().map(|fault| format!("Math: {fault}"));
    figure(formula, fault, source)
}

/// A diagram: its text is that of the controls of the kit, not of the page.
fn chart(source: &str) -> Div {
    let diagram = diagram(source);
    let fault = diagram.fault().map(|fault| format!("Diagram: {fault}"));
    figure(row().text_size(size::TEXT_MD.size).child(diagram), fault, source)
}

fn block(kind: &Kind, (nest, inside): (Nest, f32), on_link: &Option<OnLink>, base: Option<&Path>) -> Div {
    nest::placed(shown(kind, on_link, base), nest, inside)
}

fn shown(kind: &Kind, on_link: &Option<OnLink>, base: Option<&Path>) -> Div {
    match kind {
        Kind::Paragraph { spans: parts, center: false } => paragraph(parts, on_link, base),
        Kind::Paragraph { spans: parts, center: true } => {
            let line = |line: Vec<Part>| nest::centred(paragraph(&line, on_link, base), true);
            column().children(nest::lines(parts).into_iter().map(line))
        }
        Kind::Heading { level, spans, center } => heading(*level, spans, *center, on_link),
        Kind::Item { number, task, spans, .. } => item(*number, *task, spans, on_link),
        Kind::Alert { kind } => nest::alert_title(*kind),
        Kind::Code { lang, text } if lang == "mermaid" => chart(text),
        Kind::Code { lang, text } => code_box(lang, text, on_link),
        Kind::Math { text } => math(text),
        Kind::Front { text } => code_box("yaml", text, on_link),
        Kind::Rule => column().child(div().height(1.0).bg(token::LINE_STRONG)),
        Kind::Table { align, rows, head } => {
            // One whose longest words are wider than the page scrolls sideways.
            let (align, rows, head) = (align.clone(), rows.clone(), *head);
            let base = base.map(Path::to_path_buf);
            column().child(Table { align, rows, head, on_link: on_link.clone(), base })
        }
    }
}

/// A paragraph: its pictures when it is only images, its words with the images among them,
/// or its words.
fn paragraph(parts: &[Part], on_link: &Option<OnLink>, base: Option<&Path>) -> Div {
    if picture::only_images(parts) {
        return picture::pictures(parts, base, on_link);
    }
    if parts.iter().any(|part| part.image.is_some()) {
        let on_link = on_link.clone();
        let words = move |parts: &[Part], shown: &picture::Shown| {
            column().child(rich(spans_with(parts, shown), &on_link))
        };
        return picture::in_words(parts.to_vec(), base, words);
    }
    match spans(parts) {
        runs if runs.is_empty() => column(),
        runs => column().child(rich(runs, on_link)),
    }
}
