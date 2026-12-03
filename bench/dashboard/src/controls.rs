//! The controls: the headless crate's switch, checkbox and button (what they do, their keys,
//! what a reader hears) in the spec's look.

use quadra::{Align, Cursor, Div, Paint, Signal, div, row, show};

use crate::spec::*;
use crate::style::{c, centred, words};

/// The switch of the spec: a track of 40 by 22 and a white knob of 18, at the right while on.
pub fn switch(on: Signal<bool>, name: &str) -> Div {
    let knob = div().absolute().top(2.0).left(move || if on.get() { 20.0 } else { 2.0 });
    let knob = knob.size(18.0, 18.0).radius(9.0).bg(c(0xffffff)).elevation(2);
    let fill = move || -> Paint { c(if on.get() { PRIMARY } else { SWITCH_OFF }).into() };
    let track = div().size(SWITCH_WIDTH, SWITCH_HEIGHT).shrink(0.0).radius(SWITCH_HEIGHT / 2.0).bg(fill);
    quadra_headless::switch(on, track.cursor(Cursor::Pointer).label(name).child(knob), false)
}

/// A checkbox: a box of 18, filled with its mark while on, and its label 10 px after it.
pub fn checkbox(on: Signal<bool>, label: &str) -> Div {
    let fill = move || -> Paint { c(if on.get() { PRIMARY } else { CARD_BG }).into() };
    let line = move || -> Paint { c(if on.get() { PRIMARY } else { INPUT_BORDER }).into() };
    let mark = show(move || on.get(), || words("✓", 12.0, 0xffffff).weight(700));
    let boxed = centred().size(CHECK_SIZE, CHECK_SIZE).shrink(0.0).radius(4.0).border(1.0);
    let boxed = boxed.border_color(line).bg(fill).child(mark);
    let face = row().height(CHECK_STRIDE).gap(10.0).align_items(Align::Center).cursor(Cursor::Pointer);
    quadra_headless::checkbox(on, face.label(label).child(boxed).child(words(label, 14.0, TEXT)), false)
}

/// A button of the spec, 36 high: primary (filled, with the small shadow) or secondary.
pub fn button(label: &str, primary: bool, f: impl FnMut() + 'static) -> Div {
    let face = centred().height(CONTROL_HEIGHT).radius(8.0).cursor(Cursor::Pointer).label(label);
    let face = match primary {
        true => face.bg(c(PRIMARY)).elevation(2),
        false => face.bg(c(SECONDARY_BG)).border(1.0).border_color(c(SECONDARY_BORDER)),
    };
    let ink = if primary { PRIMARY_TEXT } else { TEXT };
    quadra_headless::button(face.child(words(label, 14.0, ink).weight(600))).on_click(f).build()
}
