//! The link under the pointer while Ctrl is held is in the colour of a URL, its text and its
//! line, whatever the highlighting and the program's colours (specs/18, "Links"). Cells are
//! 6 x 14 px from the padding of 8 px.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use quadra_platform::{Key, Mods, MouseButton};
use quadra_prim::{Color, Point};
use quadra_reactive::signal;
use quadra_render::{Kind, Step};
use quadra_term::vt::ResizePolicy;
use quadra_term::{Highlight, Session, TermColors, TermLook, terminal};
use quadra_testing::Harness;
use quadra_tree::{PointerInput, Role};
use quadra_view::column;

const LINK: Color = Color::rgb(0x40A0FF);

/// A terminal that was painted with `fed`, focused, the pointer at the cell of `col`.
fn term(fed: &str, highlighting: bool, ligatures: bool, col: usize) -> Harness {
    let mut h = Harness::new();
    let slot = Rc::new(RefCell::new(None));
    let out = slot.clone();
    h.mount(move || {
        let s = Session::new(ResizePolicy::BottomAnchor);
        *out.borrow_mut() = Some(s.clone());
        let mut colors = TermColors::default();
        colors.highlights[Highlight::Url.index()] = Some(LINK);
        let look =
            TermLook { size: 10.0, line_height: 1.4, highlighting, ligatures, colors, ..Default::default() };
        column().size(400.0, 140.0).child(terminal(&s).look(signal(look)).on_link(|_| {}))
    });
    h.settle();
    let id = h.query(|n| n.semantics.role == Role::TextInput)[0];
    h.tree.focus(id);
    let s: Session = slot.borrow_mut().take().unwrap();
    s.feeder().feed(fed.as_bytes(), Instant::now());
    h.settle();
    let at = Point::new(8.0 + col as f32 * 6.0 + 3.0, 8.0 + 7.0);
    h.tree.pointer(PointerInput::Move, MouseButton::Left, at, Mods::NONE, h.now());
    h.settle();
    h
}

/// How many glyphs, and how many lines under cells, are in the link's colour.
fn linked(h: &mut Harness) -> (usize, usize) {
    h.frame();
    let scene = h.tree.scene();
    let layers = h.renderer.steps().iter().filter_map(|step| match step {
        Step::Layer { id, .. } => Some(scene.layer(*id).instances()),
        _ => None,
    });
    let ink = [LINK.r, LINK.g, LINK.b, LINK.a];
    let all: Vec<_> = layers.flatten().filter(|i| i.color == ink).collect();
    let lines = all.iter().filter(|i| i.kind == Kind::Quad as u32 && i.bounds[3] == 1.0);
    (all.iter().filter(|i| i.kind == Kind::Mono as u32).count(), lines.count())
}

fn ctrl(h: &mut Harness, down: bool) {
    h.tree.key(Key::Ctrl, 0, if down { Mods::CTRL } else { Mods::NONE }, down, false);
    h.settle();
}

#[test]
fn the_link_under_ctrl_is_in_the_colour_of_a_url() {
    let osc8 = |sgr: &str| format!("to \x1b]8;;https://a.test\x1b\\{sgr}click here\x1b[0m\x1b]8;;\x1b\\ now");
    // What is fed, and its glyphs and cells: the space of `click here` has a line and no glyph.
    let links = [
        ("at https://x.test now".to_string(), (14, 14)),
        (osc8(""), (9, 10)),
        (osc8("\x1b[31m"), (9, 10)),
        (osc8("\x1b[38;2;9;200;9m"), (9, 10)),
        (osc8("\x1b[7m"), (9, 10)),
    ];
    for (fed, all) in links {
        for (highlighting, ligatures) in [(false, false), (false, true), (true, false), (true, true)] {
            let case = format!("{fed:?}, highlighting {highlighting}, ligatures {ligatures}");
            let mut h = term(&fed, highlighting, ligatures, 5);
            let before = if highlighting && fed.starts_with("at") { all } else { (0, 0) };
            assert_eq!(linked(&mut h), before, "{case}, before");
            ctrl(&mut h, true);
            assert_eq!(linked(&mut h), all, "{case}, Ctrl held");
            ctrl(&mut h, false);
            assert_eq!(linked(&mut h), before, "{case}, let go");
            // Held again, and the pointer off the link.
            ctrl(&mut h, true);
            assert_eq!(linked(&mut h), all, "{case}, held again");
            let off = Point::new(8.0 + 3.0, 8.0 + 7.0);
            h.tree.pointer(PointerInput::Move, MouseButton::Left, off, Mods::CTRL, h.now());
            h.settle();
            assert_eq!(linked(&mut h), before, "{case}, off it");
        }
    }
}
