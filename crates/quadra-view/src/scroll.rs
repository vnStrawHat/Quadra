//! The scroll view: content of any size behind a viewport (specs/06, "Scrolling"), and the
//! strip, a row that scrolls sideways.

use quadra_layout::{Direction, Overflow};
use quadra_prim::{Point, Rect};
use quadra_reactive::{Signal, memo};
use quadra_tree::{NodeId, PointerEvent, PointerKind, Role, Tree};

use crate::div::{Div, div};
use crate::flow::Region;
use crate::scrollbar::{self, Scrolled};
use crate::view::{MountCx, View};

/// Shows `content` behind a viewport, scrolled down by `scroll_y` pixels (kept between zero
/// and the end). The content is a layer cut to the viewport, so scrolling paints nothing: it
/// changes one constant.
///
/// The viewport fills its container (see [`Region::container`]); give that a size or let it
/// grow.
/// What a scroll container does with the wheel: it scrolls as far as its content goes and
/// takes that off the event. What is left is for a scroll container around it; when nothing
/// is left the event stops.
pub(crate) fn wheel_scrolls(e: &mut PointerEvent, scroll_y: Signal<f32>, top: f32, end: f32) {
    let to = (top - e.delta.y).clamp(0.0, end);
    if to != top {
        scroll_y.set(to);
        e.delta.y -= top - to;
    }
    if e.delta.y == 0.0 {
        e.stop();
    }
}

/// What a scroll container does on one axis when asked to show the part `at` to
/// `at + long` of its own box: it scrolls as little as shows it, to the start of what is
/// longer than the viewport (`view` long), and says how far.
pub(crate) fn reveals(at: f32, long: f32, scroll: Signal<f32>, top: f32, end: f32, view: f32) -> f32 {
    let by = if at < 0.0 { at } else { (at + long - view).clamp(0.0, at) };
    let to = (top + by).clamp(0.0, end);
    scroll.set(to);
    to - top
}

pub fn scroll<V: View + 'static>(scroll_y: Signal<f32>, content: V) -> Region {
    let bind = move |viewport: NodeId, cx: &mut MountCx| {
        let scrolls = quadra_layout::Style {
            direction: Direction::Column,
            overflow_y: Overflow::Scroll,
            ..cx.tree.layout_style(viewport).clone()
        };
        cx.tree.set_layout_style(viewport, scrolls);
        // A reader is told it scrolls, unless the view says it is something else.
        cx.tree.update_semantics(viewport, |says| {
            if says.role == Role::None {
                says.role = Role::ScrollView;
            }
        });
        let content = content.mount(cx);
        says_moved(cx.tree, content);
        cx.tree.make_layer(content, true);
        cx.tree.cull_layer(content);
        let (outer, inner) = (cx.tree.size_signal(viewport), cx.tree.size_signal(content));
        let end = memo(move || (inner.get().height - outer.get().height).max(0.0));
        let top = memo(move || scroll_y.get().clamp(0.0, end.get()));
        cx.tree.on_pointer(viewport, PointerKind::Wheel, move |e| {
            wheel_scrolls(e, scroll_y, top.get(), end.get())
        });
        cx.tree.on_reveal(viewport, move |rect: Rect| {
            let height = outer.get_untracked().height;
            Point::new(0.0, reveals(rect.y, rect.height, scroll_y, top.get(), end.get(), height))
        });
        let thumb = scrollbar::attach(
            cx,
            viewport,
            Scrolled { scroll: scroll_y, top, end, view: outer, sideways: false },
        );
        cx.tree.set_children(viewport, &[content, thumb]);
        let writer = cx.handle.clone();
        cx.handle.bind(move || {
            let y = top.get();
            writer.with(move |tree| tree.set_layer_offset(content, Point::new(0.0, -y)));
        });
    };
    Region::new(div().grow(1.0), bind)
}

/// Shows a row of things behind a viewport, scrolled sideways by `scroll_x` pixels (kept
/// between zero and the end): a strip of tabs. The wheel scrolls it, turned either way, and
/// it has no scrollbar. The content is as wide as the strip at least. What is brought into
/// view in it (a tab that takes the focus) is scrolled to sideways.
pub fn scroll_strip<V: View + 'static>(scroll_x: Signal<f32>, content: V) -> Region {
    strip(scroll_x, content, true)
}

