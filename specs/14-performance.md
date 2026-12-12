# 14 — Performance

## Principles

1. **Work follows the change.** What a frame costs depends on what changed, not on what the
   window holds.
2. **Structure before speed.** A budget is first a count of things visited, checked by tests.
   Timings confirm it on real hardware.
3. **Idle is free.** Nothing flagged, nothing drawn, no timer running.
4. **Measured, not assumed.** Every claim here has a test or a bench. A number that was not
   measured is marked as a target.

## Structural budgets

Each row is a test on `FrameStats` (12), in a window that also holds 10,000
unrelated nodes. "Path" means the node and its ancestors up to the layout boundary.

| Change | Bindings | Styled | Laid out | Painted | Uploaded | Mounted |
|---|---|---|---|---|---|---|
| Nothing | 0 | 0 | 0 | 0 | 0 instances, no frame | 0 |
| Pointer moves over plain content | 0 | 0 | 0 | 0 | no frame | 0 |
| Pointer enters a button | 0 | 1 | 0 | 1 | that node's instances | 0 |
| A label's text changes, same size | 1 | 0 | path | 1 | that node's instances | 0 |
| A label's text changes size | 1 | 0 | path and affected siblings | those nodes | their layer | 0 |
| One row of a 10,000-row list changes | 1 | 0 | path | 1 | that node's instances | 0 |
| Scroll plain content | 1: the offset | 0 | 0 | 0 | 0 instances, one layer constant | 0 |
| Scroll plain content past what is painted around the window (07) | 1: the offset | 0 | 0 | the nodes of three viewports | that layer | 0 |
| Scroll a virtual list within realized rows | the list's own | 0 | 0 | 0 | 0 instances, one layer constant | 0 |
| Scroll a virtual list by one row | the list's own and the row's | 0 | 1 row | 1 row | that layer | 0 (recycled) |
| A transform or opacity animation frame | 0 | 0 | 0 | 0 | one layer constant | 0 |
| A colour transition frame | 0 | 1 | 0 | 1 | that node's instances | 0 |
| Caret blink | 0 | 0 | 0 | 1 | that node's instances | 0 |
| Theme change, colours only | 0 | all | 0 | changed | changed layers | 0 |
| A character typed in an input | 1–2 | 0 | path | the input | its instances or layer | 0 |
| One terminal row changes | 0 | 0 | 0 | 1 surface | that row's instances | 0 |

The scroll position is a signal, so scrolling runs the binding that turns it into a layer
offset: that is the one binding of the scroll rows. Past what is painted, the pass looks at
the nodes near the old band and the new one and at each child of a long column once, not at
every node of the page (`FrameStats::nodes_walked`, `tests/culling.rs`). The tests are
`crates/quadra-view/tests/budgets.rs` and `tests/list.rs`; the rows about input, style
variants, themes and the terminal are added as those are built.

The same table, read against the V design: scrolling prepainted and painted the window; a text
change rendered and laid out its whole view; hover was a special patch path.

## Time and memory budgets

These budgets are the floor, and Quadra's own last measurements (`docs/benchmarks.md`) the
baseline: a change must not make them slower.

| Scenario | Budget |
|---|---|
| Idle with no caret | 0 frames, 0% CPU |
| Hover across a grid of 1,000 buttons | < 0.3 ms main-thread CPU per frame |
| Typing in an input inside a large window | < 1 ms |
| Scrolling a 1,000,000-row table | < 1.5 ms |
| Window resize of the gallery, full relayout | < 6 ms |
| Full first build of the gallery | < 10 ms |
| Startup to first presented frame | < 150 ms |
| Input to present | ≤ 1 frame plus compositor |
| Memory, gallery working set | < 80 MB |
| Memory, a terminal with one idle session in the gallery (private working set / commit) | < 25 MB / < 80 MB |

Targets, to be confirmed or revised with measurements at the end of phase R1:

| Scenario | Target |
|---|---|
| Hover across a grid of 1,000 buttons | < 0.05 ms |
| Scrolling plain content, any size | < 0.1 ms of CPU outside the driver |
| Memory per plain node (box with a style) | < 300 bytes |
| Memory per binding | < 100 bytes |
| Release binary of the counter | < 3 MB |
| Release binary of the gallery | < 6 MB |

