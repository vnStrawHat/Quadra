# Benchmarks

Quadra's measurements, newest first, each with its date and the commit it was taken on: the
baseline of specs/14, a change measured against the last of them. The V implementation's
numbers are in [benchmarks-v.md](benchmarks-v.md), kept as history (since 2026-11-16 Quadra is
no port of it).

Machine: the development machine (the one of benchmarks-v.md). Until 2026-11-16 the numbers are
of the release profile at cargo's defaults; from then, of the dist profile (release with fat
LTO and one codegen unit, specs/14, "Shipped builds").

## Method

Four small apps that other GPU UI frameworks publish numbers for, written for Quadra with the
same text (the same word generator and cell values), window sizes and frame recording
(`bench/compare`). A runner starts each app and measures the whole process from outside,
driver threads included (`bench/runner`).

| Scene | Window | What it does |
|---|---|---|
| `counter` | 360×260 | A number and three buttons, then nothing: startup, memory and CPU at rest |
| `list` | 800×600 | A virtual list of 100 000 rows of three texts, scrolling 8 px a frame |
| `cells` | 800×600 | `BENCH_CELLS` numbers (600) all on screen; `BENCH_CHANGE` says what a frame changes: `one`, `all`, or `rebuild` the grid (specs/14, "What a change costs"); headless only, by `tools/bench.sh incremental` |
| `grid` | 800×600 | 600 cells, each with its own background and a number changing every frame |
| `document` | 800×600 | 40 paragraphs (about 20 000 characters) wrapped to a width changing every frame |

```sh
tools/bench.sh compare [runs]   # both release binaries, then the runner: .tmp/bench/compare.json
target/dist/run.exe -runs 3 -out .tmp/bench/compare.json quadra=target/dist/compare.exe [other=app.exe ...]
```

Each scene runs `-runs` times (5 by default, 3 from `tools/bench.sh`), the apps taking turns,
and results are medians (the JSON has the lowest and highest too). Before the rounds each app
starts the counter once, unmeasured, so the first measured start is no cold read of the disk.
The first 120 frames are not measured, then 600 are. Measured:
- **CPU per frame**: the process's cycle count over the measured frames
  (`QueryProcessCycleTime`), converted to time with the cycle counter's rate, which the runner
  measures once at start against the wall clock (GetProcessTimes counts whole 15.6 ms ticks,
  too coarse). GPU work is not included. While it waits for the app's lines the runner spins on
  one core, as the first runner did: that holds the processor's clock up, and a blocking wait
  roughly doubles every scene's cycles, so it stays.
- **Peak memory**: the highest private working set, sampled every 10 ms (Task Manager's
  "Memory" column).
- **Idle memory and CPU** of the counter, 5 to 10 seconds after its first frame.
- **Startup**: from starting the process until its first frame is presented and its window
  is visible, whichever comes last.
- **Frame intervals** (p50, p99), from the app.

