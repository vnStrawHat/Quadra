//! Finding the node under a point (specs/09, "Hit testing"), over the tree as it was laid out.
//! Nothing is prepared per frame for it; what it finds of long lines of children it keeps
//! until a layout.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;

use quadra_layout::{Display, Overflow};
use quadra_prim::{Corners, Point, Rect, Size};

use crate::node::NodeId;
use crate::own::outside;
use crate::tree::Tree;

/// From this many children on, those in a line are searched and not tried one by one.
const LONG: usize = 16;

/// By node index, whether a node's children are in a line down its box, as found since
/// the last layout (`Tree::in_line`).
pub(crate) type Lines = RefCell<HashMap<u32, bool, quadra_prim::FastBuild>>;

/// Where a walk is in its layer: the band the layer is painted for, if it culls, and the
/// layer-space origin of the node's parent.
#[derive(Clone, Copy)]
struct Place {
    band: Option<Rect>,
    origin: Point,
}

impl Tree {
    /// The deepest node at a point of the window: children are tried from the last painted to
    /// the first, then the node itself. It reads layout rects and layer offsets, so it agrees
    /// with what the last frame drew, scrolled content included.
    pub fn hit_test(&self, at: Point) -> Option<NodeId> {
        // What is on top is tried first: the overlays from the last opened, then the main
        // tree. The preview of a drag is not there for the pointer.
        let whole = Place { band: None, origin: Point::ZERO };
        let mut above = self.overlays().rev().filter(|&root| !self.is_drag_preview(root));
        let over = above.find_map(|root| self.hit(root, at, whole));
        over.or_else(|| self.root.and_then(|root| self.hit(root, at, whole)))
    }

    /// `at` is in the space of the node's parent.
    fn hit(&self, id: NodeId, at: Point, place: Place) -> Option<NodeId> {
        let node = &self.nodes[id.index as usize];
        let rect = self.layout.rect(node.layout);
        // A layer is a space of its own, from its border box, with the band of its paint.
        let place = match node.layer {
            Some(_) => Place { band: self.band_due(id), origin: Point::new(-rect.x, -rect.y) },
            None => place,
        };
        // What the paint leaves out cannot be hit: a node outside the band, with all it holds.
        let placed = rect.translate(place.origin.x, place.origin.y);
        if outside(place.band, placed) {
            return None;
        }
        let style = self.layout.style(node.layout);
        if style.display == Display::None || node.state.contains(crate::State::INERT) {
            return None;
        }
        let offset = node.layer.as_ref().map_or(Point::ZERO, |layer| layer.offset);
        let local = Point::new(at.x - rect.x - offset.x, at.y - rect.y - offset.y);
        let inside = local.x >= 0.0 && local.y >= 0.0 && local.x < rect.width && local.y < rect.height;
        // A rounded box is not hit past its corners, nor is what it cuts off.
        let inside = inside && within_corners(local, rect.size(), node.paint.radii);
        // What a node cuts off cannot be hit.
        let cuts = style.overflow_x != Overflow::Visible || style.overflow_y != Overflow::Visible;
        if cuts && !inside {
            return None;
        }
        let under = Place { band: place.band, origin: placed.origin() };
        let near = &node.children[self.near(id, under)];
        let hit = near.iter().rev().find_map(|&child| self.hit(child, local, under));
        hit.or(inside.then_some(id))
    }

    /// The children of `id` that a band can hold, `place` being theirs: all of them, or, of
    /// a long line of them, those from the first that ends below the band's top to the last
    /// that starts above its bottom, found by halving. The others are those `hit` turns
    /// away one by one, so a column of thousands of rows costs a hit its few dozen near
    /// what shows and not a look at each.
    fn near(&self, id: NodeId, place: Place) -> Range<usize> {
        let children = &self.nodes[id.index as usize].children;
        // While a layout is due the rects are those of another order of the children.
        let line = children.len() >= LONG && !self.relayout && self.in_line(id);
        let Some(band) = place.band.filter(|_| line) else { return 0..children.len() };
        let rect = |child: &NodeId| self.layout.rect(self.nodes[child.index as usize].layout);
        let (top, bottom) = (band.y - place.origin.y, band.bottom() - place.origin.y);
        let from = children.partition_point(|child| rect(child).bottom() <= top);
        let to = children.partition_point(|child| rect(child).y < bottom);
        from..to.max(from)
    }

    /// Whether the children of `id` are in a line down its box: each one's top and bottom
    /// at or below those of the one before, so that those a band holds are a run of them,
    /// and none a layer, which is placed by more than its rect. Looked at once a layout
    /// (`lay_out` forgets it, and so does a child that becomes a layer or stops being one).
    fn in_line(&self, id: NodeId) -> bool {
        let found = || {
            let child = |child: &NodeId| &self.nodes[child.index as usize];
            let children = &self.nodes[id.index as usize].children;
            let rects: Vec<Rect> = children.iter().map(|c| self.layout.rect(child(c).layout)).collect();
            children.iter().all(|c| child(c).layer.is_none())
                && rects.windows(2).all(|two| two[0].y <= two[1].y && two[0].bottom() <= two[1].bottom())
        };
        let known = self.input.lines.borrow().get(&id.index).copied();
        debug_assert!(known.is_none_or(|known| known == found()), "a line that was not forgotten");
        known.unwrap_or_else(|| {
            let line = found();
            self.input.lines.borrow_mut().insert(id.index, line);
            line
        })
    }
}

/// Whether a point inside a box of `size` is inside its rounded corners too.
fn within_corners(at: Point, size: Size, radii: Corners) -> bool {
    let corner = |radius: f32, cx: f32, cy: f32, x_out: bool, y_out: bool| {
        // Outside a corner's square the corner does not matter; inside it, the distance to
        // its centre does.
        let (dx, dy) = (at.x - cx, at.y - cy);
        let past = (if x_out { dx > 0.0 } else { dx < 0.0 }) && (if y_out { dy > 0.0 } else { dy < 0.0 });
        radius <= 0.0 || !past || dx * dx + dy * dy <= radius * radius
    };
    let (w, h) = (size.width, size.height);
    let r = |radius: f32| radius.min(w / 2.0).min(h / 2.0);
    let (tl, tr, br, bl) =
        (r(radii.top_left), r(radii.top_right), r(radii.bottom_right), r(radii.bottom_left));
    corner(tl, tl, tl, false, false)
        && corner(tr, w - tr, tr, true, false)
        && corner(br, w - br, h - br, true, true)
        && corner(bl, bl, h - bl, false, true)
}
