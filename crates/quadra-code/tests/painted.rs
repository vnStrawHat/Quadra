//! The lines painted last are kept (specs/13, "Code"): what an editor shows after a letter is
//! typed is what an editor mounted with the text it then has shows, whatever it copied.

use quadra_code::{EditorWidget, editor};
use quadra_prim::Rect;
use quadra_render::{Instance, LayerId, Step};
use quadra_testing::Harness;
use quadra_tree::Role;
use quadra_view::column;

/// An editor of 400 x 140 px with the focus and its cursor at `head`.
fn mounted(text: &str, head: usize) -> (Harness, quadra_tree::NodeId) {
    let mut h = Harness::new();
    let text = text.to_string();
    h.mount(move || column().size(400.0, 140.0).child(editor(text).path("a.rs").font(10.0, 14.0)));
    h.frame();
    let id = h.query(|n| n.semantics.role == Role::TextInput)[0];
    h.tree.focus(id);
    h.tree.widget_mut::<EditorWidget>(id).unwrap().doc.set_cursor(head, head, false);
    h.tree.mark_paint(id);
    h.frame();
    (h, id)
}

/// Every instance the window draws, layer by layer; where a glyph's tile is in the atlas is
/// the order the glyphs came in, not what shows.
fn drawn(h: &Harness) -> Vec<Instance> {
    let (scene, mut steps) = (h.tree.scene(), Vec::new());
    scene.steps(Rect::new(0.0, 0.0, 800.0, 600.0), &mut steps);
    let layers: Vec<LayerId> = steps
        .iter()
        .filter_map(|step| if let Step::Layer { id, .. } = *step { Some(id) } else { None })
        .collect();
    let all = layers.iter().flat_map(|&id| scene.layer(id).instances().iter());
    all.map(|i| Instance { uv: [0.0; 4], ..*i }).collect()
}

#[test]
fn a_line_kept_and_copied_shows_what_a_line_painted_anew_shows() {
    let text: String = (0..40).map(|i| format!("let a{i} = \"x\"; // line {i}\n")).collect();
    let head = text.match_indices('\n').nth(2).unwrap().0 + 5;
    let (mut typed, _) = mounted(&text, head);
    typed.type_text("zz");
    typed.frame_if_needed();
    typed.type_text("/*");
    typed.frame_if_needed();
    let mut now = text.clone();
    now.insert_str(head, "zz/*");
    let (fresh, _) = mounted(&now, head + 4);
    assert_eq!(drawn(&typed), drawn(&fresh));
}
