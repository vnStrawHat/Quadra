//! A table's menu of rows (specs/13, "Table"): it acts on the row the user opened it on, or
//! on the selection when that row is in it; the menu key opens it on the row the keys are on.

use std::cell::RefCell;
use std::rc::Rc;

use quadra_design::{Column, MenuItem, dark, table};
use quadra_platform::{Key, Mods, MouseButton};
use quadra_prim::Point;
use quadra_reactive::{Signal, signal};
use quadra_testing::Harness;
use quadra_tree::{PointerInput, Role};

struct Page {
    h: Harness,
    chosen: Signal<Vec<usize>>,
    /// The rows each "Remove" was chosen for.
    removed: Rc<RefCell<Vec<Vec<usize>>>>,
}

fn page() -> Page {
    let (chosen, removed) = (signal(Vec::new()), Rc::new(RefCell::new(Vec::new())));
    let mut h = Harness::new();
    h.tree.set_theme(Rc::new(dark().theme()));
    h.tree.set_keymap(Rc::new(quadra_design::keymap()));
    let log = removed.clone();
    h.mount(move || {
        let names = table([Column::new("Name")], || 20, |row, _| format!("data-{row}")).selected(chosen);
        let names = names.row_menu(move |rows| {
            let (log, rows) = (log.clone(), rows.to_vec());
            vec![MenuItem::new("Remove").on_select(move || log.borrow_mut().push(rows.clone()))]
        });
        quadra_design::root().child(names)
    });
    h.frame();
    Page { h, chosen, removed }
}

impl Page {
    fn settle(&mut self) {
        self.h.frame();
        while self.h.frame_if_needed().is_some() {}
    }

    fn click(&mut self, name: &str, button: MouseButton, mods: Mods) {
        let node = self.h.get_by_text(name).node();
        let rect = self.h.tree.window_rect(node);
        let at = Point::new(rect.x + 4.0, rect.y + rect.height / 2.0);
        for input in [PointerInput::Move, PointerInput::Down, PointerInput::Up] {
            self.h.tree.pointer(input, button, at, mods, self.h.now());
        }
        self.settle();
    }

    fn remove(&mut self) {
        self.h.get_by_role(Role::MenuItem, "Remove").click();
        self.settle();
    }
}

#[test]
fn a_right_click_outside_the_selection_chooses_the_row_and_the_menu_acts_on_it() {
    let mut p = page();
    p.click("data-1", MouseButton::Left, Mods::NONE);
    p.click("data-3", MouseButton::Right, Mods::NONE);
    assert_eq!(p.chosen.get_untracked(), vec![3]);
    p.remove();
    assert_eq!(*p.removed.borrow(), vec![vec![3]]);
}

#[test]
fn a_right_click_inside_the_selection_keeps_it_and_the_menu_acts_on_all_of_it() {
    let mut p = page();
    p.click("data-2", MouseButton::Left, Mods::NONE);
    p.click("data-5", MouseButton::Left, Mods::CTRL);
    p.click("data-5", MouseButton::Right, Mods::NONE);
    assert_eq!(p.chosen.get_untracked(), vec![2, 5]);
    p.remove();
    assert_eq!(*p.removed.borrow(), vec![vec![2, 5]]);
}

#[test]
fn the_menu_key_and_shift_f10_open_it_on_the_row_the_keys_are_on() {
    let mut p = page();
    p.click("data-1", MouseButton::Left, Mods::NONE);
    p.h.key(Key::Down, Mods::NONE);
    p.settle();
    p.h.key(Key::Menu, Mods::NONE);
    p.settle();
    // Under the row the keys are on.
    let (row, item) = (p.h.get_by_text("data-2").node(), p.h.get_by_role(Role::MenuItem, "Remove").node());
    assert!(p.h.tree.window_rect(item).y > p.h.tree.window_rect(row).y);
    p.remove();
    p.h.key(Key::F10, Mods::SHIFT);
    p.settle();
    p.remove();
    assert_eq!(*p.removed.borrow(), vec![vec![2], vec![2]]);
}
