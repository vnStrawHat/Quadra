//! What the keys alone reach (issues #51, #54, #59, #60): a notification's buttons, the seam
//! of a split, a tooltip; and the cross of a tab, pressed in a box larger than it is drawn.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use quadra_design::work::{Tab, tab_strip};
use quadra_design::{Notice, Notices, button, dark, notices, split, tooltip};
use quadra_platform::{Key, Mods};
use quadra_reactive::signal;
use quadra_testing::Harness;
use quadra_tree::{PointerInput, Role, SemanticAction};
use quadra_view::{View, column, div, text};

fn mounted<V: View>(build: impl FnOnce() -> V) -> Harness {
    let mut h = Harness::new();
    h.tree.set_theme(Rc::new(dark().theme()));
    h.tree.set_keymap(Rc::new(quadra_design::keymap()));
    h.mount(build);
    h.frame();
    h
}

fn wait(h: &mut Harness, ms: u64) {
    h.advance(Duration::from_millis(ms));
    h.frame();
    while h.frame_if_needed().is_some() {}
}

fn press(h: &mut Harness, key: Key) {
    h.key(key, Mods::NONE);
    wait(h, 0);
}

#[test]
fn tab_reaches_the_buttons_of_a_notification_after_the_windows_own() {
    let (told, retried): (Rc<Cell<Option<Notices>>>, Rc<Cell<u32>>) = Default::default();
    let (tell, again) = (told.clone(), retried.clone());
    let mut h = mounted(move || {
        let all = notices().above(28.0);
        tell.set(Some(all));
        quadra_design::root().child(button("Page").test_id("page")).child(all.host())
    });
    let all = told.take().unwrap();
    all.notify(Notice::new("Build failed").action("Retry", move || again.set(again.get() + 1)));
    wait(&mut h, 0);
    // What has the focus, by the name a reader hears.
    let named = |h: &Harness| {
        let nodes = h.tree.semantic_tree().nodes;
        let has = nodes.iter().find(|n| h.tree.node_of(n.id) == h.tree.focused());
        has.map(|n| n.semantics.name.clone())
    };
    let mut stops = Vec::new();
    for _ in 0..4 {
        press(&mut h, Key::Tab);
        stops.push(named(&h).unwrap_or_default());
    }
    assert_eq!(stops, ["Page", "Dismiss notification", "Retry", "Page"]);
    // Back from the window's first stop, the last of what floats; Enter answers the card.
    h.key(Key::Tab, Mods::SHIFT);
    wait(&mut h, 0);
    assert_eq!(named(&h).as_deref(), Some("Retry"));
    press(&mut h, Key::Enter);
    assert_eq!((retried.get(), h.has_text("Build failed")), (1, false));
}

#[test]
fn the_seam_of_a_split_is_a_slider_the_arrows_move() {
    for stacked in [false, true] {
        let share = signal(0.25f32);
        let mut h = mounted(move || {
            let both = split(div().child(text("first")), div().child(text("second")), share);
            if stacked { both.stacked() } else { both }
        });
        let tree = h.semantics();
        assert!(tree.contains("Slider \"Resize\""), "{tree}");
        press(&mut h, Key::Tab);
        let seam = h.get_by_role(Role::Slider, "Resize").node();
        assert_eq!(h.tree.focused(), Some(seam));
        // An arrow moves the seam the way it points, by 2 % of the whole.
        let (toward, back) = if stacked { (Key::Down, Key::Up) } else { (Key::Right, Key::Left) };
        press(&mut h, toward);
        assert!((share.get_untracked() - 0.27).abs() < 1e-5, "{stacked}: {}", share.get_untracked());
        press(&mut h, back);
        press(&mut h, back);
        assert!((share.get_untracked() - 0.23).abs() < 1e-5, "{stacked}: {}", share.get_untracked());
        // Home and End are the ends a drag has: no pane under 80 px of the 800 or the 600.
        let whole = if stacked { 600.0 } else { 800.0 };
        press(&mut h, Key::Home);
        assert_eq!(share.get_untracked(), 80.0 / whole);
        press(&mut h, Key::End);
        assert_eq!(share.get_untracked(), 1.0 - 80.0 / whole);
        // Enter makes the panes even, and a reader steps it.
        press(&mut h, Key::Enter);
        assert_eq!(share.get_untracked(), 0.5);
        assert!(h.tree.act(seam, &SemanticAction::Increment));
        assert!((share.get_untracked() - 0.52).abs() < 1e-5);
        wait(&mut h, 0);
        assert!(h.semantics().contains("Slider \"Resize\" = \"52%\""), "{}", h.semantics());
    }
}

