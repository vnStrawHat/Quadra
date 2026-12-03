//! What a listener to the tree's semantics is sent (specs/12): everything the first time, then
//! the nodes that changed, were moved or are new to it.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use quadra_a11y::{SemanticNode, TreeUpdate};

use crate::node::NodeId;
use crate::semantics::semantic_id;
use crate::tree::Tree;

/// What the tree keeps of whoever listens to its semantics.
#[derive(Default)]
pub(crate) struct Listening {
    pub(crate) on: bool,
    /// Nothing was sent yet: the first update is the whole tree.
    pub(crate) sent: bool,
    /// Nodes that changed in a way a listener can tell,
    pub(crate) changed: Vec<NodeId>,
    /// and those of them that are elsewhere in the window, with all they hold.
    pub(crate) moved: Vec<NodeId>,
    focus: Option<u64>,
    /// How many updates were made, and for each node what it was in the last it had a part in.
    update: u64,
    marks: Vec<u64>,
    /// The nodes the listener holds, each with its children.
    held: HashMap<u64, Vec<u64>>,
}

/// What a node is in an update: it changed, it moved, the change of another is said by
/// describing it, it was described.
const CHANGED: u64 = 1;
const MOVED: u64 = 2;
const TOP: u64 = 4;
const DONE: u64 = 8;

/// What the walk of an update goes by to leave out what the listener holds as it is.
pub(crate) struct Walk<'a> {
    held: &'a HashMap<u64, Vec<u64>>,
    marks: RefCell<Vec<u64>>,
    update: u64,
}

impl Walk<'_> {
    fn is(&self, id: NodeId, what: u64) -> bool {
        let mark = self.marks.borrow()[id.index as usize];
        mark >> 4 == self.update && mark & what != 0
    }

    fn set(&self, id: NodeId, what: u64) {
        let mark = &mut self.marks.borrow_mut()[id.index as usize];
        if *mark >> 4 != self.update {
            *mark = self.update << 4;
        }
        *mark |= what;
    }

    /// Whether a node is elsewhere in the window in this update, with all it holds.
    pub(crate) fn moved(&self, id: NodeId) -> bool {
        self.is(id, MOVED)
    }

    /// Whether a node is not described: this update did already, or the listener holds it as
    /// it is. It does not when the node changed, when it lies under something that moved,
    /// or when the walk is collecting a name (`named`): a text the listener holds as a node
    /// may be part of that name now.
    pub(crate) fn leaves_out(&self, id: NodeId, moved: bool, named: bool) -> bool {
        let as_it_is = || !named && !moved && !self.is(id, CHANGED);
        self.is(id, DONE) || (as_it_is() && self.held.contains_key(&semantic_id(id)))
    }

    pub(crate) fn described(&self, id: NodeId) {
        self.set(id, DONE);
    }
}

/// The nodes of an update as a listener that was sent them holds them.
fn held(nodes: &[SemanticNode]) -> impl Iterator<Item = (u64, Vec<u64>)> + '_ {
    nodes.iter().map(|node| (node.id, node.children.clone()))
}

impl Tree {
    /// Assistive technology started listening, or stopped. Nothing is built for it before the
    /// first, and nothing after the second.
    pub fn listen(&mut self, on: bool) {
        self.listening = Listening { on, ..Listening::default() };
    }

    /// What a listener has not heard yet: everything the first time, then the parts that
    /// changed, or `None`. Call it after a frame.
    pub fn take_semantic_update(&mut self) -> Option<TreeUpdate> {
        if !self.listening.on {
            return None;
        }
        let focus = self.semantic_focus();
        if !std::mem::replace(&mut self.listening.sent, true) {
            let tree = self.semantic_tree();
            (self.listening.focus, self.listening.held) = (focus, held(&tree.nodes).collect());
            return Some(tree);
        }
        let (changed, moved) =
            (std::mem::take(&mut self.listening.changed), std::mem::take(&mut self.listening.moved));
        let mut known = std::mem::take(&mut self.listening.held);
        let mut marks = std::mem::take(&mut self.listening.marks);
        marks.resize(self.nodes.len(), 0);
        self.listening.update += 1;
        let walk = Walk { held: &known, marks: RefCell::new(marks), update: self.listening.update };
        let alive = |list: Vec<NodeId>| list.into_iter().filter(|&id| self.is_alive(id));
        alive(moved).for_each(|id| walk.set(id, MOVED));
        // A change is said by describing the semantic node it is in: the top of a walk.
        let mut tops = Vec::new();
        for id in alive(changed) {
            if walk.is(id, CHANGED) {
                continue; // noted twice
            }
            walk.set(id, CHANGED);
            // What is not displayed, or is under something that is not, is in nobody's list
            // of children: nothing of it is sent.
            if let Some(top) = self.semantic_around(id, true).filter(|&top| !walk.is(top, TOP)) {
                walk.set(top, TOP);
                tops.push(top);
            }
        }
        // ponytail: the walk under a top enters every box that means nothing to get to the
        // nodes under it, which it then leaves out: some 30 ns a box, 1 ms for the 30,000 of
        // a long table under one top. The semantic nodes a box holds, kept per box, if that
        // shows.
        let mut nodes: Vec<SemanticNode> = Vec::new();
        for top in tops {
            // The top itself is described, though the listener holds it; unless a walk from
            // a top above did already, where it was new or had moved.
            walk.set(top, CHANGED);
            let mut around = std::iter::successors(self.above(top), |&at| self.above(at));
            let moved = around.any(|at| walk.moved(at));
            self.describe(top, None, &mut Vec::new(), &mut nodes, (Some(&walk), moved));
        }
        self.listening.marks = walk.marks.into_inner();
        // What a node that is sent held and holds no more, and no node that is sent took, the
        // listener forgets with all under it: when it comes back it is new to it.
        let taken: HashSet<u64> = nodes.iter().flat_map(|node| node.children.iter().copied()).collect();
        let mut gone: Vec<u64> =
            nodes.iter().filter_map(|node| known.get(&node.id)).flatten().copied().collect();
        while let Some(id) = gone.pop() {
            if !taken.contains(&id)
                && let Some(was) = known.remove(&id)
            {
                gone.extend(was);
            }
        }
        known.extend(held(&nodes));
        self.listening.held = known;
        if nodes.is_empty() && focus == self.listening.focus {
            return None;
        }
        self.listening.focus = focus;
        Some(TreeUpdate { nodes, root: self.root.map_or(0, semantic_id), focus, scale: Some(self.scale) })
    }
}
