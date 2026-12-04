//! The semantic side of the tree (specs/12): what its nodes mean to a user, as a tree of its
//! own in which nodes that mean nothing are skipped. Assistive technology reads it through a
//! bridge, tests find and drive controls through it, and both act through semantic actions.

use quadra_a11y::{Role, SemanticAction, SemanticNode, Semantics, TreeUpdate};
use quadra_layout::Display;
use quadra_platform::{Mods, MouseButton};
use quadra_prim::Point;
use quadra_reactive::batch;

use crate::input::{Handler, PointerEvent, PointerKind};
use crate::listen::Walk;
use crate::node::NodeId;
use crate::tree::Tree;

pub(crate) fn semantic_id(id: NodeId) -> u64 {
    (id.generation as u64) << 32 | id.index as u64
}

impl Tree {
    /// Says what a node is to a user: its role, its name, its states.
    pub fn set_semantics(&mut self, id: NodeId, semantics: Semantics) {
        self.update_semantics(id, |says| *says = semantics);
    }

    /// Changes what a node says of itself.
    pub fn update_semantics(&mut self, id: NodeId, f: impl FnOnce(&mut Semantics)) {
        if let Some(node) = self.get_mut(id) {
            let says = node.semantics.get_or_insert_default();
            let role = says.role;
            f(says);
            // A node that starts or stops meaning something changes what its parent holds.
            // What a node held when it stops is placed from another node's corner then
            // (under one that starts, the walk finds that out: the node is new to it).
            let (was, is) = (role, says.role);
            let around = node.parent.filter(|_| was != is);
            let stops = was != Role::None && is == Role::None && self.listening.on;
            let under = if stops { self.nodes[id.index as usize].children.clone() } else { Vec::new() };
            self.semantics_changed(id);
            around.into_iter().for_each(|around| self.semantics_changed(around));
            under.into_iter().for_each(|child| self.semantics_moved(child));
        }
    }

    /// Notes that a listener would hear of a change at a node: its meaning, its text, its
    /// children, its place. Nothing is noted while nobody listens.
    pub(crate) fn semantics_changed(&mut self, id: NodeId) {
        if self.listening.on && self.listening.sent {
            self.listening.changed.push(id);
        }
    }

    /// Notes that a node is elsewhere in the window, with all it holds: a rect that a layout
    /// changed, a layer that scrolled.
    pub(crate) fn semantics_moved(&mut self, id: NodeId) {
        if self.listening.on && self.listening.sent {
            self.listening.changed.push(id);
            self.listening.moved.push(id);
        }
    }

    /// What a node says of itself: what was set on it, completed by its widget (a text names
    /// itself by its text, an input gives its value). The root is the window.
    pub fn meaning(&self, id: NodeId) -> Semantics {
        let node = &self.nodes[id.index as usize];
        let mut says = node.semantics.as_deref().cloned().unwrap_or_default();
        if let Some(widget) = &node.widget {
            widget.semantics(&mut says);
        }
        if says.role == Role::None && self.root == Some(id) {
            says.role = Role::Window;
        }
        says
    }