#[test]
fn a_tooltip_shows_on_the_focus_the_keys_gave_and_escape_sends_it_away() {
    let closed = signal(0);
    let mut h = mounted(move || {
        let save = tooltip("Save the file", button("Save").test_id("save"));
        // Escape under it is the page's when no tooltip shows.
        let page = column().focusable().on_key_down(move |e| {
            if e.key == Key::Escape {
                closed.update(|n| *n += 1);
            }
        });
        quadra_design::root().child(page.child(save).child(button("Other").test_id("other")))
    });
    let shows = |h: &Harness| h.semantics().contains("Tooltip");
    // The focus a click gave shows nothing.
    h.get_by_test_id("other").click();
    let save = h.get_by_test_id("save").node();
    let at = h.tree.window_rect(save).center();
    h.click(at.x, at.y);
    h.pointer(PointerInput::Move, 600.0, 500.0);
    wait(&mut h, 800);
    assert!(h.tree.focused() == Some(save) && !shows(&h));
    // The focus the keys gave does, after the rest.
    press(&mut h, Key::Tab);
    h.key(Key::Tab, Mods::SHIFT);
    wait(&mut h, 0);
    wait(&mut h, 400);
    assert!(h.tree.focused() == Some(save) && !shows(&h));
    wait(&mut h, 200);
    assert!(shows(&h) && h.has_text("Save the file"));
    // Escape sends it away and is heard by nothing else; the next one is the page's.
    press(&mut h, Key::Escape);
    assert!(!shows(&h) && closed.get_untracked() == 0);
    press(&mut h, Key::Escape);
    assert_eq!(closed.get_untracked(), 1);
    // It goes with the focus too, and Escape sends away the one the pointer brought.
    h.key(Key::Tab, Mods::SHIFT);
    press(&mut h, Key::Tab);
    wait(&mut h, 600);
    assert!(shows(&h));
    press(&mut h, Key::Tab);
    assert!(!shows(&h));
    h.pointer(PointerInput::Move, at.x, at.y);
    wait(&mut h, 600);
    assert!(shows(&h));
    press(&mut h, Key::Escape);
    assert!(!shows(&h));
}

#[test]
fn the_cross_of_a_tab_is_pressed_in_a_box_of_24_around_the_18_it_is_drawn_in() {
    let tabs = signal(vec![Tab::new("a", "Alpha"), Tab::new("b", "Beta"), Tab::new("c", "Gamma")]);
    let active = signal("a".to_string());
    let mut h = mounted(move || {
        let strip =
            tab_strip(tabs, active).on_close(move |id| tabs.update(|all| all.retain(|tab| tab.id != id)));
        quadra_design::root().child(column().width(600.0).child(strip))
    });
    let ids =
        move || tabs.with_untracked(|all| all.iter().map(|tab| tab.id.clone()).collect::<Vec<_>>().join(" "));
    let crosses = h.query(|n| n.semantics.role == Role::Button && n.semantics.name == "Close");
    let (cross, tab) = (h.tree.window_rect(crosses[1]), h.get_by_role(Role::Tab, "Beta").node());
    let tab = h.tree.window_rect(tab);
    // As wide as before: the cross takes the room of 14 it had, and is pressed 24 square.
    assert_eq!((cross.width, cross.height), (24.0, 24.0));
    assert!(
        cross.y >= tab.y && cross.bottom() <= tab.bottom() && cross.right() <= tab.right(),
        "{cross:?} in {tab:?}"
    );
    // 11 px left of its middle is outside the 18 that is drawn, and closes the tab still.
    let at = cross.center();
    h.pointer(PointerInput::Down, at.x - 11.0, at.y);
    h.pointer(PointerInput::Up, at.x - 11.0, at.y);
    wait(&mut h, 0);
    assert_eq!((ids(), active.get_untracked()), ("a c".to_string(), "a".to_string()));
}
