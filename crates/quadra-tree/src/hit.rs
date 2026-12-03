//! Finding the node under a point (specs/09, "Hit testing"), over the tree as it was laid out.
//! Nothing is prepared per frame for it.

use quadra_layout::{Display, Overflow};
use quadra_prim::{Corners, Point, Rect, Size};

use crate::node::NodeId;
use crate::own::outside;
use crate::tree::Tree;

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
        let hit = node.children.iter().rev().find_map(|&child| self.hit(child, local, under));
        hit.or(inside.then_some(id))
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
