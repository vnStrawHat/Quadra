//! Nothing new leaves its box (specs/12, "Other test kinds"; issue #50): every page of the
//! gallery is laid out in a window of its size and of half its width, with text at 1, 1.5 and
//! 2, with no OS and the fixed face, and each thing is held against the box of what holds it.
//! What is outside today is counted in `room.txt`, a page a line; a count that changes fails,
//! with what is outside. `QUADRA_ROOM=write` records the counts again, after a look at them.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::Duration;

use quadra::{Overflow, Position};
use quadra_app::{App, SystemText, TextSize};
use quadra_design::dark;
use quadra_gallery::{Gallery, PAGES};
use quadra_platform::{HeadlessPlatform, Platform, WindowOptions};
use quadra_prim::{Rect, Size};
use quadra_render::NullRenderer;
use quadra_text::FakeBackend;
use quadra_tree::{NodeId, Tree};

/// The size of text and the width of the window a page is laid out at, in the order of the
/// counts of a line of `room.txt`.
const SETTINGS: [(f32, f32); 6] =
    [(1.0, 1200.0), (1.0, 600.0), (1.5, 1200.0), (1.5, 600.0), (2.0, 1200.0), (2.0, 600.0)];
const RECORD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/room.txt");

/// What is not inside the box of what holds it, where that neither clips nor scrolls that
/// way and lays the thing out itself: what it is and says, its box, and the box around it.
fn outside(tree: &Tree, id: NodeId, found: &mut Vec<String>) {
    let style = tree.layout_style(id);
    let clips = (style.overflow_x != Overflow::Visible, style.overflow_y != Overflow::Visible);
    let around = tree.window_rect(id);
    for &child in tree.children(id) {
        let rect = tree.window_rect(child);
        let laid = tree.layout_style(child).position == Position::Relative;
        let wide = !clips.0 && (rect.x < around.x - 0.5 || rect.right() > around.right() + 0.5);
        let high = !clips.1 && (rect.y < around.y - 0.5 || rect.bottom() > around.bottom() + 0.5);
        if laid && rect.width > 0.0 && rect.height > 0.0 && around.width > 0.0 && (wide || high) {
            let says = tree.meaning(child);
            let words: String = says.value.unwrap_or(says.name).chars().take(40).collect();
            let size = |r: Rect| format!("{:.0} x {:.0} at {:.0}, {:.0}", r.width, r.height, r.x, r.y);
            found.push(format!("{:?} {words:?} {} in {}", says.role, size(rect), size(around)));
        }
        outside(tree, child, found);
    }
}

/// What is outside its box on each page at one setting.
fn pages(text: f32, width: f32) -> Vec<Vec<String>> {
    let platform = HeadlessPlatform::new();
    let app = App::with(Rc::new(platform.clone()), NullRenderer::new(), Box::new(FakeBackend::new()));
    let app = quadra_design::install(app, &dark()).expect("the kit installs");
    let size = TextSize { text, system: SystemText::None, ..Default::default() };
    let mut app = app.keymap(quadra_gallery::keymap()).text_size(size);
    let shown: Rc<Cell<Option<Gallery>>> = Rc::default();
    let tell = shown.clone();
    let window = app
        .open_window(WindowOptions::new("room").size(width, 800.0), move || {
            let gallery = Gallery::new("start", true);
            tell.set(Some(gallery));
            gallery.view()
        })
        .expect("a window");
    platform.resize(window, Size::new(width, 800.0), 1.0);
    let gallery = shown.get().expect("the gallery");
    let mut all = Vec::new();
    for page in PAGES {
        gallery.page.set(page.id);
        // The page is built and laid out, and what moves has moved for a moment.
        for _ in 0..4 {
            quadra_async::wait_idle(Duration::from_secs(10));
            platform.waker().wake();
            platform.step(&mut app);
            platform.advance(Duration::from_millis(75), &mut app);
        }
        let (tree, mut found) = (app.tree(window).expect("its tree"), Vec::new());
        outside(tree, tree.root().expect("a root"), &mut found);
        all.push(found);
    }
    all
}

#[test]
fn nothing_new_leaves_its_box_on_a_page_of_the_gallery() {
    let found: Vec<Vec<Vec<String>>> = SETTINGS.iter().map(|&(text, width)| pages(text, width)).collect();
    let count = |page: usize| -> [usize; 6] { std::array::from_fn(|at| found[at][page].len()) };
    if std::env::var("QUADRA_ROOM").is_ok_and(|it| it == "write") {
        let mut lines =
            String::from("# page: what is outside its box at text 1, 1.5 and 2, each in 1200 and in 600\n");
        for (page, info) in PAGES.iter().enumerate().filter(|(page, _)| count(*page) != [0; 6]) {
            let counts: Vec<String> = count(page).iter().map(usize::to_string).collect();
            lines += &format!("{} {}\n", info.id, counts.join(" "));
        }
        return std::fs::write(RECORD, lines).expect("room.txt is written");
    }
    let record = include_str!("room.txt");
    let known: BTreeMap<&str, Vec<usize>> = record
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| {
            let mut parts = line.split(' ');
            (parts.next().unwrap(), parts.map(|n| n.parse().expect("a count")).collect())
        })
        .collect();
    let mut said = String::new();
    for (page, info) in PAGES.iter().enumerate() {
        let (now, was) = (count(page), known.get(info.id).cloned().unwrap_or(vec![0; 6]));
        for (at, (text, width)) in SETTINGS.iter().enumerate().filter(|(at, _)| now[*at] != was[*at]) {
            said +=
                &format!("\n{} at text {text} in {width}: {} outside, {} known", info.id, now[at], was[at]);
            for it in found[at][page].iter().take(if now[at] > was[at] { 8 } else { 0 }) {
                said += &format!("\n    {it}");
            }
        }
    }
    assert!(said.is_empty(), "{said}\n(QUADRA_ROOM=write records the counts, once what is new is meant)");
}
