//! The geometry of the dashboard: measures in logical pixels at scale 1.
//!
//! From gui-bench (github.com/zortax/gui-bench, `apps/shared/dashboard.rs` at commit `09e4a1f`,
//! Apache-2.0), the spec every app of that benchmark draws from. Changed here: the one file
//! is split in four to keep to this repository's file size and formatted as its files are, and its
//! tests are left out.

#![allow(dead_code)]

use super::*;

/// The window size in logical pixels.
pub const WINDOW: (f32, f32) = (1280.0, 800.0);

// ---- Geometry -------------------------------------------------------------------------------

/// The width of the sidebar.
pub const SIDEBAR_WIDTH: f32 = 240.0;
/// The height of the top bar, its 1 px bottom border included.
pub const TOPBAR_HEIGHT: f32 = 64.0;
/// The padding of the content on every side.
pub const CONTENT_PADDING: f32 = 24.0;
/// The space between two cards, across and down.
pub const GAP: f32 = 16.0;
/// The corner radius of every card.
pub const CARD_RADIUS: f32 = 12.0;
/// The padding inside the metric, chart and filter cards.
pub const CARD_PADDING: f32 = 20.0;

/// The brand: a `LOGO_SIZE` square with `LOGO_RADIUS` at (`20`, `18`), and the app name in
/// `TITLE_FONT` at x `60`, centered on y `32`.
pub const LOGO_SIZE: f32 = 28.0;
pub const LOGO_RADIUS: f32 = 8.0;
/// The nav items: item `i` covers `x 12..228`, `y NAV_TOP + i * NAV_STRIDE` for `NAV_HEIGHT`, with
/// `NAV_RADIUS`. Its icon is a `NAV_ICON` square with radius 4 at item x + 16, centered; its label
/// starts at item x + 44 (window x 56).
pub const NAV_X: f32 = 12.0;
pub const NAV_WIDTH: f32 = 216.0;
pub const NAV_TOP: f32 = 80.0;
pub const NAV_HEIGHT: f32 = 40.0;
pub const NAV_STRIDE: f32 = 44.0;
pub const NAV_RADIUS: f32 = 8.0;
pub const NAV_ICON: f32 = 16.0;
/// The nav item with the unread badge, and its count. The badge is a pill of height 20, radius 10,
/// padding 0 7, `BADGE_BG`, 12 px semibold white text, right-aligned 12 px inside the item.
pub const BADGE_ITEM: usize = 6;
pub const BADGE_COUNT: u32 = 3;
/// The user block at the bottom of the sidebar: a 1 px `SIDEBAR_RULE` line over `x 0..240` at
/// y `720`, then a `USER_AVATAR` circle at (`20`, `740`) with the initials, the name in 14 px white
/// and the role in 12 px `SIDEBAR_MUTED` beside it at x `64`.
pub const USER_RULE_Y: f32 = 720.0;
pub const USER_AVATAR: f32 = 32.0;

/// The top bar title in `TITLE_FONT` + 4 at x `264`, centered on y `32`.
pub const TOPBAR_TITLE_X: f32 = 264.0;
/// The search input: the framework's single-line text input, `x 676..956`, `y 14..50`, radius 8,
/// a 1 px `INPUT_BORDER` border, `INPUT_BG` fill and the placeholder `SEARCH_PLACEHOLDER`. Typing
/// filters the orders by customer name, case-insensitively. It is not focused at startup.
pub const SEARCH_X: f32 = 676.0;
pub const SEARCH_WIDTH: f32 = 280.0;
pub const CONTROL_HEIGHT: f32 = 36.0;
/// The export button, `x 1100..1196`, `y 14..50`: a primary button.
pub const EXPORT_X: f32 = 1100.0;
pub const EXPORT_WIDTH: f32 = 96.0;
/// The avatar of the top bar: a 36 px `USER_COLOR` circle at x `1220`, centered, with the initials
/// in 13 px semibold white.
pub const TOPBAR_AVATAR_X: f32 = 1220.0;

