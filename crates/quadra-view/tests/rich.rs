//! Rich text (specs/05, "Rules"): spans of one paragraph, their colours and their links. On
//! the fake backend a character is 0.6 of its size wide: 6 px at size 10, on lines of 14.

use std::rc::Rc;

use quadra_platform::{Cursor, Mods, MouseButton};
use quadra_prim::{Color, Point, Rect, Size};
use quadra_reactive::{Signal, signal};
use quadra_render::Quad;
use quadra_testing::Harness;
use quadra_text::TextStyle;
use quadra_tree::{InlineBox, MeasureCx, NodeId, PaintCx, PointerInput, Theme, Token};
use quadra_view::{column, inline, rich_text, span};

const BLUE: Color = Color::rgb(0x0000FF);
const RED: Color = Color::rgb(0xFF0000);

/// "ab cdef gh" in a box of a width: "cd" twice as large and in the theme's colour, "gh" a
/// link in it.
fn mounted(width: f32) -> (Harness, NodeId, Signal<String>) {
    let clicked = signal(String::new());
    let mut h = Harness::new();
    h.tree.set_theme(Rc::new(Theme::new(vec![BLUE])));
    h.mount(move || {
        let large = span("cd").size(20.0).color(Token(0));
        let words = rich_text([span("ab "), large, span("ef "), span("gh").link("there").color(Token(0))]);
        let words = words.on_link(move |target| clicked.set(target.to_string()));
        column().width(width).text_size(10.0).line_height(1.4).child(words)
    });
    h.frame();
    let words = h.tree.children(h.tree.root().unwrap())[0];
    (h, words, clicked)
}

/// How many of the instances painted are of a colour.
fn count(h: &Harness, color: Color) -> usize {
    let layer = h.tree.scene().layer(h.tree.scene().roots()[0]);
    layer.instances().iter().filter(|instance| instance.color == color.to_array()).count()
}

#[test]
fn spans_are_one_paragraph_in_their_own_sizes_and_colours() {
    let (mut h, words, _) = mounted(100.0);
    // One line: 3 and 2 and 3 characters of 6 px, two of 12; it is named by all of it. The
    // line is as high as the larger run's would be: twice 14.
    assert_eq!(h.tree.rect(words).size(), Size::new(100.0, 28.0));
    assert!(h.has_text("ab cdef gh"));
    // Two large letters, two of the link and the line under it are in the theme's colour;
    // the four others are in the text's.
    assert_eq!((count(&h, BLUE), count(&h, Color::BLACK)), (5, 4));

    // Another theme: the text is painted again in its colours, and nothing is laid out.
    h.tree.set_theme(Rc::new(Theme::new(vec![RED])));
    let (stats, _) = h.frame();
    assert_eq!((count(&h, RED), count(&h, BLUE), stats.nodes_laid_out), (5, 0, 0));

    // 50 px: "cdef" is one word, though of two spans, and goes to a line of its own, which
    // alone is higher.
    let (h, words, _) = mounted(50.0);
    assert_eq!(h.tree.rect(words).height, 14.0 + 28.0 + 14.0);
}

#[test]
fn a_link_takes_the_pointer_and_its_click() {
    let (mut h, _, clicked) = mounted(100.0);
    // "gh" starts 60 px in. The pointer is a hand over it, and over nothing else.
    h.pointer(PointerInput::Move, 5.0, 7.0);
    h.frame();
    assert_eq!(h.tree.cursor(), Cursor::default());
    h.pointer(PointerInput::Move, 65.0, 7.0);
    h.frame();
    assert_eq!(h.tree.cursor(), Cursor::Pointer);
    h.click(5.0, 7.0);
    assert_eq!(clicked.get_untracked(), "");
    h.click(65.0, 7.0);
    assert_eq!(clicked.get_untracked(), "there");
    h.pointer(PointerInput::Move, 80.0, 7.0); // past the link, on the same line
    h.frame();
    assert_eq!(h.tree.cursor(), Cursor::default());

    // Wrapped, the link is on the third line.
    let (mut h, _, clicked) = mounted(50.0);
    h.click(5.0, 7.0);
    assert_eq!(clicked.get_untracked(), "");
    h.click(5.0, 49.0);
    assert_eq!(clicked.get_untracked(), "there");
}