    /// Adds the semantic nodes of a subtree to `out`, and those that belong to the node
    /// around it to `held`. A text inside a node that is named by its content adds its text
    /// to `named` instead of a node. With `walk`, for an update, a node the listener holds
    /// as it is belongs to `held` and is not described again (specs/12); `moved` says the
    /// walk is under a box that moved and has not come to a node yet, whose place is not
    /// as it was. With `from`, the corner of the node around, bounds are given from it, as a
    /// listener is sent them; without, in the window.
    pub(crate) fn describe(
        &self,
        id: NodeId,
        mut named: Option<&mut String>,
        held: &mut Vec<u64>,
        out: &mut Vec<SemanticNode>,
        (walk, moved, from): (Option<&Walk>, bool, Option<Point>),
    ) {
        if self.hidden(id) {
            return;
        }
        let moved = moved || walk.is_some_and(|walk| walk.moved(id));
        let (node, how) = (&self.nodes[id.index as usize], (walk, moved, from));
        if self.plain(id) {
            for &child in &node.children {
                self.describe(child, named.as_deref_mut(), held, out, how);
            }
            return;
        }
        if let Some(walk) = walk
            && walk.leaves_out(id, moved, named.is_some())
        {
            return held.push(semantic_id(id));
        }
        let mut says = self.meaning(id);
        if says.role == Role::Text
            && let Some(named) = named.as_deref_mut()
        {
            named.push_str(&says.name);
            named.push(' ');
            return;
        }
        // What a scroll moves is no node inside a node that its texts name.
        if says.role == Role::None || (says.role == Role::Moved && named.is_some()) {
            for &child in &node.children {
                self.describe(child, named.as_deref_mut(), held, out, how);
            }
            return;
        }
        let named_by_content = says.name.is_empty() && says.role.named_by_content();
        let (mut content, mut children) = (String::new(), Vec::new());
        // What it holds is placed from its corner: wherever it moved, that is as it was.
        // Under a node that is new to the listener nothing is: it was placed from another.
        let place = self.window_rect(id);
        let new = !node.children.is_empty() && walk.is_some_and(|walk| !walk.holds(id));
        let below = (walk, new, from.map(|_| place.origin()));
        // Under the window; the preview of a drag is not there for a reader.
        let above = self.overlays().filter(|&over| self.root == Some(id) && !self.is_drag_preview(over));
        for child in node.children.iter().copied().chain(above) {
            let named = if named_by_content { Some(&mut content) } else { None };
            self.describe(child, named, &mut children, out, below);
        }
        if named_by_content {
            says.name = content.trim_end().to_string();
        }
        self.resolve_relations(&mut says.relations);
        let focused = self.focus == Some(id) && self.active;
        let bounds = from.map_or(place, |from| place.translate(-from.x, -from.y));
        let focusable = node.focusable;
        held.push(semantic_id(id));
        walk.into_iter().for_each(|walk| walk.described(id));
        out.push(SemanticNode { id: semantic_id(id), semantics: says, bounds, focused, focusable, children });
    }

    /// Whether a node, and so what is under it, is left out: not displayed, or inert. The
    /// window never is: a listener always has that much.
    pub(crate) fn hidden(&self, id: NodeId) -> bool {
        let node = &self.nodes[id.index as usize];
        let out = self.layout.style(node.layout).display == Display::None
            || node.state.contains(crate::State::INERT);
        self.root != Some(id) && out
    }

    /// Whether a node is one of the semantic tree, and not skipped or part of a name.
    pub(crate) fn means(&self, id: NodeId) -> bool {
        let says = if self.plain(id) { Semantics::default() } else { self.meaning(id) };
        let part = matches!(says.role, Role::Text | Role::Moved) && self.names_its_parent(id);
        says.role != Role::None && !part
    }

    /// What a node is under: its parent, and the window for an overlay.
    pub(crate) fn above(&self, id: NodeId) -> Option<NodeId> {
        let parent = self.nodes[id.index as usize].parent;
        parent.or_else(|| self.root.filter(|_| self.overlays().any(|overlay| overlay == id)))
    }

    /// The node of the semantic tree a node is, or is part of: itself, or the nearest around
    /// it. `None` for a node that is in no window. Something not displayed on the way means
    /// `None` too when `shown`; otherwise the nearest above it: where the focus is said to be.
    pub(crate) fn semantic_around(&self, id: NodeId, shown: bool) -> Option<NodeId> {
        let (mut top, mut at) = (None, id);
        loop {
            if self.hidden(at) {
                if shown {
                    return None;
                }
                top = None;
            } else if top.is_none() && self.means(at) {
                top = Some(at);
            }
            let Some(up) = self.above(at) else { break };
            at = up;
        }
        top.filter(|_| self.root == Some(at))
    }

    /// The node of the semantic tree that has the focus, while the window does.
    pub(crate) fn semantic_focus(&self) -> Option<u64> {
        let focus = self.focus.filter(|&id| self.active && self.is_alive(id))?;
        let mut at = self.semantic_around(focus, false)?;
        // What only says where things are does not have the focus: the node around it has.
        while self.meaning(at).role == Role::Moved
            && let Some(up) = self.above(at).and_then(|up| self.semantic_around(up, false))
        {
            at = up;
        }
        Some(semantic_id(at))
    }

