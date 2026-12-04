//! Removing nodes (specs/04, "Mounting and removing"): they are gone at once, what they held
//! is dropped when they are buried, and many children of a node leave it at once.

mod common;

use common::{Window, block_style};

/// A widget that holds something, to see when it is dropped.
struct Holding(#[allow(dead_code)] std::rc::Rc<()>);

impl quadra_tree::Widget for Holding {}

#[test]
fn a_removed_node_is_gone_at_once_and_what_it_held_is_dropped_when_it_is_buried() {
    let mut w = Window::new();
    let (card, label) = (w.block(200.0, 60.0, 0x404040), w.text("hello"));
    let root = w.column(&[card]);
    w.tree.set_root(root);
    let held = std::rc::Rc::new(());
    let holder = w.tree.insert_widget(block_style(10.0, 10.0, 0), Box::new(Holding(held.clone())));
    w.tree.set_children(card, &[label, holder]);
    w.frame();
    let all = w.tree.len();
    w.tree.remove(card);
    // Gone for everything that asks, and a frame goes on without them.
    assert!(!w.tree.is_alive(card) && !w.tree.is_alive(label) && !w.tree.is_alive(holder));
    assert_eq!((w.tree.len(), w.tree.unburied()), (all - 3, 3));
    w.frame();
    assert_eq!(std::rc::Rc::strong_count(&held), 2, "the widget waits to be dropped");
    // A node made meanwhile is none of theirs: their slots are not taken yet.
    let other = w.block(10.0, 10.0, 0);
    assert_eq!(w.tree.len(), all - 2);
    assert!(w.tree.bury(1), "the top of what was removed; what it held is left");
    assert_eq!(w.tree.unburied(), 2);
    assert!(!w.tree.bury(usize::MAX));
    assert_eq!((w.tree.unburied(), std::rc::Rc::strong_count(&held)), (0, 1));
    assert!(w.tree.is_alive(other) && w.tree.len() == all - 2);
    // And their slots are taken again: as many nodes as before, in no more room.
    let again = [w.block(1.0, 1.0, 0), w.block(1.0, 1.0, 0), w.block(1.0, 1.0, 0)];
    assert!(again.iter().all(|&id| w.tree.is_alive(id)) && w.tree.len() == all + 1);
}

/// Many children removed at once are removed as each would be alone, and what is no child of
/// the node, or is gone already, is left as it is.
#[test]
fn children_removed_at_once_leave_as_each_would_alone() {
    let mut w = Window::new();
    let rows: Vec<_> = (0..6).map(|_| w.block(100.0, 10.0, 0x336699)).collect();
    let label = w.text("in a row");
    w.tree.set_children(rows[1], &[label]);
    let list = w.column(&rows[..5]);
    let (other, stays) = (w.column(&rows[5..]), w.block(100.0, 10.0, 0));
    let root = w.column(&[list, other, stays]);
    w.tree.set_root(root);
    w.frame();
    w.tree.remove(rows[4]);
    // Three of the list's, one of another node's, one that is gone, and the list's own parent.
    w.tree.remove_children(list, &[rows[3], rows[1], rows[5], rows[0], rows[4], root]);
    assert_eq!(w.tree.children(list), &[rows[2]]);
    assert!(w.tree.is_alive(rows[5]) && w.tree.is_alive(root) && w.tree.children(other) == [rows[5]]);
    assert!([rows[0], rows[1], rows[3], label].iter().all(|&id| !w.tree.is_alive(id)));
    w.frame();
    // The row that stays is the list's first now, and what follows the list moved up.
    assert_eq!((w.tree.window_rect(rows[2]).y, w.tree.window_rect(rows[5]).y), (0.0, 10.0));
    assert_eq!(w.tree.unburied(), 5);
}
