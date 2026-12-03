//! What the dashboard holds: signals, as the guide teaches. A part reads the ones it shows.

use quadra::{Signal, signal};

/// The state of the app.
#[derive(Clone, Copy)]
pub struct State {
    /// The count of orders and of messages (`--rows`).
    pub rows: usize,
    /// The active nav item.
    pub nav: Signal<usize>,
    pub search: Signal<String>,
    /// Whether the orders of each status show, in the order of the checkboxes.
    pub shown: [Signal<bool>; 4],
    pub compare: Signal<bool>,
    /// The chart's chosen series.
    pub segment: Signal<usize>,
    pub sorted: Signal<bool>,
    pub live: Signal<bool>,
    /// The tick of the live updates, counted from the switch going on.
    pub tick: Signal<u64>,
    /// Whether the export menu is open.
    pub menu: Signal<bool>,
}

impl State {
    pub fn new(rows: usize) -> State {
        State {
            rows,
            nav: signal(0),
            search: signal(String::new()),
            shown: [signal(true), signal(true), signal(true), signal(true)],
            compare: signal(false),
            segment: signal(0),
            sorted: signal(false),
            live: signal(false),
            tick: signal(0),
            menu: signal(false),
        }
    }

    /// What "Reset" does: every status checked, compare off, the first segment, no search.
    pub fn reset(self) {
        self.shown.iter().for_each(|on| on.set(true));
        self.compare.set(false);
        self.segment.set(0);
        self.search.set(String::new());
    }
}
