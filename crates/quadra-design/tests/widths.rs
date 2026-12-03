//! A width is the most a control is (specs/design/layout.md, "Widths"): in a column narrower
//! than it a control is as wide as the column.

use std::rc::Rc;

use quadra_design::{SettingsGroup, SettingsPage, dark, input, settings, settings_group, slider};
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

#[test]
fn a_settings_row_puts_its_control_under_its_words_where_it_cannot_hold_both() {
    // specs/13, `settings(current)`: both layouts, the cards' rows and the rules'.
    for cards in [true, false] {
        // The rules' page is beside a column of 226.
        let beside = if cards { 0.0 } else { 226.0 };
        for (wide, wraps) in [(560.0, false), (300.0, true), (150.0, true)] {
            let mut h = mount(move || {
                let group = SettingsGroup::new("Sound").row(
                    "Volume",
                    "How loud it is.",
                    slider(signal(0.0)).width(200.0),
                );
                let whole = column().width(wide + beside).height(400.0);
                match cards {
                    true => whole.child(settings_group(group)),
                    false => whole.child(settings(signal(0)).page(SettingsPage::new("General").group(group))),
                }
            });
            let row = h.get_by_role(Role::Group, "Volume").node();
            let title = h.query(|n| n.semantics.role == Role::Text && n.semantics.name == "Volume")[0];
            let control = h.get_by_role(Role::Slider, "Volume").node();
            let (row, title, control) =
                (h.tree.window_rect(row), h.tree.window_rect(title), h.tree.window_rect(control));
            let said = format!("cards {cards}, {wide}: {control:?} by {title:?} in {row:?}");
            assert_eq!(control.y >= title.bottom(), wraps, "{said}");
            assert!(control.right() <= row.right() + 0.5 && control.x >= row.x, "{said}");
            assert!(title.right() <= row.right() + 0.5, "{said}");
            if wraps {
                assert_eq!(control.x, title.x, "{said}");
            } else {
                assert!(control.x >= title.x + 160.0 && control.width == 200.0, "{said}");
            }
        }
    }
}
