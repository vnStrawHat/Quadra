//! Dates (specs/behaviour/09, "Forms"): the month calendar, and the date picker that shows
//! one in a popup. A date is a year, a month and a day; the names of months and days, the
//! first day of the week and how a date is written are those of the app's language.

use quadra_app::i18n::language;
use quadra_app::time::local_now;
use quadra_headless::{disclose, time};
use quadra_layout::{Align, Justify, Length};
use quadra_platform::{Cursor, Key};
use quadra_reactive::{Signal, signal};
use quadra_tree::{NodeId, State};
use quadra_view::{Div, IntoProp, MountCx, NodeRef, Prop, View, by_text, column, div, dynamic, row, text};

use crate::button::icon_button;
use crate::icon::icon;
use crate::popup::bare_popover;
use crate::{icons, size, token};

pub use quadra_app::time::Date;

/// The calendar of the month that `value` is in, and of the others by its arrows. A click on
/// a day writes it to `value` and runs `picked`; so does Enter on the days, which the arrows
/// of the keyboard move over. With `focused` the days take the focus when they show.
fn month(value: Signal<Date>, picked: impl Fn() + Clone + 'static, focused: bool) -> Div {
    let (at, lang, today) = (value.get_untracked(), language(), local_now().date);
    // The month that shows: the arrows change it, and not the date.
    let shown = signal((at.year, at.month));
    let turn = move |by: i32| {
        shown.update(|(year, month)| {
            let months = *year * 12 + *month as i32 - 1 + by;
            (*year, *month) = (months.div_euclid(12), months.rem_euclid(12) as u8 + 1);
        })
    };
    let words = lang.clone();
    let name = text(move || {
        let (year, month) = shown.get();
        format!("{} {year}", words.locale().month(month))
    });
    let head = row().align_items(Align::Center);
    let head = head.child(icon_button(icons::CHEVRON_LEFT, "Previous month").on_click(move || turn(-1)));
    let head = head.child(row().grow(1.0).justify(Justify::Center).child(name));
    let head = head.child(icon_button(icons::CHEVRON_RIGHT, "Next month").on_click(move || turn(1)));

    // As wide as two digits ask; in a column narrower than seven of them they share it.
    let cell =
        || row().align_items(Align::Center).justify(Justify::Center).min_width(0.0).width(by_text(32.0));
    // The days of the week from the one the language begins it with.
    let heads = lang.clone();
    let names = dynamic(move || {
        let words = heads.locale();
        let first = words.first_day();
        let name = |i: u8| {
            cell().height(by_text(22.0)).child(text(words.day((first + i) % 7)).size(size::TEXT_SM.size))
        };
        row().gap(token::SPACE_XXS).text_color(token::TEXT_2).children((0..7).map(name).collect::<Vec<_>>())
    });
    // The days in weeks of seven, the first week begun where its first day falls.
    let take = picked.clone();
    let days = dynamic(move || {
        let (year, month) = shown.get();
        let words = lang.locale();
        let first = words.first_day();
        let before = ((Date::new(year, month, 1).weekday() + 7 - first) % 7) as usize;
        let mut cells: Vec<Div> = (0..before).map(|_| cell().height(by_text(28.0))).collect();
        for day in 1..=Date::days_in(year, month) {
            let (date, picked) = (Date::new(year, month, day), picked.clone());
            let on = cell().height(by_text(28.0)).radius(token::RADIUS_MD).cursor(Cursor::Pointer);
            let on = on.hover(|s| s.bg(token::PANEL_HOVER));
            let on = on.when(State::SELECTED, |s| s.bg(token::ACCENT_TINT).text_color(token::ACCENT_TEXT));
            let on = time::day(on, words.date(date), date, value, picked);
            // Today is in the accent, and stronger.
            let on = match date == today {
                true => on.text_color(token::ACCENT_TEXT).font_weight(size::WEIGHT_STRONG),
                false => on,
            };
            cells.push(on.child(text(day.to_string())));
        }
        // Every week has seven cells, so that they give way alike.
        while !cells.len().is_multiple_of(7) {
            cells.push(cell().height(by_text(28.0)));
        }
        let mut weeks = column().gap(token::SPACE_XXS);
        let mut cells = cells.into_iter().peekable();
        while cells.peek().is_some() {
            weeks =
                weeks.child(row().gap(token::SPACE_XXS).children(cells.by_ref().take(7).collect::<Vec<_>>()));
        }
        weeks
    });
    // The arrows move the day by one and by a week, the pages by a month; the month that
    // shows follows the day. Enter takes it.
    let grid = column().gap(token::SPACE_XXS).focusable().radius(token::RADIUS_MD);
    let grid = grid.focus_visible(|s| s.outline(token::BORDER_FOCUSED));
    let grid = grid.on_key_down(move |e| {
        let date = value.get_untracked();
        let to = match e.key {
            Key::Left => date.add_days(-1),
            Key::Right => date.add_days(1),
            Key::Up => date.add_days(-7),
            Key::Down => date.add_days(7),
            Key::PageUp | Key::PageDown => {
                let by = if e.key == Key::PageUp { -1 } else { 1 };
                let months = date.year * 12 + date.month as i32 - 1 + by;
                let (year, month) = (months.div_euclid(12), months.rem_euclid(12) as u8 + 1);
                Date::new(year, month, date.day.min(Date::days_in(year, month)))
            }
            Key::Enter => {
                e.stop();
                return take();
            }
            _ => return,
        };
        e.stop();
        value.set(to);
        shown.set((to.year, to.month));
    });
    let grid = match focused {
        true => grid.on_mount(|tree, id| tree.after_layout(move |tree| tree.focus(id))),
        false => grid,
    };
    // The names of the days are the first row of the weeks: 2 px over the next.
    column().gap(token::SPACE_MD).padding(token::SPACE_MD).child(head).child(grid.child(names).child(days))
}