/// The metric cards: card `k` covers `x 264 + k * 252` for `KPI_WIDTH`, `y 88..200`.
pub const KPI_COUNT: usize = 4;
pub const KPI_HEIGHT: f32 = 112.0;
/// The width of a metric card in a 1280 px window: (992 - 3 * 16) / 4.
pub const KPI_WIDTH: f32 = 236.0;
/// Inside a metric card: the label (13 px `MUTED`) at (20, 18), the value (24 px bold `TEXT`) at
/// (20, 40), the delta pill at (20, 78), 22 tall, radius 11, padding 0 8, 12 px semibold. The
/// sparkline is `SPARK_BARS` bars of `SPARK_BAR_WIDTH` every `SPARK_STEP`, radius 2, `SPARK`, their
/// bottoms on card y 92 and their right end 20 px inside the card.
pub const SPARK_BARS: usize = 12;
pub const SPARK_BAR_WIDTH: f32 = 6.0;
pub const SPARK_STEP: f32 = 9.0;

/// The second row: `y 216..536`.
pub const ROW2_HEIGHT: f32 = 320.0;
/// The chart card, `x 264..904` in a 1280 px window.
pub const CHART_WIDTH: f32 = 640.0;
/// The filter card, `x 920..1256`.
pub const FILTERS_WIDTH: f32 = 336.0;

/// Inside the chart card: the title `"Revenue"` (16 px semibold) at (20, 20). The segmented
/// control at the top right: a `SEGMENT_TRACK` box with radius 8 and 2 px padding, `x 688..884`,
/// `y 232..264` in the window, holding three segments of 64x28 (`SEGMENTS`); the selected one is
/// white with radius 6 and `SHADOW_SMALL`, its text `TEXT`, the others `MUTED`, 13 px semibold. A
/// click on a segment selects it and shows its series.
pub const SEGMENT_WIDTH: f32 = 64.0;
pub const SEGMENT_HEIGHT: f32 = 28.0;
/// The plot: `x 284..884`, `y 288..516` in the window, with the baseline at y 516. Four 1 px
/// `GRID` lines at y 300, 354, 408 and 462 behind the bars. `CHART_BARS` slots of `CHART_SLOT`;
/// bar `i` of the shown series takes slot x + 4 for 17 px, its height `bar_height(series, i)`,
/// its top corners radius 4 (or all four), color `BAR`. With "compare" on, the slot holds the
/// previous period at slot x + 3 for 8 px (`BAR_PREVIOUS`, height `previous_height`) and the
/// current one at slot x + 13 for 8 px.
pub const PLOT_X: f32 = 284.0;
pub const PLOT_TOP: f32 = 288.0;
pub const PLOT_BOTTOM: f32 = 516.0;
pub const CHART_BARS: usize = 24;
pub const CHART_SLOT: f32 = 25.0;
pub const GRID_LINES: [f32; 4] = [300.0, 354.0, 408.0, 462.0];

/// Inside the filter card (`x 920..1256`, `y 216..536`): the title `"Filters"` (16 px semibold)
/// at (20, 20); the four status checkboxes (the framework's checkbox, checked at startup), row `k`
/// at window `y 272 + 32 k` for 32 px, the box (18 px) at window x 940, centered on the row, the
/// label (14 px `TEXT`) at x 968. Unchecking a status hides the orders with it.
pub const CHECK_TOP: f32 = 272.0;
pub const CHECK_STRIDE: f32 = 32.0;
pub const CHECK_X: f32 = 940.0;
pub const CHECK_SIZE: f32 = 18.0;
/// The compare row, `y 412..440`: the label `COMPARE_LABEL` (14 px `TEXT`) at x 940 and the
/// switch, `x 1196..1236`, `y 415..437` (40x22, radius 11). Off: `SWITCH_OFF` track and a white
/// 18 px knob 2 px from the left. On: `PRIMARY` track and the knob on the right. It starts off. A
/// click on the switch toggles it.
pub const COMPARE_Y: f32 = 412.0;
pub const SWITCH_X: f32 = 1196.0;
pub const SWITCH_Y: f32 = 415.0;
pub const SWITCH_WIDTH: f32 = 40.0;
pub const SWITCH_HEIGHT: f32 = 22.0;
/// The buttons, `y 480..516`: "Reset" (secondary) at `x 1024..1124`, "Apply" (primary) at
/// `x 1136..1236`. Reset checks every status, turns compare off, selects the first segment and
/// clears the search; Apply does nothing.
pub const BUTTONS_Y: f32 = 480.0;
pub const BUTTON_WIDTH: f32 = 100.0;
pub const RESET_X: f32 = 1024.0;
pub const APPLY_X: f32 = 1136.0;

