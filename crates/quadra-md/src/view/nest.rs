//! Where a block is drawn (specs/13, "Markdown"): in from the items it is under, behind the
//! bars of the quotes and alerts it is in, in the middle when HTML centres it.

use quadra_design::{icon, icons, size, token};
use quadra_layout::{Align as Across, Justify};
use quadra_view::{Div, column, row, text};

use super::DEEPEST;
use crate::block::{Alert, Nest};
use crate::inline::Span;

/// The colour and the icon of an alert, as GitHub shows them.
fn look(alert: Alert) -> (quadra_tree::Token, &'static str) {
    match alert {
        Alert::Note => (token::INFO, icons::INFO),
        Alert::Tip => (token::OK, icons::CIRCLE_CHECK),
        Alert::Important => (token::HUE_PURPLE, icons::MESSAGE_SQUARE),
        Alert::Warning => (token::WARN, icons::TRIANGLE_ALERT),
        Alert::Caution => (token::ERROR, icons::CIRCLE_ALERT),
    }
}

/// The line an alert starts with: its icon and its title, in its colour.
pub(super) fn alert_title(alert: Alert) -> Div {
    let (color, mark) = look(alert);
    let title = row().gap(8.0).align_items(Across::Center).text_color(color);
    title
        .font_weight(size::WEIGHT_STRONG)
        .child(icon(mark).size(16.0).color(color))
        .child(text(alert.title()))
}

/// A block where it is: in from its items, behind a bar for each quote it is in (in an
/// alert's colour, for the innermost when it is in one). `inside` is the room above it within
/// the bars of the quotes it shares with the block before, so that their bars go on unbroken.
pub(super) fn placed(body: Div, nest: Nest, inside: f32) -> Div {
    let quotes = usize::from(nest.quotes).min(DEEPEST);
    let opened = usize::from(nest.opens).min(quotes);
    // The items outside the quotes are in front of their bars; those inside, behind.
    let outer = if quotes > 0 { nest.outer_items.min(nest.items) } else { 0 };
    let indent = |items: u8| usize::from(items).min(DEEPEST) as f32 * 22.0;
    // A box is added only where there is something to draw: most blocks are in nothing.
    let inner = nest.items - outer;
    let mut out = if inner > 0 { column().padding_left(indent(inner)).child(body) } else { body };
    for k in 0..quotes {
        if k == opened && inside > 0.0 {
            out = column().padding_top(inside).child(out);
        }
        let bar = match nest.alert {
            Some(alert) if k == 0 => look(alert).0,
            _ => token::LINE_STRONG,
        };
        let shade = if nest.alert.is_some() { token::TEXT } else { token::TEXT_2 };
        out = column().border_left(4.0).border_color(bar).padding_left(16.0).text_color(shade).child(out);
    }
    if outer > 0 { column().padding_left(indent(outer)).child(out) } else { out }
}

/// What is in the middle: a box of a line in the middle of the page.
pub(super) fn centred(what: Div, center: bool) -> Div {
    if center { row().justify(Justify::Center).child(what.align_items(Across::Center)) } else { what }
}

/// Spans cut where their lines break: each line of a centred paragraph is in the middle.
/// (A line too long for the page wraps, and its lines start at the left of its box.)
pub(super) fn lines(parts: &[Span]) -> Vec<Vec<Span>> {
    let mut out = vec![Vec::new()];
    for part in parts {
        if part.image.is_some() {
            out.last_mut().into_iter().for_each(|line| line.push(part.clone()));
            continue;
        }
        for (k, piece) in part.text.split('\n').enumerate() {
            if k > 0 {
                out.push(Vec::new());
            }
            if let Some(line) = out.last_mut().filter(|_| !piece.is_empty()) {
                line.push(Span { text: piece.to_string(), ..part.clone() });
            }
        }
    }
    out
}