#[test]
fn the_fill_of_a_span_is_behind_it_on_every_line_it_is_on() {
    const FILL: Color = Color::rgb(0x00FF00);
    let fills = |width: f32| {
        let mut h = Harness::new();
        h.tree.set_theme(Rc::new(Theme::new(vec![FILL])));
        h.mount(move || {
            let words = rich_text([span("ab "), span("cd ef").background(Token(0)), span(" gh")]);
            column().width(width).text_size(10.0).line_height(1.4).child(words)
        });
        h.frame();
        let layer = h.tree.scene().layer(h.tree.scene().roots()[0]);
        let filled = layer.instances().iter().filter(|instance| instance.color == FILL.to_array());
        filled.map(|instance| instance.bounds).collect::<Vec<_>>()
    };
    // On one line: five characters of 6 px from the fourth, as high as the line.
    assert_eq!(fills(100.0), [[18.0, 0.0, 30.0, 14.0]]);
    // "ab cd " and "ef gh": the fill is on both lines, the space the line broke at with it.
    assert_eq!(fills(40.0), [[18.0, 0.0, 18.0, 14.0], [0.0, 14.0, 12.0, 14.0]]);
}

#[test]
fn a_struck_span_has_a_line_through_it_and_links_can_wait_for_ctrl() {
    let clicked = signal(String::new());
    let mut h = Harness::new();
    h.tree.set_theme(Rc::new(Theme::new(vec![BLUE])));
    h.mount(move || {
        let words = rich_text([span("ab ").strike().color(Token(0)), span("gh").link("there")]).ctrl_links();
        let words = words.on_link(move |target| clicked.set(target.to_string()));
        column().width(100.0).text_size(10.0).line_height(1.4).child(words)
    });
    h.frame();
    // The line through "ab " is one pixel high, as wide as the span, in its colour.
    let layer = h.tree.scene().layer(h.tree.scene().roots()[0]);
    let lines = layer.instances().iter().filter(|i| i.color == BLUE.to_array() && i.bounds[3] == 1.0);
    assert_eq!(lines.map(|i| (i.bounds[0], i.bounds[2])).collect::<Vec<_>>(), [(0.0, 18.0)]);

    // A plain click on the link is no click on a link, and the pointer is no hand over it.
    h.click(20.0, 7.0);
    h.frame();
    assert_eq!((clicked.get_untracked(), h.tree.cursor()), (String::new(), Cursor::default()));
    for input in [PointerInput::Move, PointerInput::Down, PointerInput::Up] {
        h.tree.pointer(input, MouseButton::Left, Point::new(20.0, 7.0), Mods::CTRL, h.now());
    }
    h.frame();
    assert_eq!((clicked.get_untracked().as_str(), h.tree.cursor()), ("there", Cursor::Pointer));
}

#[test]
fn an_underlined_span_has_a_line_under_it_lower_than_one_through_it() {
    let mut h = Harness::new();
    h.tree.set_theme(Rc::new(Theme::new(vec![BLUE])));
    h.mount(|| {
        let words = rich_text([span("ab ").strike().color(Token(0)), span("cd").underline().color(Token(0))]);
        column().width(100.0).text_size(10.0).line_height(1.4).child(words)
    });
    h.frame();
    let layer = h.tree.scene().layer(h.tree.scene().roots()[0]);
    let lines = layer.instances().iter().filter(|i| i.color == BLUE.to_array() && i.bounds[3] == 1.0);
    let lines: Vec<_> = lines.map(|i| (i.bounds[0], i.bounds[1], i.bounds[2])).collect();
    // Through "ab ", under "cd": as wide as each, the second lower.
    assert_eq!(lines.iter().map(|l| (l.0, l.2)).collect::<Vec<_>>(), [(0.0, 18.0), (18.0, 12.0)]);
    assert!(lines[1].1 > lines[0].1);
}

