//! The orders: a header and a row an order, every row a real element. The table shows the
//! orders that pass the filters and the search, by amount when sorted: a keyed list, so a row
//! keeps its nodes while its order stays, and the rows that leave and come are the cost.

use std::rc::Rc;

use quadra::{Align, Cursor, Direction, Div, Justify, Paint, column, div, each, row, text};

use crate::spec::*;
use crate::state::State;
use crate::style::{avatar, c, card, pill, top, words};

/// The cells of a line of the table at the columns' offsets: the order, the customer, the
/// status and the progress, then what ends the line at the amount's right edge.
pub fn cells(line: Div, parts: [Div; 4], amount: Div) -> Div {
    let [order, customer, status, progress] = parts;
    let line = line.padding_left(COL_ORDER).padding_right(992.0 - COL_AMOUNT_END).align_items(Align::Center);
    let line = line.child(order.width(COL_CUSTOMER - COL_ORDER).shrink(0.0));
    let line = line.child(customer.width(COL_STATUS - COL_CUSTOMER).shrink(0.0));
    line.child(status.width(COL_PROGRESS - COL_STATUS).shrink(0.0)).child(progress.grow(1.0)).child(amount)
}

/// The line of an order, with nothing in it yet: 52 high with its rule, lit under the pointer.
pub fn line() -> Div {
    let line = row().height(ORDER_ROW_HEIGHT).shrink(0.0).border_bottom(1.0).border_color(c(ROW_RULE));
    line.hover(|s| s.bg(c(ROW_HOVER)))
}

/// The track of a progress bar, to be given its fill.
pub fn track() -> Div {
    div().size(PROGRESS_WIDTH, PROGRESS_HEIGHT).radius(3.0).bg(c(TRACK))
}

/// The row of one order.
fn order_row(order: &Order) -> Div {
    let (bg, ink) = order.status.colors();
    let who = row().gap(12.0).align_items(Align::Center);
    let who = who.child(avatar(AVATAR, order.avatar, &order.initials, 11.0)).child(words(
        &order.customer,
        14.0,
        TEXT,
    ));
    let fill = div().size(PROGRESS_WIDTH * order.progress as f32 / 100.0, PROGRESS_HEIGHT).radius(3.0);
    let parts = [
        row().child(words(order.number_text(), 14.0, MUTED)),
        who,
        row().child(pill(order.status.label(), 22.0, 10.0, bg, ink)),
        row().child(track().child(fill.bg(c(PRIMARY)))),
    ];
    cells(line(), parts, row().child(words(order.amount(), 14.0, TEXT).weight(600)))
}

/// The header: the columns' titles, the last of which sorts the orders by a click and is in
/// the primary colour while they are sorted.
pub fn header(state: State) -> Div {
    let title = |i: usize| row().child(words(COLUMNS[i], 12.0, MUTED).weight(600));
    let ink = move || -> Paint { c(if state.sorted.get() { PRIMARY } else { MUTED }).into() };
    let sort = row().width(SORT_WIDTH).height(TABLE_HEADER_HEIGHT - 1.0).justify(Justify::End);
    let sort =
        sort.align_items(Align::Center).cursor(Cursor::Pointer).text_color(ink).label("Sort by amount");
    let sort = sort.child(text(COLUMNS[SORT_COLUMN]).size(12.0).weight(600));
    let sort = quadra_headless::button(sort).on_click(move || state.sorted.update(|on| *on = !*on)).build();
    let head = row().height(TABLE_HEADER_HEIGHT).shrink(0.0).bg(c(TABLE_HEADER_BG));
    cells(head.border_bottom(1.0).border_color(c(RULE)), [title(0), title(1), title(2), title(3)], sort)
}

/// The orders card of the overview.
pub fn table(state: State) -> Div {
    let all: Rc<Vec<Order>> = Rc::new(orders(state.rows));
    let kept = all.clone();
    let ids = move || {
        let (shown, search) = (state.shown.map(|on| on.get()), state.search.get());
        let passes = |i: &u32| visible(&kept[*i as usize], &shown, &search);
        let mut ids: Vec<u32> = (0..kept.len() as u32).filter(passes).collect();
        if state.sorted.get() {
            ids.sort_by_key(|i| std::cmp::Reverse(kept[*i as usize].cents));
        }
        ids
    };
    let rows = each(ids, |id| *id, move |id| order_row(&all[id.get_untracked() as usize]));
    let head = header(state).radii(top(CARD_RADIUS));
    card().direction(Direction::Column).shrink(0.0).child(head).child(rows.container(column()))
}
