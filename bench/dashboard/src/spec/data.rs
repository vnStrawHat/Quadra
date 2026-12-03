//! The texts of the dashboard, its pages, its metric cards and its chart.
//!
//! From gui-bench (github.com/zortax/gui-bench, `apps/shared/dashboard.rs` at commit `09e4a1f`,
//! Apache-2.0), the spec every app of that benchmark draws from. Changed here: the one file
//! is split in four to keep to this repository's file size and formatted as its files are, and its
//! tests are left out.

#![allow(dead_code)]

use super::*;

pub const APP_NAME: &str = "Acme Analytics";
pub const PAGE_TITLE: &str = "Overview";
pub const USER_NAME: &str = "Ada Lovelace";
pub const USER_ROLE: &str = "Admin";
pub const USER_INITIALS: &str = "AL";
pub const SEARCH_PLACEHOLDER: &str = "Search customers";
pub const EXPORT_LABEL: &str = "Export";
pub const CHART_TITLE: &str = "Revenue";
pub const FILTERS_TITLE: &str = "Filters";
pub const COMPARE_LABEL: &str = "Compare to previous period";
pub const RESET_LABEL: &str = "Reset";
pub const APPLY_LABEL: &str = "Apply";
pub const LIVE_LABEL: &str = "Live updates";
pub const EMPTY_LABEL: &str = "Nothing here yet";

/// The items of the export menu, top to bottom.
pub const MENU_ITEMS: [&str; 3] = ["Export CSV", "Export PDF", "Print"];

/// What the content shows; the active nav item picks it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Page {
    /// The metric cards, the chart, the filters and the orders.
    Overview,
    /// The feed of message cards.
    Messages,
    /// Nothing but `EMPTY_LABEL`.
    Empty,
}

/// The nav item of the messages page, which is also the item with the badge.
pub const MESSAGES_ITEM: usize = BADGE_ITEM;

/// Returns the page of nav item `item`.
pub fn page(item: usize) -> Page {
    match item {
        0 => Page::Overview,
        MESSAGES_ITEM => Page::Messages,
        _ => Page::Empty,
    }
}

/// The nav items, the first active at startup.
pub const NAV_ITEMS: [&str; 9] =
    ["Overview", "Orders", "Customers", "Products", "Analytics", "Reports", "Messages", "Settings", "Help"];

/// The segments of the chart, the first selected at startup.
pub const SEGMENTS: [&str; 3] = ["Day", "Week", "Month"];

/// One metric card.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kpi {
    pub label: &'static str,
    pub value: &'static str,
    pub delta: &'static str,
    /// True for a rise: `UP_BG`/`UP_TEXT`; false: `DOWN_BG`/`DOWN_TEXT`.
    pub up: bool,
    /// The sparkline bar heights in px, oldest first.
    pub spark: [f32; SPARK_BARS],
}

/// The metric cards, left to right.
pub const KPIS: [Kpi; KPI_COUNT] = [
    Kpi {
        label: "Total revenue",
        value: "$84,254",
        delta: "+12.4%",
        up: true,
        spark: [14.0, 18.0, 16.0, 22.0, 20.0, 26.0, 24.0, 30.0, 28.0, 34.0, 38.0, 44.0],
    },
    Kpi {
        label: "Active users",
        value: "2,431",
        delta: "+4.1%",
        up: true,
        spark: [20.0, 22.0, 18.0, 24.0, 26.0, 22.0, 28.0, 30.0, 26.0, 32.0, 30.0, 34.0],
    },
    Kpi {
        label: "Conversion",
        value: "3.28%",
        delta: "-0.6%",
        up: false,
        spark: [36.0, 34.0, 38.0, 30.0, 32.0, 28.0, 30.0, 24.0, 26.0, 22.0, 20.0, 18.0],
    },
    Kpi {
        label: "Avg. order",
        value: "$94.12",
        delta: "+1.9%",
        up: true,
        spark: [24.0, 26.0, 22.0, 28.0, 24.0, 30.0, 28.0, 26.0, 32.0, 30.0, 34.0, 32.0],
    },
];

/// Returns the value text of metric card `k` at live tick `tick`. Tick 0 is the startup value;
/// every later tick gives another number of the same shape.
pub fn kpi_value(k: usize, tick: u64) -> String {
    if tick == 0 {
        return KPIS[k].value.to_owned();
    }
    let step = (tick * 37 + k as u64 * 11) % 97;
    match k {
        0 => format!("${}", thousands(84_000 + step * 13)),
        1 => thousands(2_400 + step),
        2 => format!("{}.{:02}%", 3, step),
        _ => format!("${}.{:02}", 90 + step % 9, step),
    }
}

/// Returns a number with a comma between every three digits.
pub(super) fn thousands(value: u64) -> String {
    let mut text = value.to_string();
    let mut at = text.len();
    while at > 3 {
        at -= 3;
        text.insert(at, ',');
    }
    text
}

/// The height in px of chart bar `i` (0..24) of series `series` (0..3, `SEGMENTS`): between 40
/// and 216.
pub fn bar_height(series: usize, i: usize) -> f32 {
    let wave = [0, 22, 48, 70, 88, 96, 90, 74, 52, 30, 12, 4];
    let base = wave[(i + series * 3) % wave.len()] as f32;
    let jitter = ((i * 37 + series * 53) % 41) as f32;
    40.0 + base + jitter + 20.0 * series as f32
}

/// The height in px of chart bar `i` of the previous period of series `series`.
pub fn previous_height(series: usize, i: usize) -> f32 {
    (bar_height(series, (i + 5) % CHART_BARS) * 0.8).round()
}
