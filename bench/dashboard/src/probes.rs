//! The probes of the benchmark (its `runner/src/dashboard.rs` and `scenarios/measure.rs`): the
//! same points, the same keys, the same regions, in the same order.

use std::time::{Duration, Instant};

use quadra_platform::{Key, Mods, MouseButton, PlatformEvent, PointerKind};

use crate::measure::{Rig, Roi, say};

/// Where the pointer rests between measurements.
const PARK: (i32, i32) = (500, 32);
const SEARCH: (i32, i32) = (816, 32);
const LIVE: (i32, i32) = (996, 32);
const SCROLL_POINTER: (i32, i32) = (760, 720);
/// A region of rows in both scenarios, above the row the pointer of a scroll is over.
const SCROLLED: Roi = (264, 100, 900, 500);
const ROWS_TOP: i32 = 596;
const ROW: i32 = 52;
/// A display of 144 Hz, and the inputs a scroll gives in one of its refreshes.
const HZ: f64 = 144.0;
const EVENTS_PER_REFRESH: usize = 4;
/// Samples of a hover (3 times 10) and of every other response (3 times 6).
const HOVERS: usize = 30;
const RESPONSES: usize = 18;

fn nav(i: i32) -> (i32, i32) {
    (120, 80 + 44 * i + 20)
}

/// The order rows of the app from row `first` to the bottom of the window.
fn orders(first: i32) -> Roi {
    let top = ROWS_TOP + first * ROW;
    (264, top, 992, 800 - top)
}

fn move_to(rig: &Rig, at: (i32, i32)) {
    rig.pointer(PointerKind::Move, MouseButton::None, at);
}

/// A click: the button goes down and up at once.
fn click(rig: &Rig, at: (i32, i32)) {
    move_to(rig, at);
    rig.pointer(PointerKind::Down, MouseButton::Left, at);
    rig.pointer(PointerKind::Up, MouseButton::Left, at);
}

/// A key, with the letter it types if it types one.
fn key(rig: &Rig, key: Key, types: Option<&str>) {
    let event = |down| PlatformEvent::Key { key, code: 0, mods: Mods::NONE, down, repeat: false };
    rig.push(event(true));
    if let Some(text) = types {
        rig.push(PlatformEvent::Text(text.into()));
    }
    rig.push(event(false));
}

/// A hover: the pointer enters `at` from `away`, and the region shows it.
fn hover(rig: &mut Rig, name: &str, rows: usize, at: (i32, i32), away: (i32, i32), roi: Roi) {
    move_to(rig, away);
    rig.settle();
    let ms = paired(rig, name, roi, HOVERS, |rig| move_to(rig, at), Some(&|rig: &Rig| move_to(rig, away)));
    move_to(rig, PARK);
    rig.settle();
    say(name, rig, rows, &ms);
}

/// `count` samples of what `act` costs. With `undo`, it brings the state back between the
/// samples, not timed; without, `act` is its own way back and both ways are samples, the way
/// there first. Before anything is timed, one round is seen in the pixels of the region.
fn paired(
    rig: &mut Rig,
    name: &str,
    roi: Roi,
    count: usize,
    act: impl Fn(&Rig),
    undo: Option<&dyn Fn(&Rig)>,
) -> Vec<f64> {
    let back = |rig: &mut Rig| {
        match undo {
            Some(undo) => undo(rig),
            None => act(rig),
        }
        rig.settle();
    };
    let before = rig.region(roi);
    act(rig);
    let turns = rig.settle();
    assert!(rig.region(roi) != before, "{name}: the response does not show in its region");
    back(rig);
    assert!(rig.region(roi) == before, "{name}: the state did not come back");
    eprintln!("{name}: {turns} turn(s) of the loop");
    let mut ms = Vec::new();
    while ms.len() < count {
        ms.push(rig.timed(&act));
        match undo {
            Some(_) => back(rig),
            None => ms.push(rig.timed(&act)),
        }
    }
    ms
}

/// A click that changes the region, and the same click (or one at `undo`) that brings it back.
fn toggle(rig: &mut Rig, name: &str, rows: usize, at: (i32, i32), undo: Option<(i32, i32)>, roi: Roi) {
    let back = undo.map(|undo| move |rig: &Rig| click(rig, undo));
    let ms =
        paired(rig, name, roi, RESPONSES, |rig| click(rig, at), back.as_ref().map(|f| f as &dyn Fn(&Rig)));
    move_to(rig, PARK);
    rig.settle();
    say(name, rig, rows, &ms);
}

