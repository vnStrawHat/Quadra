//! The rows painted last are kept (specs/18, "The view"): what a terminal shows after output
//! that scrolls, rows copied and moved, is what a terminal shows that was given it at once.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use quadra_prim::Rect;
use quadra_render::{Instance, LayerId, Step};
use quadra_term::vt::ResizePolicy;
use quadra_term::{Session, terminal};
use quadra_testing::Harness;
use quadra_view::column;

fn term() -> (Harness, Session) {
    let mut h = Harness::new();
    let slot = Rc::new(RefCell::new(None));
    let out = slot.clone();
    h.mount(move || {
        let s = Session::new(ResizePolicy::BottomAnchor);
        *out.borrow_mut() = Some(s.clone());
        column().size(400.0, 140.0).child(terminal(&s))
    });
    h.settle();
    let s = slot.borrow_mut().take().unwrap();
    (h, s)
}

/// Every instance the window draws that shows; where a glyph's tile is in the atlas is the
/// order the glyphs came in, not what shows. (A box of no size is kept in its place by a node
/// whose look follows its states: one fed bit by bit has some that one fed at once has not.)
fn drawn(h: &Harness) -> Vec<Instance> {
    let (scene, mut steps) = (h.tree.scene(), Vec::new());
    scene.steps(Rect::new(0.0, 0.0, 800.0, 600.0), &mut steps);
    let layers: Vec<LayerId> = steps
        .iter()
        .filter_map(|step| if let Step::Layer { id, .. } = *step { Some(id) } else { None })
        .collect();
    let all = layers.iter().flat_map(|&id| scene.layer(id).instances().iter());
    let shows = |i: &&Instance| i.kind != 0 || (i.bounds[2] > 0.0 && i.bounds[3] > 0.0);
    all.filter(shows).map(|i| Instance { uv: [0.0; 4], ..*i }).collect()
}

#[test]
fn rows_copied_and_moved_show_what_rows_painted_anew_show() {
    let (mut fed, s) = term();
    let mut all = Vec::new();
    for n in 0..30 {
        let line = format!("\x1b[3{}mline {n}\x1b[0m and \x1b[1mbold\x1b[0m text\r\n", n % 8);
        s.feeder().feed(line.as_bytes(), Instant::now());
        all.extend_from_slice(line.as_bytes());
        fed.settle();
    }
    // A row changed in place among rows that stay.
    let change = b"\x1b[3Ano more\x1b[K\x1b[3B";
    s.feeder().feed(change, Instant::now());
    all.extend_from_slice(change);
    fed.settle();
    let (mut once, t) = term();
    t.feeder().feed(&all, Instant::now());
    once.settle();
    assert_eq!(drawn(&fed), drawn(&once));
}