/// A box of a line: twice the size of its span wide, a quad from its baseline up.
struct Mark;

impl InlineBox for Mark {
    fn measure(&mut self, _: &mut MeasureCx, style: &TextStyle) -> (f32, f32, f32) {
        (style.size * 2.0, style.size, 0.0)
    }

    fn paint(&mut self, cx: &mut PaintCx, origin: Point, color: Color) {
        cx.quad(Quad {
            bounds: Rect::new(origin.x, origin.y - 4.0, 20.0, 4.0),
            background: color,
            ..Quad::default()
        });
    }

    fn says(&self) -> &str {
        "mark"
    }
}

#[test]
fn what_is_no_text_is_in_the_line_on_its_baseline_and_said_in_its_place() {
    let mut h = Harness::new();
    h.mount(|| {
        let words = rich_text([span("ab "), inline(Mark).color(RED), span(", cd")]);
        column().width(80.0).text_size(10.0).line_height(1.4).child(words)
    });
    h.frame();
    // To a reader the box is what it says it is, where it is.
    assert!(h.has_text("ab mark, cd"));
    // One line of 3 characters, a box of 20 px, 4 characters: the box is painted from the
    // end of "ab " to 20 px on, its bottom on the baseline (10 px under the top of the line
    // on the fake backend), in the colour of its span.
    let words = h.tree.children(h.tree.root().unwrap())[0];
    assert_eq!(h.tree.rect(words).size(), Size::new(80.0, 14.0));
    let layer = h.tree.scene().layer(h.tree.scene().roots()[0]);
    let red: Vec<_> =
        layer.instances().iter().filter(|i| i.color == RED.to_array()).map(|i| i.bounds).collect();
    assert_eq!(red.len(), 1);
    let [x, y, width, height] = red[0];
    assert_eq!((x, width, height), (18.0, 20.0, 4.0));
    let letters = layer.instances().iter().filter(|i| i.color != RED.to_array());
    let stand = letters.map(|i| i.bounds[1] + i.bounds[3]).fold(0.0, f32::max);
    assert_eq!(stand, y + height, "the box stands where the letters do");
}

/// A box higher than the line it is on: 30 px over the baseline and 6 under it.
struct Tall;

impl InlineBox for Tall {
    fn measure(&mut self, _: &mut MeasureCx, _: &TextStyle) -> (f32, f32, f32) {
        (10.0, 30.0, 6.0)
    }

    fn paint(&mut self, cx: &mut PaintCx, origin: Point, color: Color) {
        let bounds = Rect::new(origin.x, origin.y - 30.0, 10.0, 36.0);
        cx.quad(Quad { bounds, background: color, ..Quad::default() });
    }

    fn says(&self) -> &str {
        "tall"
    }
}

#[test]
fn a_box_higher_than_its_line_makes_that_line_higher() {
    let mut h = Harness::new();
    h.mount(|| {
        let words = rich_text([span("ab "), inline(Tall).color(RED), span("\ncd")]);
        column().width(80.0).text_size(10.0).line_height(1.4).child(words)
    });
    h.frame();
    // Its line is 30 over the baseline and 6 under it; the next is the 14 px of the text.
    let words = h.tree.children(h.tree.root().unwrap())[0];
    assert_eq!(h.tree.rect(words).size(), Size::new(80.0, 50.0));
    let layer = h.tree.scene().layer(h.tree.scene().roots()[0]);
    let red: Vec<_> =
        layer.instances().iter().filter(|i| i.color == RED.to_array()).map(|i| i.bounds).collect();
    assert_eq!(red, [[18.0, 0.0, 10.0, 36.0]]);
    // The letters of the first line stand on its lower baseline, those of the second under it.
    let letters: Vec<_> =
        layer.instances().iter().filter(|i| i.color != RED.to_array()).map(|i| i.bounds).collect();
    let feet: Vec<f32> = letters.iter().map(|b| b[1] + b[3]).collect();
    assert!(feet.contains(&30.0) && feet.contains(&46.0), "{feet:?}");
}
