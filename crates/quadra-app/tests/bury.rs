//! What a frame removed is dropped after the frame, on the turns of a timer (specs/10, "App
//! start-up"; specs/04, "Mounting and removing").

use std::rc::Rc;
use std::time::Duration;

use quadra_app::App;
use quadra_platform::{HeadlessPlatform, Platform, WindowOptions};
use quadra_reactive::signal;
use quadra_render::{NullRenderer, Renderer};
use quadra_text::FakeBackend;
use quadra_view::{column, each, text};

#[test]
fn what_a_frame_removed_is_dropped_on_a_timers_turns_after_it() {
    let platform = HeadlessPlatform::new();
    let mut app = App::with(Rc::new(platform.clone()), NullRenderer::new(), Box::new(FakeBackend::new()));
    let rows = signal((0..20_000u32).collect::<Vec<_>>());
    let view = move || column().child(each(move || rows.get(), |n| *n, |_| text("row")).container(column()));
    let window = app.open_window(WindowOptions::new("test").size(400.0, 300.0), view).unwrap();
    platform.step(&mut app);
    let before = app.tree(window).unwrap().len();

    rows.set(vec![7]);
    platform.waker().wake();
    platform.step(&mut app);
    let frames = app.renderer.stats().frames;
    let tree = app.tree(window).unwrap();
    // Out of the tree with the frame that shows it; what they held waits.
    assert_eq!((before - tree.len(), tree.unburied()), (19_999, 19_999));
    assert!(!platform.step(&mut app), "the loop has nothing to do until the timer's turn");

    // A turn drops for a slice and asks for the next; a frame is drawn for none of them.
    let mut turns = 0;
    while app.tree(window).unwrap().unburied() > 0 {
        platform.advance(Duration::from_millis(1), &mut app);
        turns += 1;
        assert!(turns < 10_000, "the timer stopped with nodes left");
    }
    assert_eq!((app.tree(window).unwrap().len(), app.renderer.stats().frames), (before - 19_999, frames));

    // The rows made again take the slots that were given back.
    rows.set((0..20_000u32).collect());
    platform.waker().wake();
    platform.step(&mut app);
    assert_eq!((app.tree(window).unwrap().len(), app.tree(window).unwrap().unburied()), (before, 0));
}
