//! The sidebar: the brand, the nine nav items, and the user at its bottom.

use quadra::{Align, Cursor, Div, Paint, State as Is, column, div, row, text};

use crate::spec::*;
use crate::state::State;
use crate::style::{avatar, c, pill, words};

/// Nav item `i`: its icon, its name and, on the one of the messages, the count of the unread.
/// A click makes it the active one; the pointer over another gives it the hover's colour.
fn item(state: State, i: usize, name: &'static str) -> Div {
    let active = move || state.nav.get() == i;
    let icon = move || -> Paint { c(if active() { NAV_ICON_ACTIVE } else { NAV_ICON_COLOR }).into() };
    let ink = move || -> Paint { c(if active() { 0xffffff } else { SIDEBAR_TEXT }).into() };
    let face = row().height(NAV_HEIGHT).radius(NAV_RADIUS).padding_left(16.0).padding_right(12.0);
    let face = face.gap(12.0).align_items(Align::Center).cursor(Cursor::Pointer).text_color(ink);
    let face = face.hover(|s| s.bg(c(NAV_HOVER))).when(Is::SELECTED, |s| s.bg(c(NAV_ACTIVE)));
    let face = face.child(div().size(NAV_ICON, NAV_ICON).shrink(0.0).radius(4.0).bg(icon));
    let mut face = face.child(div().grow(1.0).child(text(name).size(FONT_SIZE)));
    if i == BADGE_ITEM {
        face = face.child(pill(BADGE_COUNT.to_string(), 20.0, 7.0, BADGE_BG, 0xffffff));
    }
    let face = face.label(name).selected(active);
    quadra_headless::button(face).on_click(move || state.nav.set(i)).build()
}

pub fn sidebar(state: State) -> Div {
    let logo = div().size(LOGO_SIZE, LOGO_SIZE).radius(LOGO_RADIUS).bg(c(LOGO));
    let brand = row().height(TOPBAR_HEIGHT).shrink(0.0).padding_left(20.0).gap(12.0);
    let brand = brand.align_items(Align::Center).child(logo);
    let brand = brand.child(words(APP_NAME, TITLE_FONT, 0xffffff).weight(600));
    let nav = column().padding_x(NAV_X).padding_top(NAV_TOP - TOPBAR_HEIGHT).gap(NAV_STRIDE - NAV_HEIGHT);
    let nav = nav.children(NAV_ITEMS.iter().enumerate().map(|(i, name)| item(state, i, name)));
    let who = column().child(words(USER_NAME, 14.0, 0xffffff)).child(words(USER_ROLE, 12.0, SIDEBAR_MUTED));
    let user = row().height(WINDOW.1 - USER_RULE_Y - 1.0).shrink(0.0).padding_left(20.0).padding_top(19.0);
    let user = user.gap(12.0).child(avatar(USER_AVATAR, USER_COLOR, USER_INITIALS, 12.0)).child(who);
    let rule = div().height(1.0).shrink(0.0).bg(c(SIDEBAR_RULE));
    let side = column().width(SIDEBAR_WIDTH).shrink(0.0).bg(c(SIDEBAR_BG));
    side.child(brand).child(nav).child(div().grow(1.0)).child(rule).child(user)
}