## Terminal throughput

A terminal is measured the way a known fire demo stresses one (its source is read, never
built; the user's choice, 2026-11-15): `bench/doomfire` is that demo written again in Rust.
Each frame is the whole screen at two fire pixels a cell: `▀` with its foreground (the upper
pixel) and background (the lower) as 256-colour SGR written only when they change from the
cell before, a row ended by `CSI 0K CSI 1E CSI 1G`, the frame started by `CSI 1;1H` and the
first colours; about 180 KB at 200 by 50. The fire spreads up from a white last row by the
demo's own rule (a random step of 0 to 3, the heat less 0 or 1). One write a frame through
`WriteConsoleA` on the console's UTF-8 code page, then a status line: `mem: <min> min / <avg>
avg / <max> max [ <fps> fps ]`. Its fps is frames written over seconds since the first: what
the terminal takes in as the writer sees it, the console host between them included. Bands:
5 fps or fewer very poor, 24 or fewer poor, 100 or more great.

Two numbers here, each with `doomfire --seconds N --out FILE` (it ends after N seconds and
writes `<cols>x<rows> <frames> frames <fps> fps <bytes> bytes a frame`):

- **Feed**: `doomfire-feed`, the frames fed straight to a `quadra-term` session's `Feeder`
  with no console and no window: the engine's ceiling.
- **Reference**: the same program in another terminal, by hand.

A third, **OneTerm**, is the app's release build in a real window running `doomfire` in a
space through the pseudo console, 1440 by 900. It was taken here by `tools/doomfire.sh`
until 2026-12-03; the app is in its own repository now (specs/00, "Where OneTerm lives"),
and the number is taken there, with the Quadra that repository names.

The goal is the best fps there is: OneTerm's is to come as near the feed's as the console host
lets it, and never below the poor band. A fourth number, `doomfire-conpty`, is that host's
own ceiling: the demo through the pseudo console with its output read and dropped. OneTerm
ships a newer host than the system's (specs/01, R15): OneTerm's `scripts/conpty.sh` puts it beside the
binaries, and every number of OneTerm is taken with it. `tools/doomfire.sh` runs that script
where `tools/oneterm.sh` has fetched the app (`.tmp/oneterm-check`), and says so when it
measures the system's host instead.

## Baselines

Quadra's numbers are in `docs/benchmarks.md`, each with its date and commit; a change is
measured against the last of them. The V implementation's, measured 2026-11-11 on the
development machine with the comparison bench (`bench/compare`; the scenarios are defined in
`docs/benchmarks-v.md`), are kept as history:

| Scenario | CPU per frame | Peak memory |
|---|---|---|
| list | 0.35 ms | 20.5 MiB |
| grid (600 cells, each changing every frame) | 1.19 ms | 29.8 MiB |
| document (40 paragraphs wrapped to a width changing every frame) | 0.69 ms | 23.5 MiB |

Counter: 46 ms to the first frame, 10.1 MB idle, 1.6 MB binary. Terminal throughput
(`bench/term`): 65, 102 and 350 MB/s on its three workloads.

Phase R1 ports the four scenarios and the runner unchanged. The Rust numbers are recorded
beside these. A scenario that is slower needs an explanation and a decision before phase R2.

Honest expectations, so a surprise is recognized as one:

- **list** and plain scrolling should improve most: they stop doing per-frame work.
- **grid** changes every cell every frame, the worst case for fine-grained updates: 600
  bindings, 600 repaints. It measures the fixed cost per binding and per node repaint. If the
  design loses anywhere, it is here.
- **document** is dominated by line breaking, which is the same work in both designs.
- **Start-up** adds building the reactive graph to mounting; the first build of a large window
  is the cost to watch.
- **Binary size** will be larger than the V build.

## Build time

Build time is a budget because it is paid on every change (01, R17):

| Measure | Target |
|---|---|
| Rebuild and relink an app after a one-line edit in the app | < 10 s |
| Rebuild after a one-line edit in `quadra-design` | < 30 s |
| Clean debug build of the workspace | measured in R0, then fixed as a budget |
| `cargo test` of the framework crates | < 3 min |

Means: no procedural macros; views boxed where placed; thin generic shims over non-generic
functions; crates split along the layers of 02; few dependencies, each with only the features
used (01, R15); build output shared between checkouts by the build tool (00).

## Shipped builds

What ships and what is measured is the `dist` profile: release with fat LTO and one codegen
unit, so the kit, the tree and the text system are optimized as one program and the hot
paths inline across crates. Measured 2026-11-16 against plain release: document 0.725 to
0.648 ms a frame, grid 1.195 to 1.135, the binary 2.84 to 2.77 MB (docs/benchmarks.md). The
gate builds and tests in plain release, which builds far faster; `tools/bench.sh`,
`tools/doomfire.sh` and `tools/package.sh` build in `dist`.

## Costs and their answers

| Cost | Answer |
|---|---|
| Running app code per frame | None: components run once. Bindings run only when a source changed |
| Layout | Results kept on nodes; boundaries stop propagation; caches skip clean subtrees (06) |
| Text | Paragraphs kept on nodes; a width change breaks lines without shaping (08) |
| Emitting instances | Per node, on change; clean subtrees copied or untouched (07) |
| Uploads | A node's range while its count fits the room it keeps; a layer rebuilt uploads what it pushed and what it copied elsewhere, not the span from its first change to its last (07) |
| Painting an editor's lines | A line that shows whole is kept with its text, tokens and row as the instances it was painted with, the gutter's numbers too; painted again as it was, it is copied (13, "Code") |
| Painting a terminal's rows | A row is kept by the engine's id and the stamp of its content, with its classes, link and cursor; it is copied, or moved when the output scrolls |
| Rasterizing a drawing | A fill sums only the box its edges touch; one coverage serves every shape and is laid over in its box; a stroke visits in each row the pixels near it |
| Draw calls | One per layer run; no split on atlas pages |
| Scrolling and transform animation | A layer constant |
| Allocation per frame | None in steady state: no view description, recycled rows, reused scratch buffers |
| Removing nodes | In the frame: the nodes leave the tree and their scopes end. What they held goes back to the allocator after the frame is shown, 8 ms a turn of an idle loop (04, 10): the response to a search that takes 2,990 rows out does not wait for some 220,000 blocks to be returned |
| Allocation when nodes are made | As few blocks as a node's parts need, each made once at the size it ends with: a page that is made and a list that is filtered are this many requests and, when they leave, this many returns. The list of a box's children is handed to the tree as it is; the layout style that says nothing is one, shared; a text's words are kept once, by its paragraph; a paragraph's glyphs, stops, tokens and lines and a text's tiles are sized before they are filled |
| The allocator | Quadra's heap: a block from a page of its size alone, a page filled before the next is begun ("The heap") |
| Memory | Counted glyph tiles and images under budgets; scopes free everything they own |
| Start-up | Precompiled shaders, software device first (without threads of its own, released and trimmed when the hardware's takes over), lazy font fallback, embedded assets |

## The heap

An app of Quadra allocates from Quadra's own heap (`quadra_native_win::Heap`, which the
facade `quadra` declares as the global allocator; specs/01, R15 and R16). The reason is
measured. A row of the dashboard is some hundred blocks, a page of 3,000 rows some 300,000
made and as many returned when it leaves, and what they cost is less the instructions of an
allocator than **where its blocks are**: a node's parts are read together by every pass, so
parts that lie together are a few lines of the cache and parts scattered over 60 MB are a
miss each.

- **A block of up to 4,096 bytes** comes from a page of 64 KB that holds blocks of one size
  only (28 sizes: 16 bytes apart up to 128, then four a doubling, so under a quarter of a
  block is unused). A page is filled before the next one is begun, and a block that is
  freed is the next one its page hands out. What is made together is then together in
  memory, and what is dropped together empties whole pages.
- **An empty page** is spare: the next page any size needs. Sixteen are kept for good; the
  others are the system's again four seconds after they emptied. What a UI drops it often
  makes again at once (a filter set and cleared, a page left and come back to), and memory
  given to the system and taken back is cleared by the system each time; an app that closes
  something large still gives the memory back, a few seconds later. It is looked at when a
  page empties and at every 1,024th block freed, so an app that frees nothing at all keeps
  its spare pages until it does.
- **A larger block**, or one aligned above 16 bytes, is the system's, as before.
- **One lock** for every thread, held for a few instructions: the window's thread is the
  one that allocates. A cache a thread is the answer if an app's other threads ever
  allocate as much.
- It is `unsafe` code in the one crate that may hold it, with a test that has threads
  write, grow, check and free blocks of every size while pages fill, empty and go back.
- It is the facade's feature `heap`, on by default. A program has one global allocator: an
  app that declares its own builds `quadra` with `default-features = false`, or it does not
  link.

What it gives the dashboard at 3,000 rows, measured from outside as the benchmark does
(processor ms until the app rests, the median of five turns, the two builds in turns):

| | The system's heap | Quadra's heap |
|---|---|---|
| A page, there / back | 62 / 62 | 44 / 43 |
| A search typed / cleared | 20 / 51 | 12 / 33 |
| A filter, on / off | 9 / 17 | 7.5 / 14 |

(With the shared styles and the hashers below; the heap alone is some four fifths of
it.) Memory is what it was within what two runs differ by: no header a block, a page's unused
end in exchange.

What was tried on the way, each measured the same way:

- **One list of freed blocks a size, for the whole heap**: no faster than the system's heap
  at all (a page 60 ms). Far fewer instructions, and every block handed out a miss of the
  cache: the list runs through memory freed long ago, in the order it was freed.
- **The system's segment heap**, asked for in the manifest: a page 51 ms, and 8 MB more
  memory at every size. Not taken: it is a trade, and only for an app with a manifest.
- **Giving empty pages back at once** (beyond a quarter of those in use): a search cleared
  41 ms where keeping them for seconds gives 33. The system clears what it gives.

Beside the heap, in the same work:

- **The lowest free slots are taken first.** The two trees keep their nodes in arrays and
  hand a removed node's slot to the next node made. Taken in the order they came free,
  slots scatter what is made together: rows leave a list in no order, a page is buried in
  another order than it was made, and after a few filters and pages a row's neighbours in
  the tree were megabytes apart in memory (a page then cost a fifth more, a search cleared
  a quarter more, than in an app just started). So a tree that had many slots come free
  (256, and an eighth of those it has free) puts them in order before it takes the next:
  the nodes made next are side by side in the order they are made, as in an app just
  started, and a pass that walks them reads memory in order. A few nodes that come and go
  every frame sort nothing.
- **The arrays of nodes grow by a quarter** once they hold 1,024, where a `Vec` doubles
  (`quadra_prim::slots::push_close`): the nodes of the two trees are 256 and 272 bytes, and
  45,000 of them kept room for 65,000. An app of 3,000 rows holds 10 MB less, 3.4 KB a row
  of its 18; making it copies the arrays some times more, once.
- **A node outside the band that only moved is not walked** (07): a list of 3,000 rows
  that is sorted moves every row, and the paint pass walked the 45,000 nodes under them
  to paint the twenty near what shows; it now walks 3,500, and a sort costs a fifth less.
- **Layout styles are shared** (06, "The engine"): the rows of a list say the same nine
  styles over and over, and now hold the same nine blocks: 2.5 KB a row less, and eleven
  blocks a row neither made nor returned.
- **The maps on these paths hash with the fast hasher** (`quadra_prim::FastBuild`): the
  shaped words by text, the ink boxes, the sizes that are watched, the keys of a list being
  reconciled. Their keys are the program's own.
- **A paragraph's caret stops are made when first asked for** (08, "Paragraphs"): text that
  is only read never asks, and holds one list less (16 bytes a character). Neither breaking
  its lines nor painting it without a selection asks: measured by counting calls, every
  text shaped made its stops while the two did (14,374 of 14,374 in a dashboard of 30
  rows; 211 after).
- **A buffer keeps the starts of the two lines asked for last** (13, "Code") until its text
  changes: painting a line of the editor asked where it and the next one start eight times
  over, each a walk down the sums and a look through a piece.
- **A layout node keeps its four answers as numbers** (06): eight a answer and their flags
  in one field, 224 bytes a node where it was 272.
- **The comparison bench has the terminal's scenes**: `terminal` writes a line of output a
  frame, `terminal-fire` every cell of the screen in another colour (`bench/compare`). What
  is left of the second's frame is mostly the engine's (`oneterm-vt`), not Quadra's.

## What a change costs

The point of the design, measured: the bench's `cells` scene fills the window with N numbers,
every one on screen, each in a box of its own colour. A frame changes **one** of them (the one
in the middle, as a clock in a dashboard), **all**
of them, or **rebuilds** the whole grid (`dynamic`: the region is removed and mounted again,
which is what a UI without a retained tree and incremental layout redoes every frame).
`tools/bench.sh incremental` runs N = 600, 2,400 and 9,600 in each mode, without a window, and
prints what a frame laid out, painted and wrote, and the passes' time.

The budget: changing one number costs the same at every N, within the noise: a few nodes laid
out, one painted, a handful of instances, microseconds. Changing all of them grows with N, as
it must; rebuilding grows with N and costs two to three times what changing all of them
does.

## A dashboard that grows

The user's request (2026-12-03): Quadra in the comparison of
[gui-bench](https://github.com/zortax/gui-bench) ("Benchmarking GUI Frameworks",
blog.zortax.de, 2026-12-01), which asks what an interaction costs as an app grows. Its app
is one analytics dashboard from one spec (a sidebar, a top bar with a search, a live switch
and a menu, four metric cards, a bar chart, filters, a table of orders, a page of messages
with wrapping text), with 30, 300, 1,000 and 3,000 orders and messages as real elements
(558 to 33,228 as the spec counts them), and the orders again in a virtual list of 10,000
and 1,000,000 rows.

`bench/dashboard` is that app in Quadra, after the same spec (`src/spec`, the benchmark's
`apps/shared/dashboard.rs` at its commit `09e4a1f`, Apache-2.0, split to this repository's
file size), by the benchmark's rules (its IDIOMS.md): the framework's own parts, the state
its guide teaches, its defaults, no optimization of the app's own. It takes the benchmark's
command line (`dashboard --scenario app|list --rows N`) and opens a window.

**What cannot be the same.** The benchmark measures through a Wayland compositor of its own
on Linux; Quadra runs on Windows. So Quadra is not measured by that harness, on that
machine, nor beside the other frameworks: `dashboard --measure` measures it here, by the
benchmark's definitions, and docs/benchmarks.md sets the numbers beside the published ones
with the machine, the system and these differences named.

- **Response time** is from the input to the finished frame, the wait for the display's
  next refresh left out, as there. Here: the event is given to the app on the headless
  platform (no window, no OS queue), the app draws with the hardware device into a target
  of 1280 by 800, and the clock stops when the GPU has finished that frame
  (`D3d11Renderer::finish`, specs/07). It leaves out what the OS takes to deliver an input
  and to present.
- **The probes** are the benchmark's (`runner/src/dashboard.rs`): the same points, the same
  keys, a second input that brings the state back, both directions of a toggle in one
  sample. A hover takes 3 times 10 samples, the others 3 times 6. Before a probe is timed
  its response is seen once in the pixels of the benchmark's region.
- **Capacity** is the count of elements up to which the 95th percentile stays within a
  frame of 144 Hz (6.94 ms), found between two sizes on log axes; **slope** is the
  milliseconds a thousand elements add to the median, by least squares over the sizes:
  both as the benchmark's plots compute them.
- **Scrolling and the live updates** are not paced by a display here: frames are drawn one
  after another with the benchmark's input (a glide of 800 px/s and a fling from 8,000 px/s
  for a second, four inputs a refresh; four values at 10 Hz and the spinner for two
  seconds), three times each as there, and the share of refreshes without a new frame is
  worked out from what the frames took: a frame that takes k refreshes of 6.94 ms misses
  k - 1. This is a model, not an observation, and it is kind to a slow frame: with a
  display the inputs keep coming while a frame is late.
- **Twice**: to the end of the GPU's work, which is the benchmark's definition, and for the
  CPU alone (`DASHBOARD_GPU=0`), which says what the framework costs apart from the
  machine's GPU.
- **With a listener** (`DASHBOARD_LISTEN=1`): the window is asked for its semantics before
  anything is timed, as a real window is on a machine where something asks (12, "Lazy"), so
  that every frame ends with what the listener is told; what it is told is applied to a
  `Mirror` after each probe, which refuses an update an adapter would. The benchmark has no
  such row: it says what the accessibility pass costs, which the other rows leave out.
  The app in its real window takes `DASHBOARD_REST=0`: its listener is then told of every
  move at once (12, "Moves wait until they rest"), to measure what the wait saves.
- Before anything is timed the window passes the benchmark's layout check: its points show
  the spec's colours, within its tolerance.
- Not measured: startup, idle and memory, which need the benchmark's process sampling, the
  wheel in notches, and the resize storm.

`tools/dashboard.sh` builds the app in the dist profile, runs every size both ways into
`.tmp/bench/dashboard.jsonl` and prints the tables (`tools/dashboard.py`);
`DASHBOARD_FRAMES=1` prints what each frame visited and what its passes took, and
`DASHBOARD_SHOTS=<folder>` saves the app's states as pictures.

Absolute milliseconds do not compare across the two machines; what does is whether a
response stays flat as the app grows, and the slope.

## The benchmark's apps on Windows

The user's request (2026-12-03): the whole of gui-bench on Windows, measured as the original
measures where that can be kept, and Quadra beside egui, Freya, GPUI, gpui-fast and zgui on
this machine. `tools/guibench.sh` builds those five apps of the benchmark as its repository
has them (a scratch copy of the clone in `.cache/gui-bench`, the toolchain and the lock
files it pins, cargo's registry and output under `.cache`; nothing of them is in this
workspace) and `tools/guibench.py` measures them and Quadra's (`bench/dashboard`) the same
way, from outside, one after another.

**What is kept of the original.** The apps unchanged, their command line, the sizes, the
points, the keys, the counts of samples, a second input that brings the state back, and the
measuring from outside the app: every app is a process with a real window, driven and
measured by another process.

**What cannot be kept, and what stands in.**

- *The compositor's clock.* fakeland stamps the input, the commit and the end of the GPU's
  work of the frame that shows the response. On Windows those stamps of another process's
  frames come only from the system's event tracing, which needs elevation: an unattended
  run has none, and does not ask for it. So a response is not timed from outside. What is
  measured is what an interaction **costs the app's process**: the processor time of all
  its threads (`QueryProcessCycleTime`, cycles turned to ms by this machine's rate) from
  the input until the process has been at rest for 150 ms. At rest: no more work in those
  150 ms than twice what the app does idle (some toolkits wake every refresh for nothing;
  the idle is measured first) and 0.05 ms. A response that never rests in 5 s is given up
  and counted (`capped`). The input that brings the state back is measured as well
  (`undo_ms`): hiding and showing, there and back, do not cost the same. This is a cost,
  not a latency: it counts work on every thread, a
  driver's among them, and every frame the input sets off, an animation's too, and what
  the app tells a listener to its accessibility tree (12, "Lazy": on this machine
  something asks every window); the wait for the GPU is not in it.
- *The compositor's input.* Input is posted to the app's window as messages (pointer moves,
  the button, keys, the wheel), not sent through the system as the user's own: a run must
  not take the pointer of a desktop in use, and must run on one that is locked or dark. A
  posted pointer move is taken as a hover only while the real pointer is over the window
  (the toolkits ask the system to tell them when it leaves, and it answers at once), so
  the hover probes need `--pointer`, which puts the real pointer over the window; without
  it they are left out. What the first runs taught, and the harness does:
  - a click and a turn of the wheel bring the pointer from the pixel beside: winit (egui,
    Freya) tells its app of no move to where the pointer was last, and after the leave the
    app has no pointer to place a press by, so a second click at the same point was lost;
  - a key is its down and, 30 ms later, its up: the app's loop makes the character (a
    posted one typed twice), and winit looks for it right behind the down, where an up
    that is already in the queue stands in the way: the key then typed nothing;
  - the click that stops the spinner is repeated until the app rests: an app busy with
    frames can take the move and the leave before the press arrives.
- *The pixels.* The response is looked for in the window's picture (`PrintWindow`), not on
  the screen. A toolkit that presents past the window manager's copy (Vulkan, OpenGL) gives
  a flat picture, and no picture is to be trusted while the display is off; a probe is then
  marked not seen, and its numbers are not verified.
- *A display that refreshes.* What an app draws is paced by the desktop's compositor, and
  with the display off (an unattended night) the compositor makes a refresh or so a second:
  an app's frames then come up to two seconds after the input, in pieces with rests
  between them, and a rest of 150 ms ends a sample before its work, which the next sample
  is charged. The harness counts before each cell how often a second the compositor lets
  through a caller that waits for its next pass (`session`; `DwmFlush`: 60 with the display
  on here, 4 or 5 with it off. The compositor's own count of refreshes moves once a second on
  this system whatever the display does); under
  30 a second a sample is the processor used in the 2 s after the input and
  until the app rests, less its idle, and a probe takes a third of its samples. Such cells
  say what an interaction costs; the scroll and the live updates in them are of a
  compositor that barely refreshes.
- *The fake display.* There is no display of 144 Hz to pace against: a scroll and the live
  updates are driven at 144 inputs a second by the clock and what they cost a second is
  measured; the refreshes missed are not. The wheel turns 9.6 notches in the second, a
  message a refresh; a notch is each toolkit's own distance, so the same messages do not
  scroll every app as far.
- Measured as there: startup (the time to the window and the processor used until the app
  is quiet), memory (the private bytes at each size, and so a row's), the idle processor.

Quadra's own numbers by its harness inside the process ("A dashboard that grows") stay
beside these, as two rows of their own: they time a response, which this does not.

### The benchmark with more apps

The user's request (2026-12-11): the same for github.com/huacnlee/gui-bench, a fork of the
benchmark that holds the commit measured before and adds apps to it, with everything kept as
it is wherever it can be: the way of measuring, the method, the apps. The fork's dashboard
(`apps/shared`), its sizes, its steps and the toolchain it pins are the original's, so
`bench/dashboard` and the method above stand as they are. `tools/guibench.sh` takes the fork
from now on (a clone in `.cache/gui-bench-hl` at the commit the script names, a scratch copy
in `.tmp/gui-bench-hl`) and leaves each app's executable in `.cache/gui-bench-bin`.

**The apps**, built as the fork's `justfile` builds them:

- by cargo, `--release --locked`, with the toolchain the repository pins or the app's own
  (Rune): zgui, gpui-kit, gpui-kit-fast, freya, vizia, floem, iced, egui, dioxus, slint and
  rune, and the editions that are a feature of an app: gpui-kit-tuned, iced-tuned,
  dioxus-skia. An edition is built into the same output folder as its app and copied out,
  not into a folder of its own: the same binary for a third of the disk;
- tauri: its page by npm first (the binary embeds it), then cargo; the web view is the
  system's. A build for Windows asks for the app's icon as an `.ico` file, which the app
  does not have: the scratch copy gains one that holds the app's own picture as it is;
- mygo: by Go with the flags of the app's `build.sh`, for Windows;
- nsh-rs: the app's manifest names its platform crate for Linux and for macOS. The scratch
  copy gains the one for Windows, at the same commit and with the features of the Linux line
  (the run the benchmark publishes), and the line that uses it: the two changes this port
  makes to an app's code. Its lock file gains what that crate asks, so this app alone is
  built without `--locked`, and what it gains is resolved on the day of the build. (And the
  empty `[workspace]` table the other apps have: the copy is inside this repository's
  folder);
- nsh: the TSX app, packaged for Windows by the `nsh` CLI built from NSH's source at the
  commit the benchmark measured (a clone in `.cache/nsh`), as the benchmark's own was. It has
  no command line: the scenario and the rows reach it in the environment, as the benchmark's
  launcher gives them, and the harness gives every app both. The package is a folder: the
  runner the CLI builds for the app, and the app's code beside it;
- not ported: lorelei, flutter and qt. Lorelei's app builds and ends as it starts: the
  framework has no window on Windows yet. The repository has Flutter's runner for Linux and
  for macOS only, so one for Windows would be this port's, not the benchmark's; neither
  Flutter's SDK nor Qt's is on this machine.

Registries, caches and output are under `.cache` (cargo's, npm's, Go's); the toolchains are
outside, as Rust's are (00, Toolchain).

**The user's decision (2026-12-11): the comparison is of the apps that can be measured and
verified on a machine left alone**, its screen locked and its display off: zgui, gpui-kit
with its two editions, nsh, nsh-rs, mygo and rune, beside Quadra. Left out, beside the
three that are not ported: tauri, iced with its edition and freya, then vizia, floem, slint,
dioxus and egui, whose windows give no picture, or an old one, while the display is off, so
that nothing says their responses were seen, and last dioxus-skia. The script still builds
and measures all of them by name. What the dry runs found of two of them stands for whoever
measures them: iced took no posted click with the real pointer elsewhere (with the pointer
over its window, `--pointer`, it was not tried), and tauri no wheel under a locked screen
(with the screen open it was not tried).

**What the harness does for them**, the same for every app:

- *An app is its processes.* What an interaction costs, the memory and the idle are summed
  over the process the harness starts and every process that one starts, found again before
  each probe and while the app comes up: an app that draws in other processes is charged
  what they do. `processes` in a cell's startup says how many. Such an app is still
  starting some of them in its first seconds, so the idle is the median of five seconds,
  one by one, not the mean of three.
- *Input goes to the window that takes it.* A toolkit may take its input in a child of the
  app's window (one that fills it, or one some levels down): a pointer message is
  posted to the topmost child that has the point, in its area and in its shape where it has
  one, and a key to where the last click went.
- *The window is above the others*, without being made the active one: an app under
  another window may draw nothing. And the wheel may go to the window under the point on the
  screen, whatever window the message was posted to: under a locked screen, whose window is
  over everything, it then reaches no app. A cell says whether the window at the middle of
  the app's was the app's (`covered`), and the tables count the cells where it was not; the
  system's own word for a locked session did not tell here (the input desktop read
  `Default` while the screen was locked).
- *A menu in a window of its own.* The benchmark watches for the menu's own surface where an
  app opens one, holds it open for half a second and closes it with Escape, since nothing in
  the main window's picture changes. Here the same: where the click opens a new window of
  the app, the response is seen when that window appears and is gone again after Escape, and
  the click's cost is the processor used in the half second the menu is open (an app with
  its menu open may not rest), Escape's the cost until the app rests.
- *The picture comes back, but for a pixel or two.* An app may not draw the same picture
  twice to the last pixel, so the state has come back when its region differs from the one
  before by no more than two pixels' worth of bits.
- *The executable's size*, as built, beside startup: the benchmark records it.
- *The benchmark's flags.* An app's flags in the benchmark hold here as there, and the
  tables say so: NSH's two apps carry `culling`, and the benchmark does not rank their `app`
  results against the others'. (Their memory is the same at 30 rows and at 3000 here too.)

## Tooling

- `FrameStats` and pass timings in every build; the frame HUD in debug builds (12).
- Micro-benches per crate (reactive propagation, layout, paragraph, display-list repaint).
- The comparison bench (`bench/compare`) with its outside-the-process runner (`bench/runner`),
  unchanged in method so numbers stay comparable over time and across the frameworks it
  measures (docs/benchmarks.md, "Method").
- The dashboard of gui-bench (`bench/dashboard`, `tools/dashboard.sh`): what an interaction
  costs as an app grows ("A dashboard that grows").
- A memory probe that reports arena sizes, atlas use and layer buffers.
- Bench results are recorded in `docs/benchmarks.md` with the date and the commit.
