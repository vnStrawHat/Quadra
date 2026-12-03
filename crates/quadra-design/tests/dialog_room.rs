//! A dialog and the room it has (specs/design/surfaces.md, "Dialog"; issues #52 and #53): it
//! is never wider than the window, and it asks before it is given up.

use std::rc::Rc;

use quadra_design::{Variant, dark, dialog, input};
use quadra_platform::{Key, Mods};
use quadra_prim::Size;
use quadra_reactive::{Signal, signal};
use quadra_testing::Harness;
use quadra_tree::Role;

fn settle(h: &mut Harness) {
    h.frame();
    while h.frame_if_needed().is_some() {}
}

/// A dialog of `width` with a field and two answers, open in a window `window` wide. `name`
/// says whether it may be given up, and `busy` whether it works.
fn asked(window: f32, width: f32, open: Signal<bool>, name: Signal<String>, busy: Signal<bool>) -> Harness {
    let mut h = Harness::new();
    h.size = Size::new(window, 400.0);
    h.tree.set_theme(Rc::new(dark().theme()));
    h.tree.set_keymap(Rc::new(quadra_design::keymap()));
    h.mount(move || {
        let ask = dialog(open, "Add a host", move || input(name).placeholder("Name").label("Name"))
            .width(width)
            .action("Cancel", Variant::Ghost, || {})
            .action("Add", Variant::Primary, || {})
            .busy("Adding\u{2026}", move || busy.get())
            .on_close(move || name.with(String::is_empty));
        quadra_design::root().child(ask)
    });
    settle(&mut h);
    h
}

#[test]
fn a_dialog_is_as_wide_as_it_was_told_or_as_the_window_whichever_is_less() {
    for (window, width, wide) in
        [(800.0, 440.0, 438.0), (400.0, 440.0, 398.0), (320.0, 440.0, 318.0), (400.0, 560.0, 398.0)]
    {
        let mut h = asked(window, width, signal(true), signal(String::new()), signal(false));
        let page = h.get_by_role(Role::Dialog, "Add a host").node();
        let page = h.tree.window_rect(page);
        assert_eq!(page.width, wide, "a dialog of {width} in {window}");
        assert_eq!(page.x, ((window - wide) / 2.0).round(), "centred in {window}");
        for name in ["Cancel", "Add", "Close"] {
            let button = h.get_by_role(Role::Button, name).node();
            let button = h.tree.window_rect(button);
            assert!(button.x >= page.x && button.right() <= page.right(), "{name} in {window}: {button:?}");
        }
        let field = h.get_by_role(Role::TextInput, "Name").node();
        let field = h.tree.window_rect(field);
        assert!(field.x >= page.x && field.right() <= page.right(), "the field in {window}: {field:?}");
    }
}

#[test]
fn a_dialog_asks_before_it_is_given_up_and_is_not_while_it_works() {
    let (open, name, busy) = (signal(true), signal(String::new()), signal(false));
    let mut h = asked(800.0, 440.0, open, name, busy);
    // Something typed: Escape, the cross and a press outside leave it open, with its words.
    h.get_by_role(Role::TextInput, "Name").type_text("prod");
    settle(&mut h);
    h.key(Key::Escape, Mods::NONE);
    settle(&mut h);
    assert!(open.get_untracked(), "Escape");
    h.get_by_role(Role::Button, "Close").click();
    settle(&mut h);
    assert!(open.get_untracked(), "the cross");
    h.click(20.0, 380.0);
    settle(&mut h);
    assert!(open.get_untracked() && name.get_untracked() == "prod", "a press outside");
    // The press took the focus to the window behind: it is back in the dialog, which
    // still has the keys.
    let field = h.get_by_role(Role::TextInput, "Name").node();
    assert_eq!(h.tree.focused(), Some(field));
    // Nothing typed, and working: it stays while it works, and goes once it does not.
    name.set(String::new());
    busy.set(true);
    settle(&mut h);
    h.key(Key::Escape, Mods::NONE);
    settle(&mut h);
    assert!(open.get_untracked(), "busy");
    busy.set(false);
    settle(&mut h);
    h.key(Key::Escape, Mods::NONE);
    settle(&mut h);
    assert!(!open.get_untracked(), "nothing typed, not busy");
    // An answer closes it whatever was typed.
    open.set(true);
    name.set("prod".into());
    settle(&mut h);
    h.get_by_role(Role::Button, "Cancel").click();
    settle(&mut h);
    assert!(!open.get_untracked(), "an answer");
}