/// The orders card: `x 264..1256` from y 552. A header of `TABLE_HEADER_HEIGHT` (its 1 px bottom
/// border `RULE` included, `TABLE_HEADER_BG`, top corners radius 12) with the column titles in
/// 12 px semibold `MUTED` capitals, then the rows: row `r` at window `y 596 + 52 r` before any
/// scroll, `ORDER_ROW_HEIGHT` tall, its 1 px bottom border `ROW_RULE` included. The pointer over a
/// row gives it `ROW_HOVER`, at once, with no transition.
pub const TABLE_TOP: f32 = 552.0;
pub const TABLE_HEADER_HEIGHT: f32 = 44.0;
pub const ORDER_ROW_HEIGHT: f32 = 52.0;
/// The columns, from the left of the card: the order number (14 px `MUTED`), the customer (a
/// 28 px avatar circle with 11 px semibold white initials, then the name at +40 in 14 px `TEXT`),
/// the status pill (22 tall, radius 11, padding 0 10, 12 px semibold), the progress bar (120x6,
/// radius 3, `TRACK` with a `PRIMARY` fill), and the amount (14 px semibold `TEXT`), which ends
/// `COL_AMOUNT_END` from the left.
pub const COL_ORDER: f32 = 24.0;
pub const COL_CUSTOMER: f32 = 140.0;
pub const COL_STATUS: f32 = 440.0;
pub const COL_PROGRESS: f32 = 600.0;
pub const COL_AMOUNT_END: f32 = 968.0;
pub const PROGRESS_WIDTH: f32 = 120.0;
pub const PROGRESS_HEIGHT: f32 = 6.0;
pub const AVATAR: f32 = 28.0;
pub const COLUMNS: [&str; 5] = ["ORDER", "CUSTOMER", "STATUS", "PROGRESS", "AMOUNT"];

/// A click on the "AMOUNT" column title sorts the orders by amount, largest first; the next click
/// brings the order of the data back. While the orders are sorted the title is `PRIMARY`. The
/// title is the only one that reacts, over `x SORT_X..SORT_X + SORT_WIDTH` of the card.
pub const SORT_COLUMN: usize = 4;
pub const SORT_X: f32 = 848.0;
pub const SORT_WIDTH: f32 = 120.0;

/// The live switch of the top bar, `x 976..1016`, `y 21..43`: the framework's switch, the same
/// look as the compare switch, off at startup. While it is on, a timer ticks every
/// `LIVE_INTERVAL_MS`, every metric card shows `kpi_value(k, tick)`, and the spinner shows: a
/// `SPINNER_SIZE` square with radius `SPINNER_RADIUS` in `PRIMARY` at x `1040`, centered on y 32,
/// which turns once every `SPINNER_PERIOD_MS` at a constant speed. Turning the switch off hides
/// the spinner, stops the timer and shows the startup values again.
pub const LIVE_X: f32 = 976.0;
pub const LIVE_Y: f32 = 21.0;
pub const LIVE_INTERVAL_MS: u64 = 100;
pub const SPINNER_X: f32 = 1040.0;
pub const SPINNER_SIZE: f32 = 24.0;
pub const SPINNER_RADIUS: f32 = 6.0;
pub const SPINNER_PERIOD_MS: u64 = 1000;