    /// The whole semantic tree as tests get it: every node's bounds in the window.
    pub fn semantic_tree(&self) -> TreeUpdate {
        self.whole(None)
    }

    /// The whole semantic tree; with `from`, the window's corner, as the first update of a
    /// listener: each node's bounds from the node that holds it.
    pub(crate) fn whole(&self, from: Option<Point>) -> TreeUpdate {
        let mut nodes = Vec::new();
        let Some(root) = self.root else { return TreeUpdate::default() };
        self.describe(root, None, &mut Vec::new(), &mut nodes, (None, false, from));
        TreeUpdate { nodes, root: semantic_id(root), focus: self.semantic_focus(), scale: Some(self.scale) }
    }

    /// The node of a semantic id, if it is still there.
    pub fn node_of(&self, id: u64) -> Option<NodeId> {
        let node = NodeId { index: id as u32, generation: (id >> 32) as u32 };
        self.is_alive(node).then_some(node)
    }

    /// Whether a text is part of the name of the semantic node around it.
    fn names_its_parent(&self, text: NodeId) -> bool {
        let around = std::iter::successors(self.above(text), |&at| self.above(at));
        let passed = |role: Role| matches!(role, Role::None | Role::Moved);
        // A box without a widget has the role it was given: one that is passed is not asked.
        let skipped = |at: &NodeId| {
            let node = &self.nodes[at.index as usize];
            let own = node.semantics.as_deref().map_or(Role::None, |says| says.role);
            node.widget.is_none() && self.root != Some(*at) && passed(own)
        };
        let says =
            around.filter(|at| !skipped(at)).map(|at| self.meaning(at)).find(|says| !passed(says.role));
        says.is_some_and(|says| says.name.is_empty() && says.role.named_by_content())
    }

    /// Runs `f` for the semantic actions a node is asked to do, other than a click and the
    /// focus, which every node knows. `f` says whether it did what was asked.
    pub fn on_semantic(&mut self, id: NodeId, f: impl FnMut(&SemanticAction) -> bool + 'static) {
        self.add_handler(id, Handler::Semantic(Box::new(f)));
    }

    /// Does what assistive technology, or a test, asks of a node. A click runs the click
    /// handlers on the node's path, without the pointer: the node may be covered or out of
    /// view. Returns whether anything was done.
    pub fn act(&mut self, id: NodeId, action: &SemanticAction) -> bool {
        if !self.is_alive(id) {
            return false;
        }
        batch(|| match action {
            SemanticAction::Focus => {
                self.focus(id);
                self.focus == Some(id)
            }
            SemanticAction::Click => {
                self.focus_on_press(&self.path(id));
                let at = self.window_rect(id).center();
                let click = PointerEvent {
                    kind: PointerKind::Click,
                    button: MouseButton::Left,
                    at,
                    local: at,
                    size: quadra_prim::Size::ZERO,
                    mods: Mods::NONE,
                    clicks: 1,
                    delta: quadra_prim::Point::ZERO,
                    target: id,
                    node: id,
                    stopped: false,
                    captured: None,
                };
                self.send(click);
                true
            }
            SemanticAction::ScrollIntoView => {
                self.scroll_into_view(id);
                true
            }
            other => {
                let mut done = false;
                for handler in &mut self.nodes[id.index as usize].handlers {
                    if let Handler::Semantic(run) = handler {
                        done |= run(other);
                    }
                }
                // What nothing registered for is a click, when a click is what makes the
                // node what was asked: a closed one open, an open one closed, a box toggled.
                let says = self.meaning(id);
                let click = match other {
                    SemanticAction::Toggle => says.checked.is_some(),
                    SemanticAction::Expand => says.expanded == Some(false),
                    SemanticAction::Collapse => says.expanded == Some(true),
                    _ => false,
                };
                done || (click && self.act(id, &SemanticAction::Click))
            }
        })
    }
}
