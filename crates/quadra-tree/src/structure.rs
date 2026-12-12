//! Changing the tree's structure: children, removal, the scope a node owns (specs/04,
//! "Mounting and removing").

use quadra_reactive::Scope;

use crate::node::{NodeId, flag};
use crate::tree::Tree;

/// The slots of the nodes: those free to be taken, and those of nodes that were removed and
/// still hold their widgets and lists (`Tree::bury`).
#[derive(Default)]
pub(crate) struct Slots {
    pub free: Vec<u32>,
    /// Removed and not buried: the tops of what was removed; what is under one is found
    /// through it.
    // ponytail: no slot is taken again before it is buried, so a loop that removes and
    // makes nodes without ever giving its timer a turn grows `nodes`. If that is ever seen:
    // bury some in `Tree::add` when `free` is empty.
    dead: Vec<u32>,
    /// How many nodes that is, those under the tops counted.
    pub waiting: usize,
    /// How many slots came free since `free` was last put in order.
    loose: usize,
}

impl Slots {
    /// A free slot. After many came free at once the lowest are taken first: the nodes made
    /// next are then side by side in the order they are made, whatever order the ones before
    /// them left in, and a pass that walks them reads memory in order.
    pub fn take(&mut self) -> Option<u32> {
        take_low(&mut self.free, &mut self.loose)
    }
}

/// The last of `free`, which is put in falling order first when `loose` of its slots came
/// free since it last was: an eighth of them at least, so that the sorting is a few steps a
/// slot freed, and a few that come and go every frame sort nothing.
pub(crate) fn take_low(free: &mut Vec<u32>, loose: &mut usize) -> Option<u32> {
    if *loose >= (free.len() / 8).max(256) {
        free.sort_unstable_by(|a, b| b.cmp(a));
        *loose = 0;
    }
    free.pop()
}

impl Tree {
    /// Sets the ordered children of `parent`. A child that had another parent leaves it.
    pub fn set_children(&mut self, parent: NodeId, children: &[NodeId]) {
        if self.node(parent).children != children {
            self.give_children(parent, children.to_vec());
        }
    }

    /// [`Tree::set_children`] with a list the tree keeps as it is given, where setting them
    /// copies it: what mounts a box has made the list for this alone.
    pub fn give_children(&mut self, parent: NodeId, children: Vec<NodeId>) {
        if self.node(parent).children == children {
            return;
        }
        let old = std::mem::take(&mut self.nodes[parent.index as usize].children);
        // By index, which nodes stay: a look each, where a search of the new list each made
        // a sort of n rows n * n comparisons. A first list has none to look for.
        if !old.is_empty() {
            let mut stays = vec![false; self.nodes.len()];
            children.iter().for_each(|c| stays[c.index as usize] = true);
            for child in old.into_iter().filter(|c| !stays[c.index as usize]) {
                if let Some(node) = self.get_mut(child) {
                    node.parent = None;
                    self.text_moved(child);
                }
            }
        }
        for &child in &children {
            let was = self.node(child).parent;
            if was == Some(parent) {
                continue;
            }
            if let Some(other) = was {
                self.nodes[other.index as usize].children.retain(|&c| c != child);
                self.mark(other, flag::RELIST);
                self.semantics_changed(other);
                self.text_moved(child);
            }
            // Elsewhere in the window, though its place in its parent may be the same.
            self.semantics_moved(child);
            // New here: what it is given of text values is what holds at this parent.
            self.text_epoch += 1;
            // In a new place: positions in a layer are absolute, so all of it is painted.
            self.nodes[child.index as usize].parent = Some(parent);
            if let Some(state) = self.nodes[child.index as usize].layer.as_mut() {
                state.marked = false; // its marker is not in this parent's list yet
            }
            self.mark(child, flag::PAINT | flag::SUBTREE);
            if !self.themes.is_empty() {
                self.theme_moved(child); // it may be under another theme now
            }
        }
        let layouts: Vec<_> = children.iter().map(|c| self.nodes[c.index as usize].layout).collect();
        self.nodes[parent.index as usize].children = children;
        self.layout.give_children(self.nodes[parent.index as usize].layout, layouts);
        self.relayout = true;
        self.mark(parent, flag::RELIST);
        self.semantics_changed(parent);
    }

