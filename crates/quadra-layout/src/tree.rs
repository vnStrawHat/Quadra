//! The layout tree: the layout part of every node, kept across frames (specs/06, "The engine").

use std::cell::RefCell;
use std::rc::Rc;

use quadra_prim::{Rect, Size};

use crate::cache::Answers;
use crate::flex_items::Scratch;
use crate::incremental::{RootSize, Stats};
use crate::style::{Length, Style};

/// A node of a [`LayoutTree`]. Using one after it was removed panics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LayoutId(u32);

impl LayoutId {
    /// A dense index, for tables kept beside the tree. It is reused after a removal.
    pub fn index(self) -> usize {
        self.0 as usize
    }

    pub(crate) fn from_index(index: usize) -> LayoutId {
        LayoutId(index as u32)
    }
}

pub(crate) const NOT_PENDING: u32 = u32::MAX;

#[derive(Clone)]
pub(crate) struct Node {
    pub style: Rc<Style>,
    pub children: Vec<LayoutId>,
    pub parent: Option<LayoutId>,
    /// Sized by the measurer, not by its children.
    pub leaf: bool,
    pub alive: bool,
    /// Border box, relative to the parent's border box.
    pub rect: Rect,
    /// Extent of the children, for scrolling.
    pub content: Size,
    pub answers: Answers,
    /// Index of its old answers in `LayoutTree::saved` while it waits for the next update.
    pub pending: u32,
    /// How it was last laid out as a root.
    pub root: Option<RootSize>,
}

/// A node whose rect a layout changed: what must be painted again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RectChange {
    pub id: LayoutId,
    /// Its place in its parent changed: everything under it moved with it.
    pub moved: bool,
    pub resized: bool,
}

/// The answers a changed node had given, kept until the next update asks it again.
#[derive(Clone)]
pub(crate) struct Saved {
    pub id: LayoutId,
    pub answers: Answers,
    /// A value its parent reads from its style changed: the parent runs whatever it answers.
    pub item_changed: bool,
}

#[derive(Clone, Default)]
pub struct LayoutTree {
    pub(crate) nodes: Vec<Node>,
    free: Vec<u32>,
    /// How many slots came free since `free` was last put in order.
    loose: usize,
    pub(crate) live: usize,
    pub(crate) saved: Vec<Option<Saved>>,
    pub(crate) scratch: Vec<Scratch>,
    pub(crate) depth: usize,
    pub(crate) stats: Stats,
    /// The nodes whose rect changed since the last `take_changes`.
    changes: Vec<RectChange>,
}

thread_local! {
    /// The styles made last, found by a few of their values: the rows of a list say the same
    /// ones over and over, as most nodes say the style that says nothing, and they share
    /// them. A style is replaced and never written to, so sharing one is not seen.
    static RECENT: RefCell<[Option<Rc<Style>>; 64]> = const { RefCell::new([const { None }; 64]) };
}

fn shared(style: Style) -> Rc<Style> {
    let px = |length| if let Length::Px(v) = length { v } else { -1.0 };
    let values = [style.grow, style.gap_row + style.gap_col, px(style.width), px(style.height)];
    let values = values.into_iter().chain([style.padding.left, style.padding.top, style.margin.left]);
    let key = values
        .fold(style.direction as u32, |key, v| (key.rotate_left(5) ^ v.to_bits()).wrapping_mul(0x9E37_79B9));
    RECENT.with_borrow_mut(|recent| match &mut recent[(key >> 26) as usize] {
        Some(known) if **known == style => known.clone(),
        slot => slot.insert(Rc::new(style)).clone(),
    })
}

impl LayoutTree {
    pub fn new() -> LayoutTree {
        LayoutTree::default()
    }

    /// Adds a container: its size comes from its style and its children.
    pub fn insert(&mut self, style: Style) -> LayoutId {
        self.add(style, false)
    }

    /// Adds a leaf: its content size comes from the measurer given to the layout calls.
    pub fn insert_leaf(&mut self, style: Style) -> LayoutId {
        self.add(style, true)
    }

    fn add(&mut self, style: Style, leaf: bool) -> LayoutId {
        let node = Node {
            style: shared(style),
            children: Vec::new(),
            parent: None,
            leaf,
            alive: true,
            rect: Rect::default(),
            content: Size::ZERO,
            answers: Answers::default(),
            pending: NOT_PENDING,
            root: None,
        };
        self.live += 1;
        // After many came free at once the lowest are taken first: the nodes made next are
        // then side by side in the order they are made, and a layout reads memory in order.
        if self.loose >= (self.free.len() / 8).max(256) {
            self.free.sort_unstable_by(|a, b| b.cmp(a));
            self.loose = 0;
        }
        if let Some(index) = self.free.pop() {
            self.nodes[index as usize] = node;
            return LayoutId(index);
        }
        self.nodes.push(node);
        LayoutId(self.nodes.len() as u32 - 1)
    }

    /// Removes a node and everything under it.
    pub fn remove(&mut self, id: LayoutId) {
        if let Some(parent) = self.node(id).parent {
            self.nodes[parent.index()].children.retain(|&c| c != id);
            self.mark(parent, false);
        }
        self.free_subtree(id);
    }

