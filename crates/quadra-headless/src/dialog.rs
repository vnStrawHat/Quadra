//! The dialog (specs/17, "The components"): a question the user answers before going on, in a
//! popup (`popup`) under the top of the window or along an edge of it. Its cross, Escape and a
//! press outside give it up; an answer does what it does and closes it. The look gives the
//! page, the cross and the buttons of the answers.

use std::rc::Rc;

use quadra_reactive::Signal;
use quadra_tree::Role;
use quadra_view::Div;

use crate::popup::Shown;

/// The page of a dialog on its face: a dialog to a reader, named by its title.
pub fn page(face: Div, title: impl Into<String>) -> Div {
    face.role(Role::Dialog).label(title.into())
}

/// The cross of a dialog on its face: a button named "Close" that gives the dialog up, as
/// Escape and a press outside do (`open`: its signal, or what closes it when that asks first).
pub fn close(face: Div, open: impl Into<Shown>) -> Div {
    let close = open.into().close;
    face.role(Role::Button).label("Close").on_click(move |_| close())
}

/// What an answer does: `act`, then the dialog closes (unless `act` closed what it was of).
pub fn answer(open: Signal<bool>, act: Rc<dyn Fn()>) -> impl Fn() + 'static {
    move || {
        act();
        open.try_set(false);
    }
}
