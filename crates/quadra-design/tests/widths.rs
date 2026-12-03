//! A width is the most a control is (specs/design/layout.md, "Widths"): in a column narrower
//! than it a control is as wide as the column.

use std::rc::Rc;

use quadra_design::{dark, input, slider};
use quadra_reactive::signal;
use quadra_testing::Harness;
use quadra_tree::{PointerInput, Role};
use quadra_view::{View, column};

fn mount<V: View>(build: impl FnOnce() -> V) -> Harness {
    let mut h = Harness::new();
    h.tree.set_theme(Rc::new(dark().theme()));
    h.mount(build);
    h.frame();
    h
}

fn settle(h: &mut Harness) {
    h.frame();
    while h.frame_if_needed().is_some() {}
}

#[test]
fn a_field_gives_way_to_its_column_down_to_80() {
    for (column_px, wide) in [(400.0, 320.0), (262.0, 262.0), (40.0, 80.0)] {
        let mut h = mount(move || {
            column().width(column_px).child(input(signal(String::new())).width(320.0).test_id("it"))
        });
        // The frame is around the text: 8 px and a hairline each side.
        let it = h.get_by_test_id("it").node();
        let frame = h.tree.parent(it).unwrap();
        assert_eq!(h.tree.window_rect(frame).width, wide, "in {column_px}");
    }
}

#[test]
fn a_slider_in_a_column_narrower_than_it_is_as_wide_as_the_column_and_keeps_its_scale() {
    // specs/design/layout.md, "Widths": a width is the most a control is.
    let volume = signal(0.0f32);
    let mut h = mount(move || {
        let narrow = column().width(120.0);
        narrow.child(slider(volume).range(0.0, 100.0, 5.0).width(260.0).label("Volume"))
    });
    let face = h.get_by_role(Role::Slider, "Volume").node();
    let at = h.tree.window_rect(face);
    assert_eq!(at.width, 120.0);
    // The track is 8 px in from each end of the face as it is: its middle is 50, its end 100.
    h.pointer(PointerInput::Down, at.x + 60.0, at.y + 10.0);
    h.pointer(PointerInput::Up, at.x + 60.0, at.y + 10.0);
    assert_eq!(volume.get_untracked(), 50.0);
    h.pointer(PointerInput::Down, at.x + 112.0, at.y + 10.0);
    h.pointer(PointerInput::Up, at.x + 112.0, at.y + 10.0);
    assert_eq!(volume.get_untracked(), 100.0);
    settle(&mut h);
    let lane = *h.tree.children(face).last().unwrap();
    let knob = h.tree.window_rect(h.tree.children(lane)[0]);
    assert_eq!(knob.x + 6.0, at.x + 112.0);
}
