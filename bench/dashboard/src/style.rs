//! The look the spec gives: its colours as colours, its shadows as the theme's two levels, and
//! the boxes several parts share.

use quadra::{Align, Color, Corners, Div, Justify, TextView, Theme, div, row, text};
use quadra_tree::Cast;

use crate::spec::{CARD_BG, CARD_RADIUS, SHADOW_CARD, SHADOW_SMALL, Shadow};

/// A colour of the spec.
pub fn c(rgb: u32) -> Color {
    Color::rgb(rgb)
}

/// Words of a size and a colour.
pub fn words(says: impl Into<String>, px: f32, rgb: u32) -> TextView {
    text(says.into()).size(px).color(c(rgb))
}

/// The theme: no roles, and the spec's two shadows as level 1 (a card, the menu) and level 2
/// (a primary button, a switch's knob, the chosen segment).
pub fn theme() -> Theme {
    let cast = |s: Shadow| vec![Cast { down: s.y, blur: s.blur, color: c(s.color).alpha(s.alpha) }];
    Theme::new(Vec::new()).with_shadows(vec![cast(SHADOW_CARD), cast(SHADOW_SMALL)])
}

/// The box of every card.
pub fn card() -> Div {
    div().bg(c(CARD_BG)).radius(CARD_RADIUS).elevation(1)
}

/// A box with what it holds in its middle.
pub fn centred() -> Div {
    row().align_items(Align::Center).justify(Justify::Center)
}

/// A circle of `size` in a colour, with white initials of `px`.
pub fn avatar(size: f32, rgb: u32, initials: impl Into<String>, px: f32) -> Div {
    let circle = centred().size(size, size).shrink(0.0).radius(size / 2.0).bg(c(rgb));
    circle.child(words(initials, px, 0xffffff).weight(600))
}

/// A pill: a line of `high` with round ends, `pad` at each side of its words.
pub fn pill(says: impl Into<String>, high: f32, pad: f32, bg: u32, ink: u32) -> Div {
    let pill = centred().height(high).shrink(0.0).padding_x(pad).radius(high / 2.0).bg(c(bg));
    pill.child(words(says, 12.0, ink).weight(600))
}

/// Round corners at the top alone: a bar of the chart, the header of the orders.
pub fn top(radius: f32) -> Corners {
    Corners { top_left: radius, top_right: radius, bottom_right: 0.0, bottom_left: 0.0 }
}
