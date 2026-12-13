//! A table's menu of rows (specs/13, "Table"): a click with the other button on a row, or
//! the menu key on the row the keys are on, opens a menu for the rows it acts on.

use std::cell::RefCell;
use std::rc::Rc;

use quadra_headless::table::Sheet;
use quadra_platform::{Key, Mods};
use quadra_prim::Point;
use quadra_reactive::{Scope, Signal, on_cleanup};
use quadra_tree::NodeId;
use quadra_view::{AnyView, Div, MountCx, NodeRef};

use crate::menu::{MenuItem, context_menu, open_at};

/// What builds the menu from the rows it acts on, as the data numbers them.
pub(crate) type RowMenu = Rc<dyn Fn(&[usize]) -> Vec<MenuItem>>;

/// A row mounted now, and the place it shows.
type Shown = Rc<(Signal<usize>, NodeRef)>;

/// The rows mounted now: where the menu key opens the menu.
pub(crate) type Mounted = Rc<RefCell<Vec<Shown>>>;

/// A row with the menu, which it opens for the rows `Sheet::menu_rows` gives.
pub(crate) fn row(
    line: Div,
    sheet: &Sheet,
    place: Signal<usize>,
    items: &RowMenu,
    mounted: &Mounted,
) -> AnyView {
    let at = NodeRef::new();
    let shown: Shown = Rc::new((place, at.clone()));
    mounted.borrow_mut().push(shown.clone());
    let gone = mounted.clone();
    on_cleanup(move || gone.borrow_mut().retain(|row| !Rc::ptr_eq(row, &shown)));
    let (sheet, items) = (sheet.clone(), items.clone());
    AnyView::new(context_menu(line.node_ref(&at), move || items(&sheet.menu_rows(place.get_untracked()))))
}

/// The menu key and Shift-F10 open the menu under the row the keys are on, if it shows.
pub(crate) fn keys(cx: &mut MountCx, table: NodeId, sheet: Sheet, items: RowMenu, mounted: Mounted) {
    let (owner, handle) = (Scope::current(), cx.handle.clone());
    cx.tree.on_key(table, true, move |e| {
        if !(e.key == Key::Menu || e.key == Key::F10 && e.mods == Mods::SHIFT) {
            return;
        }
        let Some(place) = sheet.cursor.get_untracked() else { return };
        let shows =
            mounted.borrow().iter().find(|row| row.0.get_untracked() == place).and_then(|row| row.1.get());
        let Some(node) = shows else { return };
        let (rows, items) = (sheet.menu_rows(place), items.clone());
        handle.with(move |tree| {
            let rect = tree.window_rect(node);
            open_at(tree, owner, Point::new(rect.x, rect.y + rect.height), items(&rows), None)
        });
        e.stop();
    });
}