/// The export menu: a click on the export button opens it, and a click on the button or on an
/// item closes it. It lies over the content, its left edge under the button's, `x 1100..1260` from y `MENU_Y`, with `MENU_PADDING`
/// around `MENU_ITEMS` items of `MENU_ITEM_HEIGHT`: a `CARD_BG` box with radius 8, a 1 px `RULE`
/// border and `SHADOW_CARD`. An item holds its label (14 px `TEXT`) 12 px from its left, takes
/// `MENU_HOVER` and radius 6 under the pointer, and does nothing else. The menu is the
/// framework's menu or popover where it has one.
pub const MENU_X: f32 = 1100.0;
pub const MENU_Y: f32 = 54.0;
pub const MENU_WIDTH: f32 = 160.0;
pub const MENU_PADDING: f32 = 4.0;
pub const MENU_ITEM_HEIGHT: f32 = 36.0;

/// The messages page: the scroll container of the content holds `--rows` message cards, one per
/// row, `MESSAGE_GAP` apart. A card has the look of every card, padding `MESSAGE_PADDING` (down,
/// across), and holds a `MESSAGE_AVATAR` circle with 13 px semibold white initials at its top
/// left; `MESSAGE_TEXT_X` from the card's left the author (14 px semibold `TEXT`) and, 8 px
/// after it, the time (13 px `MUTED`) on one line of `MESSAGE_LINE`; and below that the body
/// (14 px `TEXT`, lines of `MESSAGE_LINE`), which wraps at the right padding of the card. The
/// height of a card follows its body, so a narrower window makes the cards taller.
pub const MESSAGE_GAP: f32 = 12.0;
pub const MESSAGE_PADDING: (f32, f32) = (16.0, 20.0);
pub const MESSAGE_AVATAR: f32 = 36.0;
pub const MESSAGE_TEXT_X: f32 = 68.0;
pub const MESSAGE_LINE: f32 = 20.0;

/// The empty page of the nav items without content: `EMPTY_LABEL` in 14 px `MUTED`, centered
/// across the content, its top `CONTENT_PADDING` + 48 below the top bar.
pub const EMPTY_TOP: f32 = 72.0;

/// The `list` scenario: the window holds the header of the orders card over its full width at
/// the top (`TABLE_HEADER_HEIGHT`, no radius, no shadow) and below it the framework's virtual
/// list, which fills the rest of the window with `--rows` order rows of `ORDER_ROW_HEIGHT`: row
/// `r` at window `y LIST_ROWS_TOP + 52 r` before any scroll. Only the rows in and near the window
/// exist. The rows and the column titles look as in the app and keep their offsets from the left
/// edge; the amount column of the header ends 24 px from the right edge, and its title sorts
/// over the last `SORT_WIDTH` before that. The amounts of the rows end where the scrollbar of the
/// list leaves them, at most 24 px further left. Row `r` shows `order(list_order(count, sorted)[r])`. The list scrolls
/// the way the framework's virtual list does by default.
pub const LIST_ROWS_TOP: f32 = 44.0;

/// The font sizes: 14 px unless the layout says otherwise. All text is sans-serif; "semibold" is
/// weight 600 and "bold" weight 700 where the framework has them.
pub const FONT_SIZE: f32 = 14.0;
pub const TITLE_FONT: f32 = 16.0;

/// The shadow of every card: offset (0, 4), blur 12, `SHADOW` at 10 % alpha.
pub const SHADOW_CARD: Shadow = Shadow { x: 0.0, y: 4.0, blur: 12.0, color: SHADOW, alpha: 0.10 };
/// The shadow of the primary buttons and the switch knob: offset (0, 1), blur 3, at 25 % alpha.
pub const SHADOW_SMALL: Shadow = Shadow { x: 0.0, y: 1.0, blur: 3.0, color: SHADOW, alpha: 0.25 };

/// A drop shadow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub color: u32,
    pub alpha: f32,
}
