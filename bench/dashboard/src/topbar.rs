//! The top bar: the page's title, the search, the live switch with its spinner, the export
//! button with its menu, and the avatar. Each is at the place the spec gives, from the bar's
//! left edge (the window's x less the sidebar).

use std::rc::Rc;
use std::time::Duration;

use quadra::{
    Align, Along, Div, Ease, NodeRef, Place, Side, column, div, interval, row, show, text_input, timeline,
};
use quadra_headless::menu::{self, Ends, Line, Row};
use quadra_headless::popup;

use crate::controls::{button, switch};
use crate::spec::*;
use crate::state::State;
use crate::style::{avatar, c, card, words};

/// A place in the bar, by the window's x and y.
fn at(x: f32, y: f32) -> Div {
    div().absolute().left(x - SIDEBAR_WIDTH).top(y)
}

/// The spinner: a square that turns once a second at one speed. It is there while the live
/// switch is on, and so is its timer, which ticks every 100 ms: both end with its scope.
fn spinner(state: State) -> Div {
    state.tick.set(0);
    let every = Duration::from_millis(LIVE_INTERVAL_MS);
    interval(every, move || state.tick.update(|tick| *tick += 1));
    let turn = timeline().to(SPINNER_PERIOD_MS, Ease::Linear, |s| s.rotate(360.0)).forever();
    div().size(SPINNER_SIZE, SPINNER_SIZE).radius(SPINNER_RADIUS).bg(c(PRIMARY)).animate(turn)
}

/// The export menu under its button: three items that close it.
fn export_menu(state: State, opener: NodeRef) -> impl quadra::View {
    let rows = move || {
        let line = |name: &&str| {
            let face = row().height(MENU_ITEM_HEIGHT).padding_left(12.0).radius(6.0);
            let face = face.align_items(Align::Center).hover(|s| s.bg(c(MENU_HOVER)));
            let mut item = Row::new(face.child(words(*name, 14.0, TEXT)), name.to_string());
            item.select = Some(Rc::new(|| ()));
            Line::Row(Box::new(item))
        };
        let ends = Ends { done: Rc::new(move || state.menu.set(false)), leave: None };
        menu::rows(
            column().width(MENU_WIDTH - 2.0 * MENU_PADDING - 2.0),
            MENU_ITEMS.iter().map(line).collect(),
            ends,
        )
    };
    let plane = || card().radius(8.0).border(1.0).border_color(c(RULE)).padding(MENU_PADDING);
    let place = Place::Beside(opener.clone(), Side::Below, Along::Start, MENU_Y - 50.0);
    popup::popup(state.menu, place, Some(opener), plane, rows)
}

pub fn topbar(state: State) -> Div {
    let opener = NodeRef::new();
    let title = row().absolute().left(TOPBAR_TITLE_X - SIDEBAR_WIDTH).top(0.0).height(TOPBAR_HEIGHT - 1.0);
    let title = title.align_items(Align::Center).child(words(PAGE_TITLE, TITLE_FONT + 4.0, TEXT).weight(600));
    let field = text_input(state.search).size(FONT_SIZE).color(c(TEXT)).placeholder(SEARCH_PLACEHOLDER);
    let search = at(SEARCH_X, 14.0).size(SEARCH_WIDTH, CONTROL_HEIGHT).radius(8.0).border(1.0);
    let search = search.border_color(c(INPUT_BORDER)).bg(c(INPUT_BG)).padding_x(12.0);
    let search = search.align_items(Align::Center).placeholder_color(c(MUTED)).child(field.label("Search"));
    let live = at(LIVE_X, LIVE_Y).child(switch(state.live, LIVE_LABEL));
    let turning = show(move || state.live.get(), move || spinner(state))
        .container(at(SPINNER_X, 32.0 - SPINNER_SIZE / 2.0));
    let export = button(EXPORT_LABEL, true, move || state.menu.update(|open| *open = !*open));
    let export = at(EXPORT_X, 14.0).child(export.width(EXPORT_WIDTH).node_ref(&opener).expanded(state.menu));
    let me = at(TOPBAR_AVATAR_X, 14.0).child(avatar(36.0, USER_COLOR, USER_INITIALS, 13.0));
    let bar =
        div().height(TOPBAR_HEIGHT).shrink(0.0).bg(c(TOPBAR_BG)).border_bottom(1.0).border_color(c(RULE));
    let bar = bar.child(title).child(search).child(live).child(turning).child(export).child(me);
    bar.child(export_menu(state, opener))
}