    /// Removes children of `parent`, each with everything under it, at once: the parent's
    /// list is gone through once, where removing them one by one searches it for each.
    pub fn remove_children(&mut self, parent: LayoutId, gone: &[LayoutId]) {
        for &id in gone {
            debug_assert_eq!(self.node(id).parent, Some(parent), "{id:?} is no child of {parent:?}");
            self.free_subtree(id);
        }
        let mut children = std::mem::take(&mut self.nodes[parent.index()].children);
        children.retain(|child| self.nodes[child.index()].alive);
        self.nodes[parent.index()].children = children;
        self.mark(parent, false);
    }

    fn free_subtree(&mut self, id: LayoutId) {
        let node = &mut self.nodes[id.index()];
        let children = std::mem::take(&mut node.children);
        node.alive = false;
        node.parent = None;
        if node.pending != NOT_PENDING {
            self.saved[node.pending as usize] = None;
            node.pending = NOT_PENDING;
        }
        self.free.push(id.0);
        self.loose += 1;
        self.live -= 1;
        for child in children {
            self.free_subtree(child);
        }
    }

    /// Sets the ordered children of `parent`. A child that had another parent leaves it.
    pub fn set_children(&mut self, parent: LayoutId, children: &[LayoutId]) {
        if self.node(parent).children != children {
            self.give_children(parent, children.to_vec());
        }
    }

    /// [`LayoutTree::set_children`] with a list the tree keeps as it is given.
    pub fn give_children(&mut self, parent: LayoutId, children: Vec<LayoutId>) {
        if self.node(parent).children == children {
            return;
        }
        // Every old child leaves, and those that stay are given the parent back below: no
        // search of the new list for each, which made a sort of n rows n * n comparisons.
        for child in std::mem::take(&mut self.nodes[parent.index()].children) {
            self.nodes[child.index()].parent = None;
        }
        for &child in &children {
            let was = self.node(child).parent;
            if let Some(other) = was
                && other != parent
            {
                self.nodes[other.index()].children.retain(|&c| c != child);
                self.mark(other, false);
            }
            self.nodes[child.index()].parent = Some(parent);
        }
        self.nodes[parent.index()].children = children;
        self.mark(parent, false);
    }

    /// Replaces a node's style. Nothing happens when it is equal.
    pub fn set_style(&mut self, id: LayoutId, style: Style) {
        let old = &self.node(id).style;
        if **old == style {
            return;
        }
        let item_changed = !old.same_as_item(&style);
        self.nodes[id.index()].style = shared(style);
        self.mark(id, item_changed);
    }

    /// Says that what a leaf measures changed (its text, its image).
    pub fn mark_dirty(&mut self, id: LayoutId) {
        self.node(id);
        self.mark(id, false);
    }

    /// Forgets a node's answers and keeps them for the next update to compare with.
    fn mark(&mut self, id: LayoutId, item_changed: bool) {
        let node = &mut self.nodes[id.index()];
        if node.pending != NOT_PENDING {
            if item_changed && let Some(saved) = &mut self.saved[node.pending as usize] {
                saved.item_changed = true;
            }
            return;
        }
        // Never asked: no answer above depends on it, unless its parent must now count it.
        if node.answers.is_empty() && !item_changed {
            return;
        }
        node.pending = self.saved.len() as u32;
        self.saved.push(Some(Saved { id, answers: node.answers, item_changed }));
        node.answers = Answers::default();
    }

    pub(crate) fn set_rect(&mut self, id: LayoutId, rect: Rect) {
        let old = std::mem::replace(&mut self.nodes[id.index()].rect, rect);
        let (moved, resized) = (old.origin() != rect.origin(), old.size() != rect.size());
        if moved || resized {
            self.changes.push(RectChange { id, moved, resized });
        }
    }

    /// Moves the rect changes logged since the last call into `out` (cleared first).
    pub fn take_changes(&mut self, out: &mut Vec<RectChange>) {
        out.clear();
        std::mem::swap(out, &mut self.changes);
    }

    pub(crate) fn node(&self, id: LayoutId) -> &Node {
        let node = &self.nodes[id.index()];
        assert!(node.alive, "a layout node was used after it was removed");
        node
    }

    pub fn style(&self, id: LayoutId) -> &Style {
        &self.node(id).style
    }

    pub fn children(&self, id: LayoutId) -> &[LayoutId] {
        &self.node(id).children
    }

    pub fn parent(&self, id: LayoutId) -> Option<LayoutId> {
        self.node(id).parent
    }

    /// The node's border box, relative to its parent's border box.
    pub fn rect(&self, id: LayoutId) -> Rect {
        self.node(id).rect
    }

    /// The extent of the node's children, for scrolling.
    pub fn content_size(&self, id: LayoutId) -> Size {
        self.node(id).content
    }

    /// The number of nodes in the tree.
    pub fn len(&self) -> usize {
        self.live
    }

    pub fn is_empty(&self) -> bool {
        self.live == 0
    }
}
