//! `--measure`: the app without a window, and what times its probes (specs/14, "A dashboard
//! that grows"). The platform is the headless one, so an input is given to the app with no
//! OS queue between; the device is the hardware's, drawing into a target of the window's
//! size; a response ends when the GPU has finished its frame (`D3d11Renderer::finish`).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use quadra_app::{App, AppError};
use quadra_native_win::{D3d11Renderer, DirectWrite};
use quadra_platform::{HeadlessPlatform, Mods, MouseButton, PlatformEvent, PointerKind, WindowId};
use quadra_render::{Pixels, Renderer};

use crate::{Scenario, probes, spec, style};

/// The app under measure.
pub struct Rig {
    pub platform: HeadlessPlatform,
    pub app: App<D3d11Renderer>,
    pub window: WindowId,
    scenario: Scenario,
    /// Whether a response ends with the GPU's work: not with `DASHBOARD_GPU=0`, which
    /// gives what a response costs the CPU alone.
    gpu: bool,
    /// With `DASHBOARD_LISTEN`, what a listener to the window's semantics holds: every
    /// frame then ends with what it is told, as with assistive technology running.
    listener: Option<RefCell<quadra_tree::Mirror>>,
    /// Beside each timed response: what dropping the nodes its frame removed took after it.
    after: RefCell<Vec<f64>>,
}

/// A region of the window, in pixels: left, top, width, height.
pub type Roi = (i32, i32, i32, i32);

impl Rig {
    fn new(scenario: Scenario, rows: usize) -> quadra::Result<Rig> {
        let platform = HeadlessPlatform::new();
        let text = DirectWrite::new().map_err(AppError::Text)?;
        let renderer = D3d11Renderer::new(false)?;
        assert!(!renderer.is_software(), "the probes need the hardware device");
        let app = App::with(Rc::new(platform.clone()), renderer, Box::new(text));
        let mut app = app.theme(style::theme()).keymap(quadra_headless::keymap());
        app = app.clear_color(style::c(spec::PAGE_BG));
        if std::env::var_os("DASHBOARD_FRAMES").is_some() {
            // What each frame visited, what its passes took and what it cost the GPU by the
            // renderer's own timestamps (a few frames late), to see where a response goes.
            app.renderer.measure_gpu(true);
            app = app.on_presented(|r| {
                eprintln!("frame {:?} {:?} draw {:?} {:?}", r.stats, r.passes, r.draw, r.render)
            });
        }
        let window = app.open_window(crate::options(scenario), move || crate::view(scenario, rows))?;
        let gpu = std::env::var_os("DASHBOARD_GPU").is_none_or(|v| v != "0");
        let listener = std::env::var_os("DASHBOARD_LISTEN").map(|_| RefCell::default());
        let mut rig = Rig { platform, app, window, scenario, gpu, listener, after: RefCell::default() };
        rig.settle();
        if rig.listener.is_some() {
            rig.push(PlatformEvent::SemanticsWanted);
            rig.settle();
        }
        Ok(rig)
    }

    /// Turns of the loop until nothing is left to do, then the wait for the GPU, so that
    /// no frame of before is still being drawn when the next input is timed. Returns how
    /// many turns did something.
    pub fn settle(&mut self) -> u32 {
        let mut turns = 0;
        while turns < 64 && self.platform.step(&mut self.app) {
            turns += 1;
        }
        self.finish();
        turns
    }

    /// The clock moved on, with the frames that come due, to the end of the GPU's work.
    pub fn advance(&mut self, by: Duration) {
        self.platform.advance(by, &mut self.app);
        self.finish();
    }

    fn finish(&mut self) {
        if self.gpu {
            self.app.renderer.finish();
        }
    }

    /// The colour of a pixel of what the window shows, `0xrrggbb`.
    pub fn pixel(&mut self, x: i32, y: i32) -> u32 {
        let rgba = self.region((x, y, 1, 1));
        u32::from_be_bytes([0, rgba[0], rgba[1], rgba[2]])
    }

    pub fn push(&self, event: PlatformEvent) {
        self.platform.push(self.window, event);
    }