/// A letter typed into the search, and the backspace that takes it out: both are samples.
fn typed(rig: &mut Rig, name: &str, rows: usize, letter: (Key, &str), roi: Roi) {
    click(rig, SEARCH);
    rig.settle();
    let before = rig.region(roi);
    key(rig, letter.0, Some(letter.1));
    rig.settle();
    assert!(rig.region(roi) != before, "{name}: the letter does not show in its region");
    key(rig, Key::Backspace, None);
    rig.settle();
    let mut ms = Vec::new();
    for _ in 0..RESPONSES / 2 {
        ms.push(rig.timed(|rig| key(rig, letter.0, Some(letter.1))));
        ms.push(rig.timed(|rig| key(rig, Key::Backspace, None)));
    }
    assert!(rig.region(roi) == before, "{name}: the search is not empty again");
    move_to(rig, PARK);
    rig.settle();
    say(name, rig, rows, &ms);
}

/// A scroll of a second at 144 Hz: `speed(t)` px/s at the time `t`, four inputs a refresh,
/// down and, not timed, back to the top. A sample is what a refresh's frame took.
fn scrolled(rig: &mut Rig, name: &str, rows: usize, travel: f64, speed: impl Fn(f64) -> f64) {
    // The benchmark's rule: the rows are tall enough for the travel in both directions.
    if (rows as f64) * f64::from(ROW) < 800.0 + travel * 1.5 {
        return eprintln!("{name}: the rows are shorter than the scroll");
    }
    let wheel = |rig: &Rig, by: f64| {
        let at = quadra::Point::new(SCROLL_POINTER.0 as f32, SCROLL_POINTER.1 as f32);
        let delta = quadra::Point::new(0.0, -by as f32);
        rig.push(PlatformEvent::Wheel { delta, precise: true, at, mods: Mods::NONE });
    };
    move_to(rig, SCROLL_POINTER);
    rig.settle();
    let mut gone = 0.0;
    // A round to warm up, then the benchmark's three, each a line of samples.
    for round in 0..4 {
        let mut ms = Vec::new();
        for refresh in 0..HZ as usize {
            let start = Instant::now();
            for event in 0..EVENTS_PER_REFRESH {
                let t = (refresh * EVENTS_PER_REFRESH + event) as f64 / (HZ * EVENTS_PER_REFRESH as f64);
                let by = speed(t) / (HZ * EVENTS_PER_REFRESH as f64);
                wheel(rig, by);
                gone += by;
            }
            rig.settle();
            ms.push(start.elapsed().as_secs_f64() * 1e3);
        }
        // Seen once: the scroll moved what the window shows.
        let moved = (round == 0).then(|| rig.region(SCROLLED));
        wheel(rig, -gone);
        gone = 0.0;
        rig.settle();
        assert!(moved.is_none_or(|moved| moved != rig.region(SCROLLED)), "{name}: nothing moved");
        if round > 0 {
            say(name, rig, rows, &ms);
        }
    }
    move_to(rig, PARK);
    rig.settle();
}

fn scrolls(rig: &mut Rig, rows: usize) {
    scrolled(rig, "scroll", rows, 800.0, |_| 800.0);
    // ponytail: the fling's speed falls as e^(-2.9 t), which travels the benchmark's 2,600 px
    // in its second from 8,000 px/s; the shape of its own curve is the compositor's.
    scrolled(rig, "scroll-fling", rows, 2600.0, |t| 8000.0 * (-2.9 * t).exp());
}

/// Two seconds of the live updates and the spinner, a refresh after another on the app's
/// clock, three times: a sample is what a refresh's frames took.
fn live(rig: &mut Rig, rows: usize) {
    for _ in 0..3 {
        // No settling while the spinner turns: it asks for a frame after every frame.
        click(rig, LIVE);
        rig.advance(Duration::ZERO);
        let mut ms = Vec::new();
        for _ in 0..(2.0 * HZ) as usize {
            let start = Instant::now();
            rig.advance(Duration::from_secs_f64(1.0 / HZ));
            ms.push(start.elapsed().as_secs_f64() * 1e3);
        }
        click(rig, LIVE);
        move_to(rig, PARK);
        rig.settle();
        say("live", rig, rows, &ms);
    }
}

