//! The app as the platform's handler: events go to the windows' trees, frames to the passes
//! and the renderer, timers to what set them.

use std::any::Any;
use std::rc::Rc;
use std::time::{Duration, Instant};

use quadra_platform::{
    Dropped, DroppedFiles, DroppedText, HitRegion, PlatformEvent, PlatformHandler, PointerKind, TimerId,
    WindowId,
};
use quadra_prim::Point;
use quadra_reactive::batch;
use quadra_render::Renderer;
use quadra_tree::{PointerInput, WindowRequest};

use crate::App;
use crate::text_size::inward;

impl<R: Renderer> PlatformHandler for App<R> {
    fn event(&mut self, window: WindowId, event: PlatformEvent) {
        batch(|| match event {
            PlatformEvent::Resize { .. } => {
                if let Some(w) = self.windows.iter_mut().find(|w| w.window.id() == window) {
                    w.tree.set_maximized(w.window.is_maximized());
                    let size = crate::device_size(&*w.window);
                    w.tree.set_minimized(size.width == 0 || size.height == 0);
                    w.window.request_frame();
                }
            }
            PlatformEvent::CloseRequested => self.close_asked(window),
            PlatformEvent::Pointer { kind, button, at, mods } => {
                let input = match kind {
                    PointerKind::Move => PointerInput::Move,
                    PointerKind::Down => PointerInput::Down,
                    PointerKind::Up => PointerInput::Up,
                    PointerKind::Leave => PointerInput::Leave,
                };
                let now = self.platform.now();
                if let Some(w) = self.windows.iter_mut().find(|w| w.window.id() == window) {
                    let at = inward(&w.tree, at);
                    w.tree.pointer(input, button, at, mods, now);
                }
            }
            PlatformEvent::Wheel { delta, precise, at, mods } => {
                if let Some(w) = self.windows.iter_mut().find(|w| w.window.id() == window) {
                    // A precise delta is in pixels: as far as the content moves on the screen.
                    let (at, delta) =
                        (inward(&w.tree, at), if precise { inward(&w.tree, delta) } else { delta });
                    w.tree.wheel(delta, precise, at, mods);
                }
            }
            PlatformEvent::Key { key, code, mods, down, repeat } => {
                if let Some(w) = self.windows.iter_mut().find(|w| w.window.id() == window) {
                    w.tree.key(key, code, mods, down, repeat);
                }
            }
            PlatformEvent::Focus(active) => {
                if let Some(w) = self.windows.iter_mut().find(|w| w.window.id() == window) {
                    w.tree.set_active(active);
                }
            }
            PlatformEvent::Text(text) => {
                if let Some(w) = self.windows.iter_mut().find(|w| w.window.id() == window) {
                    w.tree.text(&text);
                }
            }
            PlatformEvent::Composition { text, caret, target } => {
                if let Some(w) = self.windows.iter_mut().find(|w| w.window.id() == window) {
                    w.tree.composition(&text, caret, target);
                }
            }
            PlatformEvent::SemanticsWanted => {
                if let Some(w) = self.windows.iter_mut().find(|w| w.window.id() == window) {
                    w.tree.listen(true);
                }
            }
            PlatformEvent::Appearance(appearance) => {
                if self.appearance.get_untracked() != appearance {
                    self.appearance.set(appearance);
                }
                if self.fonts.borrow_mut().text.backend().system_changed() {
                    self.paint_again(); // the way fonts are smoothed changed
                }
            }
            PlatformEvent::DragEnter { at, what } => {
                let payload: Rc<dyn Any> = match what {
                    Dropped::Files(paths) => Rc::new(DroppedFiles(paths)),
                    Dropped::Text(text) => Rc::new(DroppedText(text)),
                };
                if let Some(w) = self.windows.iter_mut().find(|w| w.window.id() == window) {
                    w.tree.os_drag_enter(payload, inward(&w.tree, at));
                }
            }
            PlatformEvent::DragOver { at } => {
                if let Some(w) = self.windows.iter_mut().find(|w| w.window.id() == window) {
                    w.tree.os_drag_over(inward(&w.tree, at));
                }
            }
            PlatformEvent::DragLeave => {
                if let Some(w) = self.windows.iter_mut().find(|w| w.window.id() == window) {
                    w.tree.os_drag_leave();
                }
            }
            PlatformEvent::Drop { at } => {
                if let Some(w) = self.windows.iter_mut().find(|w| w.window.id() == window) {
                    w.tree.os_drop(inward(&w.tree, at));
                }
            }
            PlatformEvent::Semantic { node, action } => {
                if let Some(w) = self.windows.iter_mut().find(|w| w.window.id() == window)
                    && let Some(node) = w.tree.node_of(node)
                {
                    w.tree.act(node, &action);
                }
            }
        });
        self.request_frames();
    }

