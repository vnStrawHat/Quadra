//! The `list` scenario: the orders alone, in the virtual list. Only the rows in and near the
//! window exist; a row that scrolls out is given another order, and its bindings run.

use std::rc::Rc;

use quadra::{Align, Div, Length, Paint, Signal, column, div, memo, row, signal, text, uniform_list};

use crate::orders::{cells, header, line, track};
use crate::spec::*;
use crate::state::State;
use crate::style::{c, centred};

/// The row at `at`: every part of it follows the order the row shows.
fn order_row(of: impl Fn(usize) -> Order + 'static, at: Signal<usize>) -> Div {
    let it = memo(move || of(at.get()));
    let said = |f: fn(&Order) -> String| move || it.with(f);
    let initials = text(said(|o| o.initials.clone())).size(11.0).weight(600).color(c(0xffffff));
    let face = centred().size(AVATAR, AVATAR).shrink(0.0).radius(AVATAR / 2.0);
    let face = face.bg(move || -> Paint { c(it.with(|o| o.avatar)).into() }).child(initials);
    let who = row().gap(12.0).align_items(Align::Center).child(face);
    let who = who.child(text(said(|o| o.customer.clone())).size(14.0).color(c(TEXT)));
    let pill = centred().height(22.0).padding_x(10.0).radius(11.0);
    let pill = pill.bg(move || -> Paint { c(it.with(|o| o.status.colors().0)).into() });
    let pill = pill.text_color(move || -> Paint { c(it.with(|o| o.status.colors().1)).into() });
    let pill = pill.child(text(said(|o| o.status.label().to_string())).size(12.0).weight(600));
    let fill = div().height(PROGRESS_HEIGHT).radius(3.0).bg(c(PRIMARY));
    let fill = fill.width(move || PROGRESS_WIDTH * it.with(|o| o.progress) as f32 / 100.0);
    let parts = [
        row().child(text(said(Order::number_text)).size(14.0).color(c(MUTED))),
        who,
        row().child(pill),
        row().child(track().child(fill)),
    ];
    let amount = text(said(Order::amount)).size(14.0).weight(600).color(c(TEXT));
    cells(line().width(Length::Fill), parts, row().child(amount))
}

pub fn list(state: State) -> Div {
    let count = state.rows;
    let order_of = memo(move || Rc::new(list_order(count, state.sorted.get())));
    let of = move |at: usize| order(order_of.with(|ids| ids.get(at).copied().unwrap_or(0)) as usize);
    let rows = uniform_list(move || count, ORDER_ROW_HEIGHT, signal(0.0), move |at| order_row(of, at));
    let page = column().width(Length::Fill).height(Length::Fill).bg(c(CARD_BG));
    page.child(header(state)).child(rows.container(div().grow(1.0).min_height(0.0)))
}
