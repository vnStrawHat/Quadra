//! The hit test in a layer that is painted for a band (specs/09, "Hit testing"): a row is
//! found where it shows at every scroll, with a frame since the scroll or without one, and
//! what reaches out of a row is found too.

mod common;

use common::Window;
use quadra_layout::{Direction, Overflow};
use quadra_prim::Point;
use quadra_tree::NodeId;

const ROW: f32 = 20.0;

/// A viewport of 200 x 100 at the window's corner scrolling `count` rows of 180 x 20; the
/// second row holds a bar of 195 x 6, wider than it. Returns the rows, the bar and the content.
fn list(count: usize) -> (Window, Vec<NodeId>, NodeId, NodeId) {
    let mut w = Window::new();
    let rows: Vec<_> = (0..count).map(|i| w.block(180.0, ROW, 0x300000 + i as u32)).collect();
    let mut wide = common::block_style(195.0, 6.0, 0x00ff00);
    wide.layout.shrink = 0.0; // it keeps its width past the row's
    let bar = w.tree.insert(wide);
    w.tree.set_children(rows[1], &[bar]);
    let content = w.column(&rows);
    w.tree.make_layer(content, true);
    w.tree.cull_layer(content);
    let viewport = w.block(200.0, 100.0, 0x101010);
    let scrolls = quadra_layout::Style {
        direction: Direction::Column,
        overflow_y: Overflow::Scroll,
        ..w.tree.layout_style(viewport).clone()
    };
    w.tree.set_layout_style(viewport, scrolls);
    w.tree.set_children(viewport, &[content]);
    let root = w.column(&[viewport]);
    w.tree.set_root(root);
    w.frame();
    (w, rows, bar, content)
}

#[test]
fn a_row_is_hit_where_it_shows_at_every_scroll() {
    let (mut w, rows, _, content) = list(2000);
    // Steps inside the band, jumps of many screens, the end, and back to the start.
    for scrolled in [0.0, 15.0, 90.0, 110.0, 310.0, 20_000.0, 20_050.0, 39_900.0, 600.0, 0.0] {
        w.tree.set_layer_offset(content, Point::new(0.0, -scrolled));
        // Before the frame that paints the new part, and after it.
        for framed in [false, true] {
            if framed {
                w.frame();
            }
            for y in [0.5, 19.5, 20.5, 55.0, 99.5] {
                let row = ((y + scrolled) / ROW) as usize;
                // Past the second row's bar, which is 6 high.
                let x = 100.0;
                let on_bar = row == 1 && (y + scrolled) < ROW + 6.0;
                if !on_bar {
                    assert_eq!(
                        w.tree.hit_test(Point::new(x, y)),
                        Some(rows[row]),
                        "at {y}, scrolled {scrolled}"
                    );
                }
            }
            // Below the viewport nothing of the list is hit.
            assert_eq!(w.tree.hit_test(Point::new(100.0, 105.0)), w.tree.root());
        }
    }
}

#[test]
fn what_reaches_out_of_its_row_is_hit_beside_the_row() {
    let (mut w, rows, bar, content) = list(2000);
    // The rows are 180 wide: at 190 only the bar is there, and under it the content.
    assert_eq!(w.tree.hit_test(Point::new(190.0, 22.0)), Some(bar));
    assert_eq!(w.tree.hit_test(Point::new(190.0, 30.0)), Some(content));
    assert_eq!(w.tree.hit_test(Point::new(100.0, 22.0)), Some(bar));
    assert_eq!(w.tree.hit_test(Point::new(100.0, 30.0)), Some(rows[1]));
    // Scrolled by half a row it is still there, half a row up.
    w.tree.set_layer_offset(content, Point::new(0.0, -10.0));
    assert_eq!(w.tree.hit_test(Point::new(190.0, 12.0)), Some(bar));
    w.frame();
    assert_eq!(w.tree.hit_test(Point::new(190.0, 12.0)), Some(bar));
}

#[test]
fn rows_put_in_another_order_are_hit_where_they_show() {
    let (mut w, mut rows, _, content) = list(2000);
    let at = Point::new(100.0, 50.0);
    assert_eq!(w.tree.hit_test(at), Some(rows[2]));
    rows.reverse();
    w.tree.set_children(content, &rows);
    // Until the layout every row is where it was: the third of before, now the third from
    // the end. After it the third is there.
    assert_eq!(w.tree.hit_test(at), Some(rows[1997]));
    w.frame();
    assert_eq!(w.tree.hit_test(at), Some(rows[2]));
}

#[test]
fn a_row_that_becomes_a_layer_is_hit_where_the_layer_is() {
    let (mut w, rows, _, _) = list(2000);
    let at = Point::new(100.0, 50.0);
    assert_eq!(w.tree.hit_test(at), Some(rows[2]));
    // A row far from the band, lifted over the third: a layer is not where its rect is.
    w.tree.make_layer(rows[900], false);
    w.tree.set_layer_offset(rows[900], Point::new(0.0, -898.0 * ROW));
    assert_eq!(w.tree.hit_test(at), Some(rows[900]));
    w.frame();
    assert_eq!(w.tree.hit_test(at), Some(rows[900]));
    w.tree.remove_layer(rows[900]);
    assert_eq!(w.tree.hit_test(at), Some(rows[2]));
}