    fn frame(&mut self, window: WindowId) {
        self.draw(window);
        // What the frame removed is dropped when the loop has nothing else: a timer's turn.
        let left = self.windows.iter().any(|w| w.tree.unburied() > 0);
        if left && self.burying.is_none() {
            self.burying = Some(self.platform.set_timer(Duration::ZERO, false));
        }
        self.request_frames();
    }

    fn timer(&mut self, id: TimerId) {
        if self.burying == Some(id) {
            // For a slice, and again at the timer's next turn: input comes first. Half a
            // refresh: with slices of 2 ms a search that takes 2,990 rows out cost the
            // processor 10 ms more for the turns themselves (docs/benchmarks.md).
            let until = Instant::now() + Duration::from_millis(8);
            let mut left = false;
            for w in &mut self.windows {
                while !left && w.tree.bury(256) {
                    left = Instant::now() >= until;
                }
            }
            self.burying = left.then(|| self.platform.set_timer(Duration::ZERO, false));
        }
        self.timers.fire(id);
        self.request_frames();
    }

    /// Another thread woke the loop: a task of this thread has what it waited for.
    fn wake(&mut self) {
        self.request_frames();
    }

    fn hit_test(&mut self, window: WindowId, at: Point) -> HitRegion {
        let w = self.windows.iter().find(|w| w.window.id() == window);
        w.map_or(HitRegion::Client, |w| w.tree.window_region_at(inward(&w.tree, at)))
    }
}

impl<R: Renderer> App<R> {
    /// After every entry point: the tasks that were woken run, then a window whose tree has
    /// something to do asks for a frame, and every window does when the renderer wants one.
    pub(crate) fn request_frames(&mut self) {
        self.tasks.run_ready();
        self.open_asked();
        let all = self.renderer.wants_frame();
        let mut closed = Vec::new();
        for w in &mut self.windows {
            // What a view asked of its window: a title bar's buttons.
            for request in w.tree.take_window_requests() {
                match request {
                    WindowRequest::Minimize => w.window.minimize(),
                    WindowRequest::ToggleMaximize => w.window.toggle_maximize(),
                    WindowRequest::Close if w.tree.may_close() => closed.push(w.window.id()),
                    WindowRequest::Close => {}
                    WindowRequest::CloseNow => closed.push(w.window.id()),
                    WindowRequest::Title(title) => w.window.set_title(&title),
                    WindowRequest::Front => w.window.to_front(),
                }
            }
            if all || w.tree.needs_frame() {
                w.window.request_frame();
            } else {
                // No frame is coming to send it after: a listener that just arrived, a focus
                // that moved, moves that came to rest.
                w.tell();
            }
            // Where text is typed, or that it is not: what an input method goes by.
            let caret = w.tree.text_caret().map(|caret| caret.scale(w.tree.zoom()));
            if std::mem::replace(&mut w.caret, caret) != caret {
                w.window.set_text_input(caret);
            }
            let cursor = w.tree.cursor();
            if std::mem::replace(&mut w.cursor, cursor) != cursor {
                w.window.set_cursor(cursor);
            }
        }
        for window in closed {
            self.close(window);
        }
    }

    /// A new device after the old one was lost: the glyph tiles are gone with it, so every
    /// window paints and uploads everything again (specs/07, "Resources and failure").
    /// The user asks a window to close: it does if what is in it says it may.
    fn close_asked(&mut self, window: WindowId) {
        if let Some(w) = self.windows.iter_mut().find(|w| w.window.id() == window)
            && w.tree.may_close()
        {
            self.close(window);
        }
    }

    pub(crate) fn recover(&mut self) {
        if let Err(e) = self.renderer.recover() {
            return (self.on_error)(&e.into()); // the windows keep their last frame
        }
        self.paint_again();
    }

    /// Every tile forgotten, and every window painted and uploaded again.
    fn paint_again(&mut self) {
        self.fonts.borrow_mut().clear_tiles();
        for w in &mut self.windows {
            w.tree.repaint_all();
            w.tree.scene_mut().invalidate_all();
            w.window.request_frame();
        }
    }
}