    /// Removes a node and everything under it. Their scopes end: bindings, handlers and tasks
    /// they owned never run again. What the nodes held is dropped by [`Tree::bury`].
    pub fn remove(&mut self, id: NodeId) {
        let Some((parent, layout)) = self.get(id).map(|n| (n.parent, n.layout)) else { return };
        self.focus_leaves(id);
        if let Some(parent) = parent {
            self.nodes[parent.index as usize].children.retain(|&c| c != id);
            self.mark(parent, flag::RELIST);
            self.semantics_changed(parent);
        }
        self.layout.remove(layout);
        let mut scopes = Vec::new();
        self.forget(id, &mut scopes);
        // After the nodes are gone: a cleanup may use the tree's handle.
        scopes.into_iter().for_each(Scope::dispose);
    }

    /// Removes children of `parent` at once, as [`Tree::remove`] does each: the parent's
    /// list is gone through once, where removing them one by one searches it for each, and
    /// a list of n rows that loses most of them costs n * n. What is no child of it stays.
    pub fn remove_children(&mut self, parent: NodeId, gone: &[NodeId]) {
        let is_child = |id: &&NodeId| self.get(**id).is_some_and(|node| node.parent == Some(parent));
        let gone: Vec<NodeId> = gone.iter().filter(is_child).copied().collect();
        if gone.is_empty() {
            return;
        }
        // The focus leaves each for an ancestor while each still has its ancestors.
        gone.iter().for_each(|&id| self.focus_leaves(id));
        let layouts: Vec<_> = gone.iter().map(|id| self.nodes[id.index as usize].layout).collect();
        self.layout.remove_children(self.nodes[parent.index as usize].layout, &layouts);
        let mut scopes = Vec::new();
        gone.iter().for_each(|&id| self.forget(id, &mut scopes));
        let mut children = std::mem::take(&mut self.nodes[parent.index as usize].children);
        children.retain(|child| self.nodes[child.index as usize].alive);
        self.nodes[parent.index as usize].children = children;
        self.mark(parent, flag::RELIST);
        self.semantics_changed(parent);
        scopes.into_iter().for_each(Scope::dispose);
    }

    /// What removing a node does once it is in no list: it and what is under it are no
    /// more, and their scopes are the caller's to end.
    fn forget(&mut self, id: NodeId, scopes: &mut Vec<Scope>) {
        if self.root == Some(id) {
            self.root = None;
        }
        self.forget_overlay(id);
        self.relayout = true;
        self.repaint = true;
        self.kill(id, scopes);
        self.slots.dead.push(id.index);
        if !self.themes.is_empty() {
            // A theme of a node that is gone: nothing looks it up any more.
            let nodes = &self.nodes;
            self.themes.retain(|(own, _)| {
                nodes[own.index as usize].alive && nodes[own.index as usize].generation == own.generation
            });
        }
    }

    /// The node and what is under it are no more: no handle finds them, and their layers
    /// and scopes leave. What they hold stays where it is.
    fn kill(&mut self, id: NodeId, scopes: &mut Vec<Scope>) {
        let node = &mut self.nodes[id.index as usize];
        node.alive = false;
        node.generation = node.generation.wrapping_add(1);
        if let Some(state) = node.layer.take().filter(|s| s.id != self.root_layer) {
            self.scene.remove_layer(state.id);
        }
        scopes.extend(node.scope.take());
        self.slots.waiting += 1;
        for at in 0..self.nodes[id.index as usize].children.len() {
            self.kill(self.nodes[id.index as usize].children[at], scopes);
        }
    }

    /// Drops what removed nodes held (their widgets, handlers and lists) and gives their
    /// slots back, for up to `nodes` of them. True while some are left. Removing is then
    /// what leaving the tree costs, and giving the memory back is done when there is time:
    /// an app after the frame is shown, a slice a turn of its loop.
    pub fn bury(&mut self, nodes: usize) -> bool {
        for _ in 0..nodes {
            let Some(index) = self.slots.dead.pop() else { break };
            let node = &mut self.nodes[index as usize];
            (node.widget, node.handlers, node.semantics, node.text) = (None, Vec::new(), None, None);
            (node.focusable, node.focus_scope, node.key_context) = (false, false, None);
            (node.state, node.styled, node.fill) = (crate::State::NONE, None, None);
            self.slots.dead.extend(std::mem::take(&mut node.children).iter().map(|child| child.index));
            self.sizes.remove(&index);
            self.slots.free.push(index);
            self.slots.loose += 1;
            self.slots.waiting -= 1;
        }
        !self.slots.dead.is_empty()
    }

    /// How many removed nodes wait to be buried.
    pub fn unburied(&self) -> usize {
        self.slots.waiting
    }

    /// Gives a node the scope that ends with it.
    pub fn set_scope(&mut self, id: NodeId, scope: Scope) {
        self.get_mut(id).expect("a node was used after it was removed").scope = Some(scope);
    }
}
