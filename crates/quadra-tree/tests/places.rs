//! Where a listener is told its nodes are (specs/12, "A place is given from the node
//! around"): a node that moves is told, and what it holds is not.

mod common;

use common::{Window, block_style};
use quadra_prim::{Point, Rect};
use quadra_tree::{Mirror, Role, SemanticNode};

fn sorted(mut nodes: Vec<SemanticNode>) -> Vec<SemanticNode> {
    nodes.sort_by_key(|n| n.id);
    nodes
}

/// A listener that was sent the whole tree of a window that has a frame.
fn listening(w: &mut Window) -> Mirror {
    w.frame();
    w.tree.set_active(true);
    w.tree.listen(true);
    let mut listener = Mirror::default();
    listener.apply(w.tree.take_semantic_update().unwrap()).unwrap();
    listener
}

#[test]
fn a_scroll_tells_a_listener_the_place_of_one_node() {
    let mut w = Window::new();
    let rows: Vec<_> = (0..20).map(|_| w.text("row")).collect();
    let content = w.column(&rows);
    let above = w.block(40.0, 10.0, 0x336699);
    let port = w.column(&[content]);
    let root = w.column(&[above, port]);
    w.tree.update_semantics(port, |says| says.role = Role::ScrollView);
    w.tree.update_semantics(content, |says| says.role = Role::Scrolled);
    w.tree.make_layer(content, true);
    w.tree.set_root(root);
    let mut listener = listening(&mut w);

    w.tree.set_layer_offset(content, Point::new(0.0, -30.0));
    w.frame();
    let update = w.tree.take_semantic_update().unwrap();
    // What scrolls, 30 px above the corner of the scroll that holds it; no row.
    let told: Vec<(Role, Rect)> = update.nodes.iter().map(|n| (n.semantics.role, n.bounds)).collect();
    assert_eq!(told, [(Role::Scrolled, Rect::new(0.0, -30.0, 800.0, 280.0))]);
    listener.apply(update).unwrap();
    // The listener adds the places up: every row is where it is in the window, 30 px up.
    let tree = sorted(w.tree.semantic_tree().nodes);
    assert_eq!(listener.nodes(), tree);
    let first = tree.iter().find(|n| n.semantics.role == Role::Text).unwrap();
    assert_eq!(first.bounds, Rect::new(0.0, -20.0, 800.0, 14.0));
}

#[test]
fn a_box_that_moves_tells_the_nodes_it_holds_without_what_they_hold() {
    let mut w = Window::new();
    let label = w.text("in");
    let group = w.column(&[label]);
    let plain = w.column(&[group]);
    let above = w.block(40.0, 10.0, 0x336699);
    let root = w.column(&[above, plain]);
    w.tree.update_semantics(group, |says| (says.role, says.name) = (Role::Group, "group".into()));
    w.tree.set_root(root);
    let mut listener = listening(&mut w);

    // The block grows: the plain box under it, which is no node, is 20 px further down.
    w.tree.set_layout_style(above, block_style(40.0, 30.0, 0).layout);
    w.frame();
    let update = w.tree.take_semantic_update().unwrap();
    let told: Vec<&str> = update.nodes.iter().map(|n| n.semantics.name.as_str()).collect();
    assert!(told.contains(&"group") && !told.contains(&"in"), "{told:?}");
    listener.apply(update).unwrap();
    assert_eq!(listener.nodes(), sorted(w.tree.semantic_tree().nodes));
}

#[test]
fn what_a_node_holds_is_told_again_when_the_node_stops_being_one() {
    let mut w = Window::new();
    let label = w.text("in");
    let inner = w.column(&[label]);
    let above = w.block(40.0, 10.0, 0x336699);
    let outer = w.column(&[above, inner]);
    let top = w.block(40.0, 10.0, 0x993366);
    let root = w.column(&[top, outer]);
    w.tree.update_semantics(inner, |says| says.role = Role::Group);
    w.tree.set_root(root);
    let mut listener = listening(&mut w);
    for role in [Role::None, Role::Group, Role::None] {
        // The text is placed from the group's corner, then from the window's.
        w.tree.update_semantics(inner, |says| says.role = role);
        w.frame();
        listener.apply(w.tree.take_semantic_update().unwrap()).unwrap();
        assert_eq!(listener.nodes(), sorted(w.tree.semantic_tree().nodes), "{role:?}");
    }
}

#[test]
fn what_scrolls_in_a_button_is_a_node_once_the_button_has_a_name() {
    let mut w = Window::new();
    let label = w.text("in");
    let leaf = w.column(&[label]);
    let scrolled = w.column(&[leaf]);
    let above = w.block(40.0, 10.0, 0x336699);
    let button = w.column(&[above, scrolled]);
    let root = w.column(&[button]);
    w.tree.update_semantics(leaf, |says| (says.role, says.name) = (Role::Group, "leaf".into()));
    w.tree.update_semantics(scrolled, |says| says.role = Role::Scrolled);
    w.tree.update_semantics(button, |says| says.role = Role::Button);
    w.tree.set_root(root);
    let mut listener = listening(&mut w);
    let scrolls = |nodes: &[SemanticNode]| nodes.iter().any(|n| n.semantics.role == Role::Scrolled);
    assert!(!scrolls(&listener.nodes()), "its texts name the button: it is no node");
    for name in ["Save", "", "Save"] {
        // Named, the button holds what scrolls as a node, and the group is placed from it.
        w.tree.update_semantics(button, |says| says.name = name.into());
        w.frame();
        listener.apply(w.tree.take_semantic_update().unwrap()).unwrap();
        assert_eq!(listener.nodes(), sorted(w.tree.semantic_tree().nodes), "{name:?}");
        assert_eq!(scrolls(&listener.nodes()), !name.is_empty());
    }
}