/// A box that scrolls sideways in a page that scrolls: a block of code, a wide table. It is
/// a strip that leaves the plain wheel to the page, takes the wheel turned sideways and the
/// wheel with Shift, and has a scrollbar along its bottom.
pub fn scroll_x<V: View + 'static>(scroll_x: Signal<f32>, content: V) -> Region {
    strip(scroll_x, content, false)
}

fn strip<V: View + 'static>(scroll_x: Signal<f32>, content: V, plain_wheel: bool) -> Region {
    let bind = move |viewport: NodeId, cx: &mut MountCx| {
        let scrolls = quadra_layout::Style {
            direction: Direction::Row,
            overflow_x: Overflow::Scroll,
            ..cx.tree.layout_style(viewport).clone()
        };
        cx.tree.set_layout_style(viewport, scrolls);
        let content = content.mount(cx);
        let fills = quadra_layout::Style { grow: 1.0, shrink: 0.0, ..cx.tree.layout_style(content).clone() };
        cx.tree.set_layout_style(content, fills);
        says_moved(cx.tree, content);
        cx.tree.make_layer(content, true);
        let (outer, inner) = (cx.tree.size_signal(viewport), cx.tree.size_signal(content));
        let end = memo(move || (inner.get().width - outer.get().width).max(0.0));
        let left = memo(move || scroll_x.get().clamp(0.0, end.get()));
        cx.tree.on_reveal(viewport, move |rect: Rect| {
            let width = outer.get_untracked().width;
            Point::new(reveals(rect.x, rect.width, scroll_x, left.get(), end.get(), width), 0.0)
        });
        cx.tree.on_pointer(viewport, PointerKind::Wheel, move |e| {
            // The wheel turned sideways, or the plain wheel: one of the two says how far.
            let plain = plain_wheel || e.mods.contains(quadra_platform::Mods::SHIFT);
            let turned = if e.delta.x != 0.0 || !plain { e.delta.x } else { e.delta.y };
            let (from, to) = (left.get(), (left.get() - turned).clamp(0.0, end.get()));
            if to != from {
                scroll_x.set(to);
                e.stop();
            }
        });
        let mut children = vec![content];
        if !plain_wheel {
            let bar = Scrolled { scroll: scroll_x, top: left, end, view: outer, sideways: true };
            children.push(scrollbar::attach(cx, viewport, bar));
        }
        cx.tree.set_children(viewport, &children);
        let writer = cx.handle.clone();
        cx.handle.bind(move || {
            let x = left.get();
            writer.with(move |tree| tree.set_layer_offset(content, Point::new(-x, 0.0)));
        });
    };
    Region::new(div().grow(1.0), bind)
}

/// A bar down the right edge of `node`, whose owner moves its content by hand: `scroll` pixels
/// from the top of content that goes `end` pixels past the node. The thumb is the node's last
/// child; it shows and is dragged as a scroll container's, and a drag writes `scroll`.
pub fn bar_by_hand(cx: &mut MountCx, node: NodeId, scroll: Signal<f32>, end: Signal<f32>) {
    let view = cx.tree.size_signal(node);
    let end = memo(move || end.get().max(0.0));
    let top = memo(move || scroll.get().clamp(0.0, end.get()));
    let bar = scrollbar::attach(cx, node, Scrolled { scroll, top, end, view, sideways: false });
    let mut children = cx.tree.children(node).to_vec();
    children.push(bar);
    cx.tree.set_children(node, &children);
}

/// A box whose content its owner moves sideways by hand, `scroll` pixels, which goes
/// `end(width)` past a box so wide: a scrollbar along its bottom that shows and is dragged as
/// a scroll container's. A table with pinned columns has one.
pub fn sideways_bar(content: Div, scroll: Signal<f32>, end: impl Fn(f32) -> f32 + 'static) -> Region {
    Region::new(content, move |viewport, cx| {
        let view = cx.tree.size_signal(viewport);
        let end = memo(move || end(view.get().width).max(0.0));
        let top = memo(move || scroll.get().clamp(0.0, end.get()));
        let bar = scrollbar::attach(cx, viewport, Scrolled { scroll, top, end, view, sideways: true });
        let mut children = cx.tree.children(viewport).to_vec();
        children.push(bar);
        cx.tree.set_children(viewport, &children);
    })
}

/// What moves as one (a scroll's content, a keyed list's row) is a node for a listener
/// (specs/12, "A place is given from the node around"), unless it says itself what it is:
/// its move then tells the place of one node.
pub(crate) fn says_moved(tree: &mut Tree, content: NodeId) {
    if tree.meaning(content).role == Role::None {
        tree.update_semantics(content, |says| says.role = Role::Moved);
    }
}
