//! Quadra's terminal (specs/18): a session over the terminal engine, the view of its grid,
//! and the input that goes back to the program. The transport is the app's: a pseudo console
//! (`quadra-shell`), a network channel, or `echo()`.

mod actions;
mod bar;
mod clip;
mod contrast;
mod drawn;
mod feed;
mod find;
mod focus;
mod gutter;
mod highlight;
mod images;
mod ime;
mod input;
mod kept;
mod keys;
mod line;
mod link;
mod link_rows;
mod log;
mod look;
mod notify;
mod paint;
mod pointer;
#[cfg(feature = "pty")]
mod pty;
mod session;
mod shape;
mod status;
mod view;
mod widget;

/// The engine, for the types a session's API names.
pub use oneterm_vt as vt;
#[cfg(feature = "pty")]
pub use pty::{Pty, PtyOptions};

pub use actions::TermSettings;
pub use actions::echo;
pub use bar::Scroll;
pub use contrast::{contrast_ratio, with_contrast};
pub use feed::Feeder;
pub use find::FindQuery;
pub use highlight::{Highlight, ShellProfile};
pub use input::Input;
pub use keys::{TERMINAL_CONTEXT, TermCommand, bind_keys};
pub use line::CommandLine;
pub use link::TermLink;
pub use look::{TermColors, TermLook};
pub use notify::Notice;
pub use session::{Link, Session};
pub use status::ProgramState;
pub use view::{Terminal, terminal};
pub use widget::TerminalWidget;
