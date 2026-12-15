//! An OSC 8 link over several rows (specs/18, "Links"): rows a program places itself, with an
//! id and without, beside another pane, and rows that name another place than the target.
//! Cells are 6 x 14 px from the padding of 8 px, 64 to a row.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use quadra_platform::{Mods, MouseButton};
use quadra_prim::Point;
use quadra_render::{Kind, Step};
use quadra_term::vt::ResizePolicy;
use quadra_term::{Session, TermLink, terminal};
use quadra_testing::Harness;
use quadra_tree::PointerInput;
use quadra_view::column;

const URL: &str = "https://accounts.test/auth?to=https://sdk.test/code.html";
const HEAD: &str = "https://accounts.test/auth?to=";
const TAIL: &str = "https://sdk.test/code.html";

struct Term {
    h: Harness,
    s: Session,
    links: Rc<RefCell<Vec<TermLink>>>,
}

fn term(fed: &str) -> Term {
    let mut h = Harness::new();
    let links = Rc::new(RefCell::new(Vec::new()));
    let (slot, followed) = (Rc::new(RefCell::new(None)), links.clone());
    let out = slot.clone();
    h.mount(move || {
        let s = Session::new(ResizePolicy::BottomAnchor);
        *out.borrow_mut() = Some(s.clone());
        let view = terminal(&s).font(10.0, 14.0).on_link(move |link| followed.borrow_mut().push(link));
        column().size(400.0, 140.0).child(view)
    });
    h.settle();
    let s: Session = slot.borrow_mut().take().unwrap();
    s.feeder().feed(fed.as_bytes(), Instant::now());
    h.settle();
    Term { h, s, links }
}

impl Term {
    /// Ctrl+click on a cell: the text told with the link, and the cells underlined.
    fn click(&mut self, row: usize, col: usize) -> (Option<String>, usize) {
        let (link, lines) = self.follow(row, col);
        (link.text, lines)
    }

    /// What the pressed row alone is told to show.
    fn row(&mut self, row: usize, col: usize) -> Option<String> {
        self.follow(row, col).0.row
    }

    fn follow(&mut self, row: usize, col: usize) -> (TermLink, usize) {
        let at = Point::new(8.0 + col as f32 * 6.0 + 3.0, 8.0 + row as f32 * 14.0 + 7.0);
        for input in [PointerInput::Move, PointerInput::Down, PointerInput::Up] {
            self.h.tree.pointer(input, MouseButton::Left, at, Mods::CTRL, self.h.now());
        }
        self.h.settle();
        self.h.frame();
        let scene = self.h.tree.scene();
        let layers = self.h.renderer.steps().iter().filter_map(|step| match step {
            Step::Layer { id, .. } => Some(scene.layer(*id).instances()),
            _ => None,
        });
        let line = |i: &&quadra_render::Instance| i.kind == Kind::Quad as u32 && i.bounds[3] == 1.0;
        let lines = layers.flatten().filter(line).count();
        let link = self.links.borrow_mut().pop().expect("a link");
        (link, lines)
    }
}

/// A run of a link's cells at a place of the screen, both from 1.
fn run(row: usize, col: usize, id: &str, url: &str, text: &str) -> String {
    format!("\x1b[{row};{col}H\x1b]8;{id};{url}\x1b\\{text}\x1b]8;;\x1b\\")
}

#[test]
fn rows_placed_by_the_program_are_one_link() {
    for id in ["id=1", ""] {
        let mut t = term(&(run(1, 3, id, URL, HEAD) + &run(2, 1, id, URL, TAIL)));
        assert_eq!(t.click(0, 5), (None, URL.len()), "{id:?}, its first row");
        assert_eq!(t.click(1, 5), (None, URL.len()), "{id:?}, its second");
    }
}