Other apps can be measured on the same machine by passing them to the runner; each takes
the scene as its first argument and prints `ready` (the counter's first frame), `start` and
`done {...}` like `bench/compare/src/recorder.rs`. The runner prints each round's measures to
standard error and a table of the medians to standard output. `tools/bench.sh <scene>..`
runs scenes without a window instead and prints what a frame did and each pass's time.

## 2026-12-03 — the dashboard of gui-bench (on 614ebef7 plus this commit)

The user's request: Quadra in the comparison of
[gui-bench](https://github.com/zortax/gui-bench) ("Benchmarking GUI Frameworks",
blog.zortax.de, 2026-12-01). What is measured and how: specs/14, "A dashboard that grows".
In short: the benchmark's dashboard written in Quadra from the benchmark's spec
(`bench/dashboard`), its probes at its points with its counts of samples, a response timed
from the input to the end of the GPU's work, capacity and slope computed as its plots do.
`tools/dashboard.sh` takes the numbers; these are its third run of the day (the two before
agree, but for one outlier of 566 ms in the second).

**Not the benchmark's harness, nor its machine.** Its harness is a Wayland compositor on
Linux and Quadra runs on Windows, so Quadra was measured here, in its own process, on the
headless platform with the hardware device: no OS input queue and no present are in a
response, and the refreshes missed are worked out from frame times, not observed. The
published numbers are of an i9-13900K with an RTX 3080 Ti; these are of this machine, an
i7-12700 with its integrated UHD Graphics 770, on Windows 11. Milliseconds do not compare
across the two; whether a response stays flat as the app grows, and its slope, do.

**The wait for the GPU is most of a small response here.** The machine's one adapter today
is the integrated one (the RTX 3050 of the entries of November is not in it). The smallest
response is 2.4 to 2.5 ms at every size with a CPU's part under 0.05 ms: the rest is the
wait for the GPU (2.3 to 2.5 ms a frame by the timestamps of `measure_gpu` too). Two things
are seen only in that wait and are not explained here. About one frame in a hundred takes
some 10 ms, at every size, the list of 287 nodes included. And some frames wait longer at
the larger sizes with the same small CPU part and the same counts of instances drawn and
uploaded: the menu at 3,000 rows 4.3 ms, a key on the messages page 3.1 to 4.8 ms from 300
messages on, a refresh of the live updates 2.6 to 5.2 ms by round at 3,000 rows. So every
number is given twice: to the end of the GPU's work, the benchmark's definition, and for
the CPU alone, which is no number of the benchmark's and is here to tell the framework from
the adapter.

**How the app is written** (the benchmark's rules: the framework's parts, its guide's
state, its defaults, no optimization of the app's own): signals for the state; the orders
a keyed `each` over the rows that pass the filters; a page mounted by `dynamic` when its
nav item is chosen; hover colours by `.hover`; the search a `text_input`; the content a
`scroll`; the list scenario a `uniform_list`; the spinner a `timeline` that turns forever
and the live values an `interval`. The switch, the checkbox, the buttons and the menu are
the headless crate's with the spec's look written by hand (as `examples/plain` does), since
the spec fixes the look and the kit's is another; the spec's two shadows are the theme's
two levels. A row is 15 nodes where the spec counts 11 elements.

### Quadra by size

Elements as the spec counts them (Quadra's nodes): 558 (743), 3.5k (4,793), 11k (15,293),
33k (45,293). Median (95th percentile) in ms; capacity is where the 95th percentile crosses
6.94 ms.

To the end of the GPU's work:

| Probe | 558 | 3.5k | 11k | 33k | Slope ms/1k | Capacity at 144 Hz |
|---|---|---|---|---|---|---|
| Hover row | 2.5 (2.6) | 2.7 (2.9) | 3.1 (3.7) | 6.6 (8.3) | 0.13 | 26k |
| Hover nav | 2.5 (4.4) | 2.6 (3.5) | 2.6 (3.1) | 2.5 (3.8) | < 0.01 | ≥ 33k |
| Type | 2.5 (2.5) | 3.1 (3.7) | 4.8 (8.8) | 4.8 (4.9) | 0.06 | 8.2k |
| Toggle | 2.9 (3.0) | 3.4 (3.7) | 4.2 (4.7) | 11.8 (13.5) | 0.28 | 17k |
| Menu | 2.6 (2.9) | 2.8 (3.5) | 2.8 (3.2) | 4.3 (4.4) | 0.05 | ≥ 33k |
| Sort | 2.8 (3.0) | 4.0 (4.6) | 5.8 (7.1) | 21.5 (26.2) | 0.58 | 11k |
| Filter | 3.0 (3.2) | 4.5 (5.4) | 7.5 (9.2) | 23.9 (29.5) | 0.65 | 6.1k |
| Search | 2.3 (3.4) | 4.0 (7.9) | 8.6 (21.7) | 45.0 (64.4) | 1.35 | 2.7k |
| Messages | 3.8 (4.3) | 9.1 (10.0) | 26.5 (28.8) | 67.9 (81.2) | 1.97 | 1.6k |
| Overview | 4.1 (4.3) | 9.5 (10.3) | 24.2 (27.8) | 64.3 (70.8) | 1.84 | 1.5k |

The CPU alone:

| Probe | 558 | 3.5k | 11k | 33k | Slope ms/1k | Capacity at 144 Hz |
|---|---|---|---|---|---|---|
| Hover row | 0.0 (0.0) | 0.2 (0.3) | 0.6 (0.9) | 3.9 (5.9) | 0.12 | ≥ 33k |
| Hover nav | 0.0 (0.0) | 0.0 (0.0) | 0.0 (0.0) | 0.0 (0.0) | < 0.01 | ≥ 33k |
| Type | 0.0 (0.0) | 0.0 (0.0) | 0.0 (0.0) | 0.0 (0.0) | < 0.01 | ≥ 33k |
| Toggle | 0.1 (0.2) | 0.4 (0.4) | 1.2 (1.7) | 8.2 (9.2) | 0.26 | 28k |
| Menu | 0.0 (0.1) | 0.0 (0.1) | 0.0 (0.1) | 0.0 (0.1) | < 0.01 | ≥ 33k |
| Sort | 0.1 (0.2) | 0.5 (0.7) | 2.1 (2.7) | 15.4 (17.3) | 0.49 | 19k |
| Filter | 0.2 (0.2) | 1.1 (1.6) | 3.6 (6.2) | 18.4 (25.7) | 0.57 | 12k |
| Search | 0.2 (0.5) | 1.2 (4.1) | 4.3 (15.7) | 19.4 (62.1) | 0.60 | 5.6k |
| Messages | 0.7 (0.9) | 5.3 (6.1) | 18.1 (22.9) | 61.2 (63.9) | 1.87 | 3.9k |
| Overview | 0.8 (1.0) | 4.7 (5.0) | 16.9 (18.6) | 58.9 (64.0) | 1.80 | 4.7k |

A search has two ways of unlike cost, so its pooled median falls on either (45.0 here, 24.8
in the run before): at 33k the letter that hides every order takes 22.2 ms (17.6 the CPU
alone) and the backspace that brings them back 61.6 ms (55.9). A filter at 33k: 20.3 ms to
hide a status, 28.8 ms to show it. A sort: 20.8 ms and 22.1 ms.

Refreshes without a new frame at 144 Hz, worked out from the frames' times (the median of
three rounds):

| | 558 | 3.5k | 11k | 33k | Holds 144 Hz up to |
|---|---|---|---|---|---|
| Glide, with the GPU | – | 1.4 % | 6.5 % | 75.5 % | < 3.5k |
| Fling, with the GPU | – | 1.4 % | 51.5 % | 75.5 % | < 3.5k |
| Live, with the GPU | 1.0 % | 1.0 % | 1.0 % | 1.0 % | < 558 |
| Glide, the CPU alone | – | 0.0 % | 0.0 % | 66.7 % | 11k |
| Fling, the CPU alone | – | 0.0 % | 0.0 % | 67.1 % | 11k |
| Live, the CPU alone | 0.0 % | 0.0 % | 0.0 % | 0.0 % | ≥ 33k |

The 1 % with the GPU is the frame in a hundred named above, the same at every size: it is
over the benchmark's limit of 1 % by a frame or two, which is why "holds up to" reads so low
there (and in the capacity table below, marked \*): it says nothing of how Quadra scales. A
refresh of the live updates in which a timer fires is two frames here (the headless clock
steps after a timer and at the end), some 20 of 288.

The virtual list (287 nodes at either count): a hover 1.9 ms with the GPU and under 0.05 ms
the CPU alone at 10,000 and at 1,000,000 rows; a glide and a fling miss 0.7 % with the GPU
(the frame in a hundred) and nothing for the CPU alone; a sort of 1,000,000 rows takes 25.6 ms, of which
23 are the spec's own sort of the data, and 3.3 ms back.

### Beside the published numbers

The other rows are the article's, of its machine; Quadra's are of this one. Read the
caveats above before reading across.

Hover of an order row, and the glide:

| Framework | Hover at 3.5k ms | at 33k ms | Slope ms/1k | Glide missed at 300 / 1,000 / 3,000 rows |
|---|---|---|---|---|
| **Quadra, with the integrated GPU** | 2.7 | 6.6 | 0.13 | 1 / 7 / 76 % |
| *Quadra, the CPU alone (beside the benchmark)* | 0.2 | 3.9 | 0.12 | 0 / 0 / 67 % |
| zgui | 0.8 | 1.7 | 0.03 | 0 / 0 / 0 % |
| Iced | 1.4 | 3.2 | 0.06 | 0 / 0 / 0 % |
| Freya | 1.9 | 5.1 | 0.11 | 0 / 0 / – |
| Tauri + Solid | 3.1 | 4.3 | 0.03 | 25 / 28 / 26 % |
| Floem | 2.7 | 7.6 | 0.16 | 0 / 44 / 80 % |
| Dioxus Native | 3.6 | 10.8 | 0.24 | 0 / 0 / 31 % |
| egui | 4.0 | 25.4 | 0.72 | 0 / 50 / 75 % |
| GPUI (gpui-fast) | 6.4 | 55.5 | 1.64 | 15 / 67 / 89 % |
| GPUI | 11.7 | 118.9 | 3.57 | 50 / 83 / 94 % |
| Vizia | 17.4 | 182.0 | 5.50 | 93 / – / – |

Capacity at 144 Hz, in elements:

| Framework | Hover row | Hover nav | Type | Toggle | Menu | Sort | Filter | Search | Messages | Overview | Glide | Fling | Live |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **Quadra, with the integrated GPU** | 26k | ≥ 33k | 8.2k | 17k | ≥ 33k | 11k | 6.1k | 2.7k | 1.6k | 1.5k | < 3.5k\* | < 3.5k\* | < 558\* |
| *Quadra, the CPU alone (beside the benchmark)* | ≥ 33k | ≥ 33k | ≥ 33k | 28k | ≥ 33k | 19k | 12k | 5.6k | 3.9k | 4.7k | 11k | 11k | ≥ 33k |
| zgui | ≥ 33k | ≥ 33k | ≥ 33k | 8.5k | < 558 | 13k | 2.1k | 828 | < 558 | < 558 | ≥ 33k | ≥ 33k | ≥ 33k |
| Iced | ≥ 33k | ≥ 33k | 16k | 13k | 4.1k | < 558 | 5.3k | 6.3k | < 558 | < 558 | ≥ 33k | ≥ 33k | 11k |
| Iced (lazy) | ≥ 33k | ≥ 33k | 27k | 20k | 1.3k | < 558 | 4.6k | 6.5k | 2k | < 558 | ≥ 33k | ≥ 33k | ≥ 33k |
| Freya | ≥ 33k | ≥ 33k | 9.3k | 17k | < 558 | 6.3k | 2k | 910 | < 558 | < 558 | ≥ 11k | ≥ 11k | ≥ 11k |
| Tauri + Solid | ≥ 33k | ≥ 33k | < 558 | 9.2k | ≥ 33k | < 558 | < 558 | < 558 | < 558 | < 558 | < 3.5k | < 3.5k | < 558 |
| Floem | 15k | 20k | < 558 | < 558 | < 558 | < 558 | < 558 | < 558 | < 558 | < 558 | 3.5k | 3.5k | 3.5k |
| Dioxus | 16k | 16k | 13k | < 558 | < 558 | < 558 | < 558 | 862 | < 558 | < 558 | 11k | 11k | 11k |
| egui | 6.3k | 5.6k | < 558 | 1.9k | < 558 | 1.8k | < 558 | 3.2k | < 558 | < 558 | 3.5k | 3.5k | 3.5k |
| GPUI (fast) | 3.6k | ≥ 33k | ≥ 33k | 1.9k | 2.8k | 3.1k | 1.8k | 1.5k | 1.1k | 1.1k | < 3.5k | < 3.5k | 558 |
| GPUI | 1.5k | 1.2k | 1.2k | 1.3k | 1.2k | 1.1k | 1k | 1k | < 558 | < 558 | < 3.5k | < 3.5k | < 558 |
| Vizia | 1.1k | 13k | 569 | < 558 | < 558 | < 558 | < 558 | < 558 | < 558 | < 558 | < 3.5k | < 3.5k | < 558 |

What is kept and what is made again:

| Framework | Page switch at 3.5k, there / back ms | Search at 33k, hide all / restore all ms | Sort at 33k ms |
|---|---|---|---|
| **Quadra, with the integrated GPU** | 9.1 / 9.5 | 22 / 62 | 22 |
| *Quadra, the CPU alone (beside the benchmark)* | 5.3 / 4.7 | 18 / 56 | 15 |
| egui | 7 / 8 | 2 / 45 | 26 |
| Iced | 9 / 10 | 12 / 30 | 43 |
| GPUI | 11 / 12 | 8 / 143 | 122 |
| Freya | 18 / 18 | 59 / 2,732 | 32 |
| zgui | 24 / 26 | 36 / 239 | 16 |
| Tauri + Solid | 25 / 25 | 28 / 184 | 186 |
| Dioxus | 26 / 27 | 33 / 195 | 40 |
| Floem | 136 / 127 | 200 / 1,352 | – |

The 1,000,000-row list there: a hover from 0.7 ms (zgui) to 2.8 ms (Tauri), no refresh
missed in a glide. Here: 1.9 ms with the GPU, under 0.05 ms the CPU alone, nothing missed
but the frame in a hundred. Not measured here: startup, idle, memory a row, the resize storm.

### Where Quadra's time goes as the app grows

`DASHBOARD_FRAMES=1` at 3,000 rows (45,293 nodes) splits a response into its frame's passes
and what is outside them:

- **Finding the node under the pointer walks every node.** `Tree::hit` turns back only at
  a node that cuts what it holds; any other is walked whole, since what it holds may reach
  outside it. With every row in one scroll that is the 45,000 nodes for each pointer and
  wheel event, some 4 ms: a hover of a row is 3.9 ms of CPU of which its frame is 1.1 ms; a
  click (a move, a press, a release) on a switch beside the table is 8.2 ms of which its
  frame is 1.1 ms; a refresh of a glide, with its four wheel events, is 28 ms of which its
  frame is 2 ms. This is the whole of the 67 % of refreshes a glide misses at 33k, and of
  the slope of the hover. The hover of a nav item, which is found before the scroll is
  entered, costs the same at every size.
- **The update pass costs 1 to 2 ms at this size when the hover or the scroll moves**, with
  two nodes styled and nothing laid out: something in it goes over the tree.
- **A page switch builds and lays out every node of the page**: at 3,000 rows the update
  takes 21 to 34 ms and the layout 26 to 37 ms (60,000 to 100,000 requests), the paint 2 to
  4 ms. Nothing is kept of a page that is left, which is what `dynamic` says.
- **A filter, a sort and a search** move or make rows in a keyed list: the update 4 to 9
  ms, the layout 1 to 7 ms at 3,000 rows, and the hit test again for the click.
- A hover and a key repaint one or two nodes and write one or two instances at every size:
  the paint and the CPU's part of the draw do not grow.

The first of these is the one to fix first: a bound of what a node and all it holds cover,
kept with the layout, would let the hit test turn back at a node the point is outside.

## 2026-11-16 — document and list slower, found; what a change costs (on 8e8f2a2 and after)

**Where document's and list's time went.** The 2026-11-11 build (4244cf9) and today's, in
the same rounds of the runner: list 0.359 / 0.375 ms, document 0.679 / 0.725. The passes
without a window were the same (document's paint 142 / 149 µs); in a real window, beside a
busy core as the runner keeps one, they were not (paint 143 / 203, draw 75 / 89). Measured
at a dozen commits between (a release build each, the best of three windowed runs):

| Commit | Document paint | Document draw | List update | List draw |
|---|---|---|---|---|
| 4244cf9, the old build | 143 | 75 | 13 | 14 |
| 0b9d555, hover brought up to date before paint | 159 | 76 | 20 | 13 |
| 7815047, the pose of a box and transitions | 179 | 71 | 20 | 14 |
| 7ab7539, formulas laid out and drawn | 191 | 69 | 21 | 13 |
| 313fab4, the GPU's time by timestamp queries | 201 | 98 | 21 | 25 |
| today | 203 | 89 | 21 | 25 |

No one change: steps of 10 to 25 µs across features, in a window only. A guess, not tested:
between two frames 13 ms of other work leave the caches cold, where without a window the
frames follow each other. Two answers, document and list a frame in the runner at each step
(the old build in the same rounds each time: 0.679 to 0.681 and 0.359 to 0.364):

| State | Document | List |
|---|---|---|
| Before (release) | 0.776 ms | 0.389 ms |
| The GPU's time measured only when asked | 0.721 | 0.376 |
| The dist profile | 0.648 | 0.373 |

- **The GPU's time is measured only when asked** (`Renderer::measure_gpu`, specs/07): the
  queries cost every app 15 to 30 µs of draw a frame (document's draw 99 to 79 µs); the bench
  asks with `BENCH_GPU=1`.
- **A dist profile** (fat LTO, one codegen unit, specs/14, "Shipped builds") for what ships
  and is measured: the kit, the tree and the text system optimized as one program. Grid went
  1.195 to 1.135 with it, the binary 2.84 to 2.77 MB; without a window document paints in
  88 µs, not 149. Inlining the glyph path by hand (`#[inline]`) had done nothing.

List stays 4 % over the old build: its update in a window is 7 µs more since hover follows a
list that scrolls under the pointer (0b9d555), which it must.

**What a change costs** (`tools/bench.sh incremental`, the `cells` scene, specs/14): N numbers
on screen, a frame changing the middle one, all of them, or mounting the grid again
(`dynamic`), after 1,200 frames that let the middle number reach its longest.

| Cells | Change | Laid out | Painted | Instances written | Uploaded | µs a frame |
|---|---|---|---|---|---|---|
| 600 | one | 3 | 1 | 6 | 6 | 2 |
| 600 | all | 1,800 | 600 | 3,600 | 4,199 | 486 |
| 600 | rebuild | 2,464 | 1,232 | 4,135 | 4,136 | 1,340 |
| 2,400 | one | 3 | 1 | 6 | 6 | 2 |
| 2,400 | all | 7,202 | 2,402 | 14,402 | 16,799 | 2,141 |
| 2,400 | rebuild | 9,724 | 4,862 | 16,537 | 16,538 | 5,568 |
| 9,600 | one | 3 | 1 | 6 | 6 | 3 |
| 9,600 | all | 28,808 | 9,608 | 57,608 | 67,199 | 11,253 |
| 9,600 | rebuild | 38,644 | 19,322 | 66,145 | 66,146 | 25,306 |

The first run of it found what was not proportional: a number whose digits come and go
changed its node's count of instances, which rebuilt the whole layer and uploaded it (one
number of 9,600, a different one each frame: 103 µs, 12,351 instances uploaded). **A node
keeps its room** now (specs/07): fewer instances than it holds are padded with empty ones, so
the layer is rebuilt only when a node first reaches its longest; a hidden or culled node keeps
none. A different number each frame still rebuilds each time one first grows: the room is
per node. OneTerm's fire demo, which repaints every row every frame, is unchanged by it (six
runs on each side, 576 to 627 fps against 583 to 621).

**The rest, measured again** (the dist profile): the runner, three rounds: list / grid /
document 0.375 / 1.103 / 0.654 ms a frame, p99 13.45 / 13.45 / 13.44 ms, peaks 23.9 / 29.5 /
26.6 MB; the counter starts in 34 ms and holds 11.5 MB; the binary is 2.81 MB. Without a
window: grid 200 / 127 / 145 µs (update / layout / paint), document 2 / 39 / 91, the editor
typing 9 / 0 / 444 (still over the 367 of 2026-11-14: open), scrolling 1 / 0 / 9. The GPU:
42 / 151 / 112 µs. The fire demo: the engine alone 1,129 fps at 200×50 (180 MB/s), the
console host alone 637 to 641 at 147×40 (71.4 MB/s), a OneTerm window 576 to 627 at 143×39
(62 to 68 MB/s).

## 2026-11-16 — every bench again, with the runner in Rust (on fef3e5c)

The numbers the README shows. Machine: i5-12400F, RTX 3050, Windows 11, a 75 Hz display.

**The comparison bench** (`tools/bench.sh compare 3`: the runner, medians of three rounds, real
windows; the runner spins while it waits, Method), against the last full run (2026-11-11, with
the accessibility bridge):

| Measure | 2026-11-11 | Now |
|---|---|---|
| list / grid / document: CPU per frame | 0.36 / 1.26 / 0.68 ms | 0.39 / 1.24 / 0.79 ms |
| list / grid / document: p99 frame interval | 13.44 ms | 13.45 / 13.46 / 13.46 ms (75 Hz: 13.33) |
| list / grid / document: peak memory | 23.2 / 27.8 / 27.5 MB | 23.5 / 30.4 / 27.6 MB |
| counter: startup | 39 ms | 34 ms |
| counter: idle memory | 11.1 MB | 11.4 MB |
| binary size | 1.50 MB | 2.84 MB |

The binary grew with the kit, the code editor, Markdown, charts and the rest the bench app
links (the budget of specs/14 for the counter is 3 MB). Document is 16 % slower and list 8 %;
neither has been looked into yet. Idle CPU read 0.57 to 1.21 ms/s across runs, too noisy to
compare.

**What a frame does** (headless, `BENCH_FRAMES=600 tools/bench.sh <scene>`; the counts are
exact, the times microseconds):

| Scene | Laid out | Painted | Instances written | Update / layout / paint |
|---|---|---|---|---|
| `list`: 100,000 rows, 8 px a frame | 3 | 1 | 9 | 3 / 1 / 2 |
| `grid`: 600 numbers change | 1,800 | 600 | 3,534 | 229 / 134 / 186 |
| `document`: the width changes | 340 | 22 | 4,281 | 2 / 40 / 149 |
| `editor`: a letter typed in 100,000 lines | 0 | 1 | 2,586 | 10 / 0 / 470 |
| `editor-scroll`: 8 px a frame | 0 | 0 | 31 | 2 / 0 / 10 |

**The editor's paint is slower**: 470 µs a frame, against 367 on 2026-11-14. A bisect over
the 162 commits between (a release build each, the best of two runs) puts a step of about
50 µs (some 400 to 450) at the commit that centred glyphs in their cells. Taking out the
centring, then the whole block that measures a cluster, then keeping the new pattern scan of
the tokenizer out of line did not move it (455 to 470 each). The other 30 µs are not found:
the commits before that one read 397 to 411, not 367. Open.

**The GPU** (`BENCH_PHASES=1`, a real window, 600 frames): 42 µs a frame for list, 150 for
grid, 123 for document, as on 2026-11-14.

**Terminal throughput** (`tools/doomfire.sh`, specs/14):

| Where | Size | fps | Bytes a frame | Throughput |
|---|---|---|---|---|
| The engine alone (`doomfire-feed`) | 200×50 | 1,035 | 159,535 | 165 MB/s |
| The console host alone (`doomfire-conpty`) | 147×40 | 641 | 111,603 | 71.5 MB/s |
| A real OneTerm window | 143×39 | 588 | 107,824 | 63.4 MB/s |

## 2026-11-15 — terminal throughput, the fire demo (on dbe175a plus this commit)

The fire demo written again in Rust (`bench/doomfire`, specs/14 "Terminal throughput"): a
whole screen of half blocks with 256-colour SGR a frame, one `WriteConsoleA` a frame, fps as
the writer sees it. Release builds.

| What | Size | fps | KB a frame | MB/s |
|---|---|---|---|---|
| Feed: the engine alone, a snapshot taken 60 times a second (`doomfire-feed`) | 200x50 | 1,036 to 1,049 | 156 | 162 |
| Feed | 120x30 | 2,222 | 74 | 165 |
| The console host alone: the pseudo console read and dropped (`doomfire-conpty`) | 147x40 | 336 to 350 | 109 | 37 |
| The console host alone | 200x50 | 235 | 155 | 36 |
| **OneTerm**, release, a real window of 1440 by 900 (`tools/doomfire.sh 15`) | 147x40 | **340** | 109 | 37 |
| Feed | 147x40 | 1,447 to 1,465 (a snapshot holds the lock 53 µs) | 109 | 158 |
| The console host 1.25.260930003 beside the binary (`tools/conpty.sh` then, OneTerm's `scripts/conpty.sh` since 2026-11-25), alone | 147x40 | 627 to 634 | 109 | 68 |
| The console host 1.25 alone | 200x50 | 434 | 155 | 66 |
| **OneTerm with the console host 1.25** | 147x40 | **592 to 593** | 109 | 64 |
| OneTerm on 2026-11-16: ligatures, semantic highlighting and a minimum contrast on (its defaults), padding 0/5/0/10 | 143x39 | **591** | 105 | 64 |

With the system's console host OneTerm is at that host's ceiling: what it passes on is all
OneTerm gets, and OneTerm takes it as fast as nothing at all would (a read buffer of 256 KB in
place of 16 KB changed nothing). The engine could take five times as much. Microsoft's newer
host, beside the binary (the user's choice; specs/01, R15), passes nearly twice as much, and
OneTerm takes 93 % of it: 592 fps, "great" in the demo's bands (100 or more). The rest is not
the lock (53 µs 60 times a second) and the machine has 12 threads; most likely the host and
the parsing thread share cores.

Since 2026-11-16 the bench's window runs on settings of its own, removed before each run
(`.tmp/oneterm-bench/defaults`): its numbers are those of OneTerm's defaults. The shell starts
once the view has sized the grid (`Session::when_sized`), so the demo reads the window's size;
before, it could read the 80 by 24 the session starts at.

## 2026-11-15 — a new band of a long page (on 57c15af plus this commit)

A page of plain rows (a box of 40 px and a text each) in a `scroll`, not a virtual list,
scrolled 1,300 px a frame so every frame paints a new band; release build, the harness's
platform, microseconds of the frame (all of it the paint pass):

| Rows | Before | Now |
|---|---|---|
| 2,000 | 140 | 55 |
| 20,000 | 1,723 | 529 |
| 100,000 | 12,325 | 4,073 |

A node outside the band that emitted nothing in the last one and has nothing to paint is
skipped with what it holds; before, every node of the layer was walked and its range written.
What is left is a look at each row of the column, some 25 ns: a search among children placed
in order would take it lower, if pages that long are ever scrolled without a virtual list.

## 2026-11-15 — what a number costs to lay out (on 7c16cc6 plus this commit)

`tools/bench.sh grid document`, headless, microseconds a frame, three runs each:

| Scene | Pass | Before | Now | What changed |
|---|---|---|---|---|
| grid | layout | 208 | 133 | A number is composed into a buffer the text system keeps, not into a new word (a vector and a reference count a number); the lines of a wrap are found in a kept buffer |
| document | layout | 44 | 42 | the same, for its wraps |

Shaping and wrapping a number of five characters took 209 ns and takes 109 (measured alone,
600 numbers a frame on DirectWrite). What else was looked at, and left: the update pass is
the scene's own formatting of 600 floats (66 µs measured bare), the reactive runtime (some
57 µs to run 1,200 bindings and their 600 memos, 15 to tell them) and applying 1,200 writes
(56); keeping the queues' buffers between frames and a `const` thread local for the runtime
gained nothing above the noise. A text is measured three times a frame, but the two after the
first are answered from what the paragraph holds: a few microseconds in all, so the layout's
knowing that a height does not depend on the width offered is not worth its bookkeeping. A
measure of a box fixed on both axes that skips its children was tried and changed nothing: the
grid's cells are only performed.

## 2026-11-14 — the grid's update and layout (on a2ea8cd plus this commit)

`tools/bench.sh grid`, headless, microseconds a frame (600 cells whose number and colour
change every frame):

| Pass | Before | Now | What changed |
|---|---|---|---|
| update | 239 | 226 | The bindings that are due run in one batch: the runtime flushes once, not once a binding |
| layout | 263 | 204 | A text that changes keeps the faces and metrics of its style (they were looked up twice a shaping); the places of a shaping's glyphs are a buffer of the text system, not an allocation; the lookups by face use the fast hasher (moved to `quadra-prim`) |
| paint | 180 | 180 | nothing: about 185 ns a text of five glyphs, a lookup and an instance a glyph |

Where the update's time goes (measured by timers in the pass, then removed): 25 µs telling 600
memos and their 1,200 bindings, 155 µs running them (the scene formats 600 floats), 55 µs
applying the 1,200 writes. A text is measured three times a frame (its base, its height at its
width, its place); the first shapes it (300 ns), the two others are 30 ns. Merging the
runtime's borrows in `graph::update` was tried and was slower.

## 2026-11-14 — the code editor (on b0d43da plus this commit)

The editor's scenes of the bench app (`bench/compare/src/editor.rs`), headless with real text
(`BENCH_FRAMES=600 tools/bench.sh editor editor-scroll`), on 100,000 lines of Rust (4.2 MB),
microseconds a frame:

| Scene | Update | Paint | Draw | Instances written |
|---|---|---|---|---|
| `editor`: a letter typed, then taken out, at the middle line | 10 | 367 | 10 | 2 586 |
| `editor-scroll`: 8 px down a frame | 2 | 8 | 0 | 31 |

A keystroke costs the lines the view shows, not the file: the budget is 2 ms (behaviour/18)
and the frame takes 0.39. The paint is the band the editor's layer paints, about twice the
view, painted again whole; painting only the changed line would take it lower, if a scene
ever needs it. Scrolling moves the layer and paints a band only when the view leaves the
last one. Opening is the buffer's (6 ms for ten megabytes, specs/13, "Code") and one frame:
the highlighter reads only as far as the view.

## 2026-11-14 — what a frame costs the GPU (on db5e3f9 plus this commit)

The first measure of the GPU's time (specs/07, "Drawing a frame": timestamps around the draw,
read back a few frames later), in a real window on the machine's RTX 3050, 600 frames of each
scene with `BENCH_PHASES=1`, microseconds a frame:

| Scene | GPU | Draw (CPU) | Present (CPU) | Draws |
|---|---|---|---|---|
| grid | 146 | 118 | 88 | 1 |
| document | 118 | 207 | 111 | 2 |
| list | 41 | 67 | 123 | 3 |

A box that blurs what is behind it (specs/07): a pane of 600 by 400 over a gradient filling
1 200 by 800, offscreen on the same GPU, 300 frames: 59 µs a frame without the blur, 84 with
a blur of 16 and 87 with 32. The copy and the mips cost 25 µs; the blur is taken again every
frame drawn.

So the one shader is not what costs a frame: the GPU's part is about one percent of a frame
at 60 Hz in the heaviest scene, and shaders by class of instance wait until a scene shows otherwise. The
headless paint pass of `grid` is as before the gradients and borders (178 to 180 µs).

## 2026-11-11 — with the accessibility bridge (on fffd71e plus this commit)

The runner, the Rust build alone, medians of three rounds (`.tmp/cmp5.json`): nothing moved
but the binary.

| Measure | Before | With the bridge |
|---|---|---|
| list / grid / document: CPU per frame | 0.36 / 1.29 / 0.70 ms | 0.36 / 1.26 / 0.68 ms |
| counter: startup | 41 ms | 39 ms |
| counter: idle memory | 11.1 MB | 11.1 MB |
| list / grid / document: peak memory | 22.8 / 25.5 / 28.2 MB | 23.2 / 27.8 / 27.5 MB |
| binary size | 0.88 MB | 1.50 MB |

The adapter of the accessibility crate is 0.6 MB of the binary (the budget of specs/14 for
the counter is 3 MB). It is made with the window and costs nothing measurable at start-up.
None of the bench's windows was asked for its tree on this machine, which runs no assistive
technology: the accessibility pass did not run.

With a listener (forced, without a window, `BENCH_FRAMES=3000`), what building the update
of a frame costs: list 12 us (60 nodes), grid 169 us (600 texts change every frame),
document 19 us (38 nodes). The grid's was 700 us before the nodes to send were stamped
instead of searched for in a list.

## 2026-11-11 — the result of phase R1: the comparison bench, three rounds (on f96baf0 plus this commit)

The runner's medians of three rounds, both builds taking turns in one session
(`.tmp/cmp4.json`):

| Measure | V | Rust |
|---|---|---|
| list: CPU per frame | 0.38 ms | 0.36 ms |
| grid: CPU per frame | 1.31 ms | 1.29 ms |
| document: CPU per frame | 0.73 ms | 0.70 ms |
| list / grid / document: p99 frame interval | 13.49 / 13.43 / 13.44 ms | 13.45 / 13.44 / 13.44 ms (75 Hz: 13.33) |
| list / grid / document: peak memory | 21.6 / 31.1 / 24.7 MB | 22.8 / 25.5 / 28.2 MB |
| counter: startup | 44 ms | 41 ms |
| counter: idle memory | 10.0 MB | 11.1 MB |
| counter: idle CPU | 0.84 ms/s | 0.91 ms/s |
| binary size | 1.63 MB | 0.88 MB |

Every time is at the V build's or a little under it; the binary is half. Memory is the one
measure that is not better everywhere: idle 1 MB more, document's peak 3.5 MB more.

What start-up took (189 ms before, of which 136 ms was the hardware device being made before
the first frame):

- The first frames are drawn on the software device and copied to the window, and the
  renderer moves to the hardware device when a worker has made it (specs/07, "Start-up"):
  189 to 51 ms. The move is the app's recovery from a lost device, asked for on purpose.
- The software device is made on that worker too, while the UI thread opens the window (13 ms)
  and builds the view: 51 to 41 ms.
- A face is checked for composing numbers only once it has been asked for 64 of them: the
  counter's "0" no longer shapes 300 pairs in the first frame (1 ms).

The memory that came with it: before the two devices, the peaks were 12.7 / 17.5 / 22.7 MB
and idle 10.4 MB. The software rasterizer's library stays loaded after its device is gone, as
in the V build, which starts the same way. Ten megabytes for 150 ms of start-up is the trade
both builds make.

## 2026-11-11 — the comparison bench after the three fixes (on 7a38ba6 plus f96baf0)

One round of the runner, both builds taking turns:

| Measure | V | Rust before | Rust now |
|---|---|---|---|
| list: CPU per frame | 0.39 ms | 0.37 ms | 0.35 ms |
| grid: CPU per frame | 1.29 ms | 3.22 ms | 1.25 ms |
| document: CPU per frame | 0.73 ms | 1.55 ms | 0.69 ms |
| list / grid / document: peak memory | 23.2 / 31.2 / 24.7 MB | 12.9 / 23.2 / 23.3 MB | 12.7 / 17.5 / 22.7 MB |
| counter: startup | 44 ms | 187 ms | 189 ms (not worked on yet) |

Where a frame's time went was measured first: the app reports each frame's passes
(`FrameReport`), and the bench prints their averages with `BENCH_PHASES=1`. With
`BENCH_HEADLESS=1` it runs the scenes on real text without a window, as fast as they go, which
gives numbers steady enough to compare two builds (`tools/bench.sh grid document`). Microseconds
a frame, headless:

| Scene | Pass | Before | Now | What changed |
|---|---|---|---|---|
| grid | layout | 295 (2,663 in the window) | 247 | Numbers are composed from digit glyphs shaped once, when the face shapes them glyph by glyph (checked once per face), as the V build does |
| grid | update, paint | 241, 172 | 239, 157 | nothing yet: 200 ns a binding, 260 ns a repainted text |
| document | layout | 285 | 42 | Three things, below |
| document | paint, draw | 526, 70 | 134, 22 | A scroll container's content is painted only near what shows (specs/07): 4,250 glyphs instead of 15,964 |

The document's layout was doing its work six to sixteen times over:

- A paragraph was broken again for every request, though a layout asks at the space it has and
  then at the width it was told, and both give the same lines. A wrap now answers for every
  width from its widest line up to the width it was broken at.
- After a change, a node was asked again everything it had answered before, including
  requests made with sizes it no longer has, each a layout of the whole page at an old width.
  A replay now stops at the first answer that differs, asks in the order the parent had
  asked, and is skipped when a value the parent reads itself has changed.
- A perform nobody had asked for as a measure stayed in the cache as if it were one.

In the window a frame costs two to three times its headless time, in both builds: the thread
sleeps 12 ms between frames and the processor slows down. The runner's CPU time is what counts.

## 2026-11-11 — the comparison bench, first run in a real window (on af3edbe plus the uncommitted bench)

`bench/compare` is the V bench's four scenes with the same text, sizes and frame recording,
on the Win32 platform, the D3D11 renderer (hardware device) and DirectWrite. The V build's
runner measures both builds from outside, in one session, taking turns (one round):

```sh
tools/bench.sh                                              # builds target/release/compare.exe
<V repo>/.tmp/cmprun.exe -runs 1 -out .tmp/cmp1.json v=<V repo>/.tmp/cmp.exe rust=target/release/compare.exe
```

| Measure | V | Rust | |
|---|---|---|---|
| list: CPU per frame | 0.38 ms | 0.37 ms | the same |
| grid: CPU per frame | 1.28 ms | 3.22 ms | 2.5 times slower |
| document: CPU per frame | 0.74 ms | 1.55 ms | 2.1 times slower |
| list / grid / document: peak memory | 21.5 / 31.1 / 24.7 MB | 12.9 / 23.2 / 23.3 MB | less |
| counter: idle memory | 10.1 MB | 10.4 MB | the same |
| counter: idle CPU | 0.99 ms/s | 0.84 ms/s | the same |
| counter: startup | 46 ms | 187 ms | 4 times slower |
| binary size | 1.6 MB | 0.7 MB | less than half |
| frame intervals (p50 / p99) | 13.33 / 13.45 ms | 13.33 / 13.44 ms | the display's 75 Hz |

It runs, and the four windows show what the V build's show (`tools/shot.py` saves a window's
pixels from the screen). Three numbers are worse, each with a cause already known and none of
them the paradigm:

- **grid**: every frame has 600 numbers never seen before, and each is shaped by DirectWrite.
  The V build composes a number from digit glyphs shaped once (after checking, once per face,
  that the face shapes numbers glyph by glyph). Without a window the same scene costs 0.44 ms
  (below): binding, layout and paint are not where the time goes.
- **document**: 15,600 glyphs are written and uploaded again every frame, 144 bytes each,
  though the window shows a seventh of the page. The V build skips lines outside the clip.
- **startup**: the hardware device is made before the first frame. The V build draws the
  first frame on the software device and makes the hardware one meanwhile (specs/07,
  "Start-up").

These are the next work, measured with pass timings first.

## 2026-11-11 — the scenes with glyph tiles (on 0e95923 plus the uncommitted glyph tiles)

The same run as below, now that text is painted from atlas tiles: every glyph looks its tile up
by face, glyph, device size and subpixel phase, and the text node keeps the handles.

| Scene | A frame | With the standard hasher |
|---|---|---|
| list | 0.007 ms | 0.008 ms |
| grid | 0.443 ms | 0.509 ms |
| document | 0.663 ms | 0.934 ms |

The lookup is the cost: 15,600 glyphs a frame in `document`. The atlas now hashes its keys with
a multiply-and-rotate hasher instead of the standard one, which is built to resist chosen keys
and took a third of the frame. What is left is about 42 ns a glyph. `document` at 0.66 ms of
CPU before any GPU work is already near the V build's whole frame (0.69 ms): painting only the
lines near the visible part, as the V build does, is the likely answer, to decide with the real
backend.

## 2026-11-11 — the comparison scenes without a window (on c92b93f plus the uncommitted `quadra-view`)

`tools/cargo.sh run --release -p quadra-view --example scenes`

The passes on the CPU only: fake text backend, null renderer, 800 x 600. No glyph is rasterized
and nothing reaches a GPU, so these are not yet comparable with the V numbers, which are whole
frames of a real window (list 0.35 ms, grid 1.19 ms, document 0.69 ms).

| Scene | First frame | A frame | Bindings | Laid out | Painted | Instances written | Uploaded |
|---|---|---|---|---|---|---|---|
| list: 100,000 rows of three texts, scrolling 8 px a frame | 0.47 ms | 0.007 ms | 2 | 4 | 1 | 8 | 404 |
| grid: 600 cells, a number changing in each | 1.76 ms | 0.415 ms | 600 | 1,284 | 600 | 2,465 | 3,064 |
| document: 40 paragraphs wrapped to a new width | 3.50 ms | 0.604 ms | 1 | 285 | 41 | 15,600 | 15,600 |

What they say so far:

- **list** scrolls for 7 µs a frame: most frames change one layer constant and nothing else.
  Every third or fourth frame a row is given to the row entering, which runs its three
  bindings and repaints it (the counts above are averages a frame). The upload is the list's
  layer, about 1,200 instances, when a text changes its length.
- **grid**, the worst case for fine-grained updates, spends 0.7 µs per cell on binding, layout
  and paint together. The whole layer is uploaded because the numbers change their digit
  count, which rebuilds the list.
- **document** is all glyph emission: every glyph of every paragraph is written again, 39 ns
  each, although most of the page is below the window. The V build skips lines outside the
  clip. Painting only what is near the visible part of a layer would cut this to a quarter, at
  the price of painting when scrolling brings new lines in. To decide with the real backend.
- Both will grow with real text: shaping by the OS (the V build composes numbers from digit
  glyphs instead of shaping them) and a tile lookup per glyph.

## 2026-11-11 — incremental layout (on eccd55c plus the uncommitted `quadra-layout`)

`tools/cargo.sh run --release -p quadra-layout --example relayout`

A scrolling column of 10,000 rows, each a container holding one text leaf (20,001 nodes). One
row's text changes and takes more lines.

| Rows | From scratch | One row's text changes | Nodes asked | Ancestors laid out again |
|---|---|---|---|---|
| Fixed height | 5.0 ms | 0.82 µs | 4 | 1 |
| Sized by their text | 7.2 ms | 494 µs | 9 | 2 |

With rows of fixed height the row answers its parent as before, so the change stops there and
costs the same in a list of ten rows. With rows sized by their text the row's height changes,
so the list itself is laid out again: its 10,000 children answer from their caches, at about
50 ns each. That is the known ceiling of a container with thousands of direct children that is
not virtualized (specs/06, "What a change costs"; specs/09 names the same ceiling for hit
testing). If a measured screen needs it, the answer is a pass that only shifts the rows after
the changed one. A virtual list holds some forty rows and does not have the problem.

From scratch is about 80 ns per request worked out (each row and each leaf is asked three
times). Not optimized yet.

## 2026-11-11 — reactive propagation (on 7f18b29 plus the uncommitted `quadra-reactive`)

`tools/cargo.sh run --release -p quadra-reactive --example propagation`

| Shape | Cost |
|---|---|
| 600 signals, one binding each; write all, run all | 93 ns per binding, 56 µs per frame |
| The same through a memo per cell | 121 ns per binding, 73 µs per frame |
| One cell of the 600 changes | 92 ns per change, whatever the other 599 |

A binding here is a deferred effect that reads its source and adds to a counter, so this is
the runtime's own cost: the write, the mark, the notify, the check and the call. It is the
shape of the comparison bench's `grid` (600 cells, all changing every frame), the worst case
for fine-grained updates. For scale, the V implementation spends 1.19 ms of CPU per frame on
`grid` in total, so the reactive layer is about a twentieth of that. What the nodes, layout
and paint add is measured when they exist.