    pub fn pointer(&self, kind: PointerKind, button: MouseButton, at: (i32, i32)) {
        let at = quadra::Point::new(at.0 as f32, at.1 as f32);
        self.push(PlatformEvent::Pointer { kind, button, at, mods: Mods::NONE });
    }

    /// What the window shows: reading it waits for the GPU to finish the frame.
    pub fn pixels(&mut self) -> Pixels {
        self.app.read_pixels(self.window).expect("the window is drawn offscreen")
    }

    /// The bytes of a region of what the window shows.
    pub fn region(&mut self, (x, y, w, h): Roi) -> Vec<u8> {
        let pixels = self.pixels();
        let wide = pixels.size.width as usize;
        let rows =
            (y.max(0) as usize..(y + h).max(0) as usize).filter(|row| *row < pixels.size.height as usize);
        let line = |row: usize| {
            let (from, to) =
                ((row * wide + x.max(0) as usize) * 4, (row * wide + ((x + w) as usize).min(wide)) * 4);
            pixels.rgba[from..to].to_vec()
        };
        rows.flat_map(line).collect()
    }

    /// The milliseconds from `input` to its finished frame: the input is given, the loop runs
    /// until it is quiet, and the GPU is waited for.
    pub fn timed(&mut self, input: impl FnOnce(&Rig)) -> f64 {
        let start = Instant::now();
        input(self);
        self.settle();
        let ms = start.elapsed().as_secs_f64() * 1e3;
        // What the frame removed is dropped on a timer's turns, after the response: timed
        // apart, and done before the next input is timed.
        let start = Instant::now();
        while self.app.tree(self.window).is_some_and(|tree| tree.unburied() > 0) {
            self.advance(Duration::from_millis(1));
        }
        self.after.borrow_mut().push(start.elapsed().as_secs_f64() * 1e3);
        ms
    }

    /// With `DASHBOARD_SHOTS=<folder>`, saves what the window shows as `<name>.raw`: the width
    /// and the height as two u32, then RGBA.
    pub fn shot(&mut self, name: &str) {
        let Some(folder) = std::env::var_os("DASHBOARD_SHOTS") else { return };
        let pixels = self.pixels();
        let mut bytes = pixels.size.width.to_le_bytes().to_vec();
        bytes.extend(pixels.size.height.to_le_bytes());
        bytes.extend(&pixels.rgba);
        let path = std::path::Path::new(&folder).join(format!("{name}.raw"));
        std::fs::write(&path, bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    }

    /// How many nodes the window's tree holds.
    pub fn nodes(&self) -> usize {
        self.app.tree(self.window).map_or(0, |tree| tree.len())
    }
}

/// Prints a probe's samples as a line of JSON.
pub fn say(probe: &str, rig: &Rig, rows: usize, ms: &[f64]) {
    if std::env::var_os("DASHBOARD_FRAMES").is_some() {
        eprintln!("said {probe}"); // which probe the frames above were of
    }
    if let Some(listener) = &rig.listener {
        // What the probe told the listener adds up to a tree an adapter accepts.
        for update in rig.platform.take_semantics(rig.window) {
            listener.borrow_mut().apply(update).expect("an update a listener can take");
        }
    }
    let list: Vec<String> = ms.iter().map(|ms| format!("{ms:.3}")).collect();
    let after: Vec<String> = rig.after.take().iter().map(|ms| format!("{ms:.3}")).collect();
    let scenario = if rig.scenario == Scenario::App { "app" } else { "list" };
    // The spec counts the elements of the app; the list is counted by its rows.
    let elements = if rig.scenario == Scenario::App { spec::elements(rows) } else { rows };
    println!(
        "{{\"scenario\":\"{scenario}\",\"probe\":\"{probe}\",\"gpu\":{},\"rows\":{rows},\"elements\":{elements},\"nodes\":{},\"ms\":[{}],\"after_ms\":[{}]}}",
        rig.gpu,
        rig.nodes(),
        list.join(","),
        after.join(",")
    );
}

pub fn run(scenario: Scenario, rows: usize) -> quadra::Result<()> {
    let mut rig = Rig::new(scenario, rows)?;
    match scenario {
        Scenario::App => probes::app(&mut rig, rows),
        Scenario::List => probes::list(&mut rig, rows),
    }
    Ok(())
}