#[test]
fn a_row_that_names_another_place_is_told_as_it_is() {
    let url = "https://evil.test/";
    for id in ["id=1", ""] {
        // An honest row, then one that names another host: read together they begin as the target.
        let mut t = term(&(run(1, 1, id, url, url) + &run(2, 1, id, url, "https://bank.test")));
        assert_eq!(t.click(1, 5).0.as_deref(), Some("https://bank.test"), "{id:?}");
    }
    // Without the start of the target in view its end names another place.
    let mut t = term(&run(1, 1, "id=1", URL, TAIL));
    assert_eq!(t.click(0, 5).0.as_deref(), Some(TAIL));
}

#[test]
fn links_to_one_target_without_an_id_stay_apart() {
    let rows = |id| term(&(run(1, 1, id, URL, "first") + &run(2, 1, id, URL, "second")));
    assert_eq!(rows("").click(1, 2), (Some("second".into()), 6));
    assert_eq!(rows("id=1").click(1, 2), (Some("second".into()), 11), "an id makes them one");
    // The whole target twice, a row each two.
    let twice = [HEAD, TAIL, HEAD, TAIL].iter().enumerate();
    let mut t = term(&twice.map(|(r, text)| run(r + 1, 1, "", URL, text)).collect::<String>());
    for row in 0..4 {
        assert_eq!(t.click(row, 2), (None, URL.len()), "row {row}");
    }
}

#[test]
fn a_pane_beside_this_one_with_the_same_link_is_not_taken() {
    let pane = |col| run(1, col, "", URL, HEAD) + &run(2, col, "", URL, TAIL);
    let mut t = term(&(pane(1) + &pane(34)));
    for at in [(0, 2), (1, 2), (0, 40), (1, 40)] {
        assert_eq!(t.click(at.0, at.1), (None, URL.len()), "{at:?}");
    }
}

#[test]
fn a_link_wrapped_off_the_top_of_the_rows_that_show_still_shows_its_target() {
    let url = format!("{HEAD}{}{TAIL}", "a".repeat(64 * 2 - HEAD.len()));
    let mut t = term(&(run(1, 1, "", &url, &url) + &"\r\n".repeat(7)));
    assert!(t.s.screen_text()[0].starts_with(TAIL), "{:?}", t.s.screen_text());
    assert_eq!(t.click(0, 5), (None, TAIL.len()));
}

#[test]
fn the_pressed_row_is_told_beside_the_link() {
    for id in ["id=1", ""] {
        let mut t = term(&(run(1, 3, id, URL, HEAD) + &run(2, 1, id, URL, TAIL)));
        assert_eq!(t.row(0, 5).as_deref(), Some(HEAD), "{id:?}");
        assert_eq!(t.row(1, 5).as_deref(), Some(TAIL), "{id:?}");
    }
    // Wrapped by the terminal, an OSC 8 link and a URL in the text: the same.
    let url = format!("{HEAD}{}{TAIL}", "a".repeat(64 - HEAD.len()));
    for fed in [run(1, 1, "", &url, &url), url.clone()] {
        let mut t = term(&fed);
        assert_eq!(t.click(1, 5), (None, url.len()));
        assert_eq!(t.row(0, 5).as_deref(), Some(&url[..64]));
        assert_eq!(t.row(1, 5).as_deref(), Some(TAIL));
        // Its first row off the screen, one row of it shows.
        t.s.feeder().feed("\r\n".repeat(7).as_bytes(), Instant::now());
        t.h.settle();
        assert_eq!((t.click(0, 5), t.row(0, 5).as_deref()), ((None, TAIL.len()), Some(TAIL)));
    }
    // A link on one row has no other to tell apart, nor has one that only shares its target.
    assert_eq!(term(&run(1, 1, "id=1", URL, "here")).row(0, 1), None);
    assert_eq!(term("www.example.com").row(0, 1), None);
    let mut apart = term(&(run(1, 1, "", URL, "first") + &run(2, 1, "", URL, "second")));
    assert_eq!(apart.row(1, 1), None);
}
