//! What the content shows under the top bar: the overview, the messages, or an empty page. A
//! page is mounted when its nav item becomes the active one and removed when another does.

use quadra::{
    Align, AnyView, Direction, Div, Length, Region, column, div, dynamic, row, scroll, signal, text,
};

use crate::spec::*;
use crate::state::State;
use crate::style::{avatar, c, card, words};
use crate::{orders, overview};

/// The box a page scrolls in: the rest of the window, on the page's ground.
fn pane() -> Div {
    div().grow(1.0).min_height(0.0).bg(c(PAGE_BG))
}

/// The blocks of a page, in the content's padding.
fn blocks(gap: f32) -> Div {
    column().padding(CONTENT_PADDING).gap(gap)
}

/// One message: the author's avatar, the name and the time on a line, and the words, which
/// wrap at the card's right padding.
fn message_card(i: usize) -> Div {
    let m = message(i);
    let head = row().height(MESSAGE_LINE).gap(8.0).align_items(Align::Center);
    let head = head.child(words(m.author, 14.0, TEXT).weight(600)).child(words(m.time, 13.0, MUTED));
    let body = text(m.body).size(FONT_SIZE).line_height(MESSAGE_LINE / FONT_SIZE).color(c(TEXT));
    let says = column().grow(1.0).min_width(0.0).child(head).child(body);
    let face = card().direction(Direction::Row).shrink(0.0).align_items(Align::Start);
    let face = face.padding_y(MESSAGE_PADDING.0).padding_x(MESSAGE_PADDING.1);
    let face = face.gap(MESSAGE_TEXT_X - MESSAGE_PADDING.1 - MESSAGE_AVATAR);
    face.child(avatar(MESSAGE_AVATAR, m.avatar, m.initials, 13.0)).child(says)
}

fn overview(state: State) -> Region {
    let second = row().gap(GAP).shrink(0.0).child(overview::chart(state)).child(overview::filters(state));
    let page = blocks(GAP).child(overview::metrics(state)).child(second).child(orders::table(state));
    scroll(signal(0.0), page).container(pane())
}

fn messages(count: usize) -> Region {
    scroll(signal(0.0), blocks(MESSAGE_GAP).children((0..count).map(message_card))).container(pane())
}

fn empty() -> Div {
    let label =
        row().width(Length::Fill).justify(quadra::Justify::Center).child(words(EMPTY_LABEL, 14.0, MUTED));
    pane().padding_top(EMPTY_TOP).child(label)
}

pub fn content(state: State) -> Region {
    let shown = move || match page(state.nav.get()) {
        Page::Overview => AnyView::new(overview(state)),
        Page::Messages => AnyView::new(messages(state.rows)),
        Page::Empty => AnyView::new(empty()),
    };
    dynamic(shown).container(column().grow(1.0).min_height(0.0))
}
