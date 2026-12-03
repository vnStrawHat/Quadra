//! The dashboard of gui-bench in Quadra (specs/14, "A dashboard that grows"), with the
//! benchmark's command line:
//!
//!     dashboard [--scenario app|list] [--rows N]             the app in a window
//!     dashboard --measure [--scenario app|list] [--rows N]   its probes, without a window

mod controls;
mod list;
mod measure;
mod orders;
mod overview;
mod pages;
mod probes;
mod sidebar;
mod spec;
mod state;
mod style;
mod topbar;

use quadra::{Div, Length, WindowOptions, column, row};
use state::State;

/// What the window shows: the app, or the orders alone in the virtual list.
#[derive(Clone, Copy, PartialEq)]
pub enum Scenario {
    App,
    List,
}

/// The view of a scenario with `rows` orders.
pub fn view(scenario: Scenario, rows: usize) -> Div {
    let state = State::new(rows);
    if scenario == Scenario::List {
        return list::list(state);
    }
    let main = column().grow(1.0).min_width(0.0).child(topbar::topbar(state)).child(pages::content(state));
    row().width(Length::Fill).height(Length::Fill).child(sidebar::sidebar(state)).child(main)
}

pub fn options(scenario: Scenario) -> WindowOptions {
    let title = if scenario == Scenario::App { "gui-bench app" } else { "gui-bench list" };
    WindowOptions::new(title).size(spec::WINDOW.0, spec::WINDOW.1)
}

fn main() -> quadra::Result<()> {
    let (mut scenario, mut rows, mut measured) = (Scenario::App, 100, false);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut at = 0;
    while at < args.len() {
        let (flag, value) = (args[at].as_str(), args.get(at + 1).map(String::as_str));
        at += if flag == "--measure" { 1 } else { 2 };
        match (flag, value) {
            ("--measure", _) => measured = true,
            ("--scenario", Some("app")) => scenario = Scenario::App,
            ("--scenario", Some("list")) => scenario = Scenario::List,
            ("--rows", Some(n)) if n.parse::<usize>().is_ok() => rows = n.parse().unwrap_or(rows),
            _ => {
                eprintln!("usage: dashboard [--measure] [--scenario app|list] [--rows N]");
                std::process::exit(2);
            }
        }
    }
    if measured {
        return measure::run(scenario, rows);
    }
    let mut app = quadra::app()?.theme(style::theme()).keymap(quadra_headless::keymap());
    if std::env::var_os("DASHBOARD_FRAMES").is_some() {
        // What each frame of the window visited and what its passes took.
        app = app.on_presented(|r| {
            eprintln!("frame {:?} {:?} draw {:?} present {:?}", r.stats, r.passes, r.draw, r.present)
        });
    }
    // DASHBOARD_REST=0: a listener is told of every move at once (specs/12), to measure
    // what waiting for them to rest saves.
    let at_once = std::env::var_os("DASHBOARD_REST").is_some_and(|rest| rest == "0");
    let view = move || {
        let root = view(scenario, rows);
        if at_once {
            root.on_mount(|tree, _| tree.set_semantic_rest(std::time::Duration::ZERO))
        } else {
            root
        }
    };
    app.clear_color(style::c(spec::PAGE_BG)).window(options(scenario), view)?.run()
}
