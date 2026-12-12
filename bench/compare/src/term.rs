//! The terminal's scenes (specs/14): `terminal` writes a line of output every frame, which
//! scrolls the screen up a line; `terminal-fire` writes every cell of the screen again, in
//! another colour, every frame.

use std::time::Instant;

use quadra::{AnyView, column};
use quadra_term::vt::ResizePolicy;
use quadra_term::{Session, terminal};

use crate::{animate, full};

fn mounted(mut each: impl FnMut(&Session, u32) + 'static) -> AnyView {
    let session = Session::new(ResizePolicy::BottomAnchor);
    let fed = session.clone();
    animate(move |n| each(&fed, n));
    AnyView::new(full().child(column().grow(1.0).child(terminal(&session))))
}

pub fn scrolling() -> AnyView {
    mounted(|s, n| {
        let line =
            format!("\x1b[32m{n:>6}\x1b[0m the step of the work, and what it gives: value={} ok\r\n", n * 31);
        s.feeder().feed(line.as_bytes(), Instant::now());
    })
}

pub fn fire() -> AnyView {
    let mut bytes = Vec::new();
    mounted(move |s, n| {
        let (rows, cols) = (s.size().rows as usize, s.size().cols as usize);
        let mut bytes = std::mem::take(&mut bytes);
        bytes.clear();
        bytes.extend_from_slice(b"\x1b[H");
        for row in 0..rows {
            for col in 0..cols {
                let heat = (row * 5 + col * 3 + n as usize * 7) % 256;
                bytes.extend_from_slice(format!("\x1b[48;2;{heat};{};0mx", heat / 3).as_bytes());
            }
            if row + 1 < rows {
                bytes.extend_from_slice(b"\r\n");
            }
        }
        s.feeder().feed(&bytes, Instant::now());
    })
}