/// A month calendar in the page: `value` holds the chosen day, and a click on a day writes
/// it.
pub fn calendar(value: Signal<Date>) -> Div {
    let page = month(value, || {}, false).bg(token::OVERLAY_BG).radius(token::RADIUS_SM);
    page.border(1.0).border_color(token::LINE).elevation(1).shrink(0.0).max_width(Length::Pct(100.0))
}

pub struct DatePicker {
    value: Signal<Date>,
    label: Option<Prop<String>>,
    test_id: Option<&'static str>,
}

/// A field of 180 px that shows a date, and opens a calendar to choose another.
pub fn date_picker(value: Signal<Date>) -> DatePicker {
    DatePicker { value, label: None, test_id: None }
}

impl DatePicker {
    /// What a reader calls it, a constant or words that change; the date is then its value.
    /// Without one it is called by the date.
    pub fn label<M>(mut self, name: impl IntoProp<String, M>) -> Self {
        self.label = Some(name.into_prop());
        self
    }

    pub fn test_id(mut self, id: &'static str) -> Self {
        self.test_id = Some(id);
        self
    }
}

impl View for DatePicker {
    fn mount(self, cx: &mut MountCx) -> NodeId {
        let (value, open, opener) = (self.value, signal(false), NodeRef::new());
        let (lang, said) = (language(), language());
        let face =
            row().align_items(Align::Center).gap(token::SPACE_SM).shrink(0.0).height(by_text(size::H_MD));
        let face = crate::layout::field_width(face, None, 180.0).bg(token::INPUT_BG);
        let face = face
            .padding_x(token::SPACE_MD)
            .radius(token::RADIUS_MD)
            .border(1.0)
            .border_color(token::LINE_STRONG);
        let face = face.hover(|s| s.bg(token::PANEL_HOVER).border_color(token::LINE_STRONG));
        let face = face.focus_visible(|s| s.border_color(token::BORDER_FOCUSED));
        let date = move || lang.locale().date(value.get());
        let face = match self.label {
            Some(name) => face.cursor(Cursor::Pointer).label(name).value(date),
            None => face.cursor(Cursor::Pointer).label(date),
        };
        let face = match self.test_id {
            Some(id) => face.test_id(id),
            None => face,
        };
        // A button that opens the calendar: while it is open the focus is in it.
        let face = disclose::head(face.node_ref(&opener), open);
        let face = face.child(icon(icons::CALENDAR).size(14.0).color(token::TEXT_2));
        let face = face.child(text(move || said.locale().date(value.get())).ellipsis());
        // A day chosen closes the calendar.
        let days = bare_popover(open, &opener, move || month(value, move || open.set(false), true));
        crate::layout::holder(div().shrink(0.0), None).child(face).child(days).mount(cx)
    }
}
