//! The overview's cards above the orders: four metrics, the chart and the filters. Inside a
//! card each part is at the place the spec gives, from the card's corner.

use quadra::{Align, Cursor, Div, Length, Paint, div, row, show, text};

use crate::controls::{button, checkbox, switch};
use crate::spec::*;
use crate::state::State;
use crate::style::{c, card, centred, pill, top, words};

/// A place in a card.
fn at(x: f32, y: f32) -> Div {
    div().absolute().left(x).top(y)
}

/// Metric card `k`: its label, its value (the live one while the updates run), how it moved,
/// and twelve bars of its last values.
fn metric(state: State, k: usize) -> Div {
    let kpi = KPIS[k];
    let value = text(move || kpi_value(k, if state.live.get() { state.tick.get() } else { 0 }))
        .size(24.0)
        .weight(700)
        .color(c(TEXT));
    let (bg, ink) = if kpi.up { (UP_BG, UP_TEXT) } else { (DOWN_BG, DOWN_TEXT) };
    let bar = |high: &f32| div().width(SPARK_BAR_WIDTH).height(*high).radius(2.0).bg(c(SPARK));
    let spark = row().absolute().right(CARD_PADDING).bottom(KPI_HEIGHT - 92.0).align_items(Align::End);
    let spark = spark.gap(SPARK_STEP - SPARK_BAR_WIDTH).children(kpi.spark.iter().map(bar));
    let face = card().width(0.0).grow(1.0).height(KPI_HEIGHT);
    let face = face.child(at(20.0, 18.0).child(words(kpi.label, 13.0, MUTED)));
    face.child(at(20.0, 40.0).child(value))
        .child(at(20.0, 78.0).child(pill(kpi.delta, 22.0, 8.0, bg, ink)))
        .child(spark)
}

pub fn metrics(state: State) -> Div {
    row().gap(GAP).shrink(0.0).children((0..KPI_COUNT).map(|k| metric(state, k)))
}

/// The three segments at the chart's top right: the chosen one is white on the track.
fn segments(state: State) -> Div {
    let segment = move |(i, name): (usize, &&str)| {
        let on = move || state.segment.get() == i;
        let ink = move || -> Paint { c(if on() { TEXT } else { MUTED }).into() };
        let face = centred().size(SEGMENT_WIDTH, SEGMENT_HEIGHT).radius(6.0).cursor(Cursor::Pointer);
        let face =
            face.bg(move || -> Paint { if on() { c(0xffffff) } else { c(0xffffff).alpha(0.0) }.into() });
        let face = face.elevation(move || if on() { 2 } else { 0 }).text_color(ink).label(*name);
        let face = face.child(text(*name).size(13.0).weight(600));
        quadra_headless::button(face).on_click(move || state.segment.set(i)).build()
    };
    let track = row().absolute().right(CARD_PADDING).top(16.0).padding(2.0).radius(8.0).bg(c(SEGMENT_TRACK));
    track.children(SEGMENTS.iter().enumerate().map(segment))
}

/// Slot `i` of the plot: the bar of the chosen series, and beside it, with "compare" on, the
/// one of the period before.
fn slot(state: State, i: usize) -> Div {
    let high = move || bar_height(state.segment.get(), i);
    let bar = div().absolute().bottom(0.0).radii(top(4.0));
    let bar = bar.left(move || if state.compare.get() { 13.0 } else { 4.0 });
    let bar = bar.width(move || if state.compare.get() { 8.0 } else { 17.0 }).height(high).bg(c(BAR));
    let before = move || {
        let high = move || previous_height(state.segment.get(), i);
        let bar = div().absolute().left(3.0).bottom(0.0).width(8.0).height(high);
        bar.radii(top(4.0)).bg(c(BAR_PREVIOUS))
    };
    let slot = div().absolute().left(i as f32 * CHART_SLOT).top(0.0).bottom(0.0).width(CHART_SLOT);
    slot.child(
        show(move || state.compare.get(), before).container(div().absolute().left(0.0).top(0.0).bottom(0.0)),
    )
    .child(bar)
}

pub fn chart(state: State) -> Div {
    let plot =
        at(CARD_PADDING, PLOT_TOP - 216.0).size(CHART_BARS as f32 * CHART_SLOT, PLOT_BOTTOM - PLOT_TOP);
    let grid = |y: &f32| at(0.0, *y - PLOT_TOP).height(1.0).width(Length::Fill).bg(c(GRID));
    let plot = plot.children(GRID_LINES.iter().map(grid)).children((0..CHART_BARS).map(|i| slot(state, i)));
    let face = card().width(0.0).grow(1.0).height(ROW2_HEIGHT);
    let face = face.child(at(20.0, 20.0).child(words(CHART_TITLE, 16.0, TEXT).weight(600)));
    face.child(segments(state)).child(plot)
}

pub fn filters(state: State) -> Div {
    let checks = at(CHECK_X - 920.0, CHECK_TOP - 216.0).direction(quadra::Direction::Column);
    let checks =
        checks.children(Status::ALL.iter().enumerate().map(|(k, s)| checkbox(state.shown[k], s.label())));
    let compare = row().absolute().left(20.0).right(20.0).top(COMPARE_Y - 216.0).height(28.0);
    let compare =
        compare.align_items(Align::Center).child(div().grow(1.0).child(words(COMPARE_LABEL, 14.0, TEXT)));
    let compare = compare.child(switch(state.compare, COMPARE_LABEL));
    let reset = button(RESET_LABEL, false, move || state.reset()).width(BUTTON_WIDTH);
    let apply = button(APPLY_LABEL, true, || ()).width(BUTTON_WIDTH);
    let buttons = row().absolute().right(20.0).top(BUTTONS_Y - 216.0).gap(APPLY_X - RESET_X - BUTTON_WIDTH);
    let face = card().width(FILTERS_WIDTH).shrink(0.0).height(ROW2_HEIGHT);
    let face = face.child(at(20.0, 20.0).child(words(FILTERS_TITLE, 16.0, TEXT).weight(600)));
    face.child(checks).child(compare).child(buttons.child(reset).child(apply))
}