/// The benchmark's layout check: the colours it reads at its points of a window at rest.
fn layout(rig: &mut Rig, points: &[(i32, i32, u32)]) {
    for &(x, y, rgb) in points {
        let shows = rig.pixel(x, y);
        // The benchmark's tolerance: 6 of 255 a channel (a shadow's edge, a rounding).
        let near = shows.to_be_bytes().iter().zip(rgb.to_be_bytes()).all(|(a, b)| a.abs_diff(b) <= 6);
        assert!(near, "the layout: ({x}, {y}) shows {shows:06x}, the spec has {rgb:06x}");
    }
}

/// The points of the app: the sidebar, the top bar, the padding of the content, a metric
/// card, the chart card, the header of the orders, a plain order row, a plain nav item and
/// the active one. And of the list: its header, two plain rows and the rule under the first.
const APP_LAYOUT: [(i32, i32, u32); 9] = [
    (120, 600, 0x111827),
    (600, 10, 0xffffff),
    (252, 400, 0xf3f4f6),
    (700, 104, 0xffffff),
    (500, 250, 0xffffff),
    (1100, 574, 0xf9fafb),
    (1060, 674, 0xffffff),
    (200, 232, 0x111827),
    (200, 100, 0x1f2937),
];
const LIST_LAYOUT: [(i32, i32, u32); 4] =
    [(1100, 22, 0xf9fafb), (560, 70, 0xffffff), (560, 122, 0xffffff), (560, 95, 0xf3f4f6)];

/// The app's states as pictures, before anything is timed (`DASHBOARD_SHOTS`).
fn shots(rig: &mut Rig) {
    rig.shot("overview");
    let menu = (1148, 32);
    for (name, at, back, wait) in
        [("menu", menu, menu, 0), ("messages", nav(6), nav(0), 0), ("live", LIVE, LIVE, 250)]
    {
        click(rig, at);
        rig.advance(Duration::from_millis(wait));
        rig.shot(name);
        click(rig, back);
        move_to(rig, PARK);
        rig.settle();
    }
}

pub fn app(rig: &mut Rig, rows: usize) {
    move_to(rig, PARK);
    rig.settle();
    layout(rig, &APP_LAYOUT);
    shots(rig);
    let item = |i: i32| (12, 80 + 44 * i, 216, 40);
    hover(rig, "hover-nav", rows, nav(3), nav(5), item(3));
    let row = |r: i32| ROWS_TOP + r * ROW;
    hover(rig, "hover-row", rows, (760, row(1) + ROW / 2), (760, row(3) + ROW / 2), (264, row(1), 992, ROW));
    toggle(rig, "click-compare", rows, (1216, 426), None, (284, 288, 600, 228));
    toggle(rig, "click-filter", rows, (949, 384), None, orders(1));
    toggle(rig, "click-sort", rows, (264 + 848 + 90, 552 + 22), None, orders(0));
    toggle(rig, "click-menu", rows, (1148, 32), None, (1100, 54, 160, 126));
    typed(rig, "key-search", rows, (Key::Z, "z"), orders(0));
    scrolls(rig, rows);
    live(rig, rows);
    let content = (240, 64, 1040, 736);
    toggle(rig, "page-messages", rows, nav(6), Some(nav(0)), content);
    click(rig, nav(6));
    rig.settle();
    toggle(rig, "page-overview", rows, nav(0), Some(nav(6)), content);
    typed(rig, "key-type", rows, (Key::A, "a"), (676, 14, 280, 36));
}

pub fn list(rig: &mut Rig, rows: usize) {
    layout(rig, &LIST_LAYOUT);
    rig.shot("list");
    let row = |r: i32| 44 + r * ROW;
    hover(rig, "hover-row", rows, (760, row(1) + ROW / 2), (760, row(3) + ROW / 2), (0, row(1), 1280, ROW));
    toggle(rig, "click-sort", rows, (1280 - 24 - 30, 22), None, (0, 44, 1280, 756));
    scrolls(rig, rows);
}
