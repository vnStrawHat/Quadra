//! The rows of a menu (specs/design, "Menu"): what each looks like, and where the menu
//! a row opens stands.

use std::rc::Rc;

use quadra_headless::menu::{self, Ends, Line};
use quadra_layout::{Align, Justify};
use quadra_prim::Point;
use quadra_reactive::{Scope, Signal, on_cleanup, signal};
use quadra_tree::{Along, Side, State, Tree};
use quadra_view::{Div, NodeRef, Place, by_text, column, div, row, scroll, text};

use super::MenuItem;
use crate::icon::icon;
use crate::popup::{EDGE, listing, open_now, popup};
use crate::{icons, size, token};

/// The most of a menu that shows before it scrolls.
const MOST: f32 = 450.0;

/// A row that is chosen: an item row high (`token::ROW_ITEM`), 4 px in from the menu's edge, 8 px beside what it holds,
/// 6 px between its parts, the shortcut at the right and 16 px from the label at least.
fn face(item: &MenuItem, marks: bool) -> Div {
    let face = row()
        .height(by_text(token::px(token::ROW_ITEM)))
        .grow(1.0)
        .padding_x(token::SPACE_MD)
        .gap(token::SPACE_SM)
        .radius(token::RADIUS_SM);
    let face = face.align_items(Align::Center);
    let face = face.hover(|s| s.bg(token::PANEL_HOVER)).when(State::SELECTED, |s| s.bg(token::PRESS));
    let face = if item.danger { face.text_color(token::ERROR) } else { face };
    let face = face.when(State::DISABLED, |s| s.text_color(token::TEXT_DISABLED));
    let face = match (marks, item.checked, item.icon) {
        (false, ..) => face,
        (_, Some(true), _) if item.quiet => face.child(icon(icons::CHECK).color(token::TEXT_2)),
        (_, Some(true), _) => face.child(icon(icons::CHECK).color(token::ACCENT_TEXT)),
        (_, _, Some(body)) if item.disabled => face.child(icon(body)),
        (_, _, Some(body)) => face.child(icon(body).color(token::TEXT_2)),
        _ => match (item.dot, item.swatch) {
            (Some(color), _) => face.child(row().width(14.0).justify(Justify::Center).child(dot(color))),
            (_, Some(color)) => face.child(
                row()
                    .width(14.0)
                    .justify(Justify::Center)
                    .child(div().size(10.0, 10.0).radius(token::RADIUS_XS).bg(color)),
            ),
            _ => face.child(div().width(14.0)),
        },
    };
    // One line, in a box that may shrink: what the menu's width has no room for is cut.
    let label = text(item.label.clone());
    let label = if item.cut_start { label.ellipsis_start() } else { label.ellipsis() };
    let face = face.child(div().min_width(0.0).child(label));
    // The detail is the row's description to a reader, not part of its name.
    let face = match &item.detail {
        Some(words) => {
            let (told, words) = (NodeRef::new(), text(words.clone()).ellipsis());
            let words = div().min_width(0.0).text_size(12.0).text_color(token::TEXT_2).child(words);
            face.described_by(&told).child(words.node_ref(&told))
        }
        None => face,
    };
    let face = face.child(div().grow(1.0).min_width(16.0));
    // The shortcut in 12 px; disabled, in the row's colour.
    let face = match &item.keys {
        Some(keys) => {
            // The keys keep their width: they are never cut, and never wrap.
            let keys = div().shrink(0.0).text_size(size::TEXT_SM.size).child(text(keys.clone()));
            let keys = if item.disabled { keys } else { keys.text_color(token::TEXT_2) };
            face.child(if item.mono { keys.font_family(crate::fonts::MONO) } else { keys })
        }
        None => face,
    };
    match item.items.is_empty() {
        true => face,
        false => face.child(icon(icons::CHEVRON_RIGHT).size(12.0).color(token::TEXT_2)),
    }
}

/// A dot of 7 px.
fn dot(color: quadra_tree::Token) -> Div {
    div().size(7.0, 7.0).radius(1.0).bg(color)
}

/// The rows of a menu as a view: the headless crate's (`quadra_headless::menu`) with the kit's faces.
pub(crate) fn rows(items: Vec<MenuItem>, ends: Ends) -> Div {
    let marks = items.iter().any(|item| {
        item.icon.is_some() || item.dot.is_some() || item.swatch.is_some() || item.checked.is_some()
    });
    let mut lines = Vec::new();
    let (row_px, head_px) = (token::px(token::ROW_ITEM), token::px(token::ROW_DATA));
    let mut height = 8.0;
    for item in items {
        if item.separator {
            let rule =
                div().height(9.0).padding_y(token::SPACE_XS).child(div().grow(1.0).bg(token::LINE_STRONG));
            lines.push(Line::Part(Box::new(rule)));
            height += 9.0;
            continue;
        }
        if item.heading {
            let words = text(item.label.clone()).size(size::TEXT_SM.size).color(token::TEXT_2);
            let head = row()
                .height(by_text(head_px))
                .padding_x(token::SPACE_MD)
                .align_items(Align::Center)
                .child(words);
            lines.push(Line::Part(Box::new(head)));
            height += head_px;
            continue;
        }
        height += row_px;
        let mut line = menu::Row::new(face(&item, marks), item.label.clone());
        let (mut wrap, beside) = (div().padding_x(token::SPACE_XS), NodeRef::new());
        if !item.items.is_empty() {
            // Beside the menu's edge, not over it: on its right, or on its left where only that
            // fits, its first row level with this one. It stands against a box as wide as the
            // menu and 0 high (the pointer never finds it), 5 px above the row: the menu's
            // border and the 4 px over its first row.
            let edge = div().absolute().left(-1.0).right(-1.0).top(-5.0).height(0.0).node_ref(&beside);
            wrap = wrap.child(edge);
            let inside = item.items.clone();
            line.inner = Some(Rc::new(move |at: &NodeRef, shown, ends| {
                let place = Place::Beside(beside.clone(), Side::Right, Along::Start, 0.0);
                let inside = inside.clone();
                popup(shown, listing(place), Some(at.clone()), move || rows(inside.clone(), ends.clone()))
            }));
        }
        (line.line, line.disabled, line.checked, line.select) =
            (Some(wrap), item.disabled, item.checked, item.select.clone());
        lines.push(Line::Row(Box::new(line)));
    }
    let list = menu::rows(column().min_width(200.0 - EDGE).padding_y(token::SPACE_XS), lines, ends);
    // A long menu shows so much of itself, and scrolls.
    match height > MOST {
        true => column().child(scroll(signal(0.0), list).container(div().height(MOST))),
        false => list,
    }
}

/// Opens a menu of `items` at `at` as a context menu does: under it by the gap of a popup,
/// so the pointer is over none of its rows. No items, no menu: an app's setting may turn it
/// off. `shown` is true while it is open.
pub(crate) fn open_at(
    tree: &mut Tree,
    owner: Scope,
    at: Point,
    items: Vec<MenuItem>,
    shown: Option<Signal<bool>>,
) {
    if items.is_empty() {
        return;
    }
    open_now(tree, owner, Place::At(Point::new(at.x, at.y + 4.0)), move |close| {
        // In the popup's scope: it ends as the popup closes.
        if let Some(shown) = shown {
            shown.try_set(true);
            on_cleanup(move || {
                shown.try_set(false);
            });
        }
        rows(items, Ends { done: close, leave: None })
    })
}
