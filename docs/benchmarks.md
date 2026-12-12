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

## 2026-12-13 — a letter typed in a large document (on b8c66814)

The user's word: a letter typed in Markdown's large document took 109 ms to the preview,
too much. The `large` scene of `bench/markdown-shots` (9,200 lines, 3,600 blocks), the
shipped build, each step to its last frame presented, three runs of each build in turn:

| Step | Before | After |
|---|---:|---:|
| A letter to the preview | 109–110 ms | 16–18 ms |
| Open | 108–113 ms | 83–85 ms |
| Side by side | 102–108 ms | 27 ms |
| Back to Preview | 92–94 ms | 15–16 ms |
| Side by side again | 128 ms | 31–38 ms |
| 920 lines: a letter, side by side | 16, 16 ms | 11, 12 ms |

What a frame visited said where it went: the column of 3,600 blocks was asked seven
requests a frame, more than its four answers keep, and each was a walk through every block
(372,843 requests worked out for one letter; 42 after). What changed:

- **A box that reads no height says so** (specs/06, "Requests and answers"): requests that
  differed only in the height the scroll and the window passed down were one each. Rich text,
  pictures, drawings, diagrams and formulas now say what their size holds for, as text did.
- **The only growing item with a maximum** is not measured for its base size: the page's
  column of text was measured as wide as all its words before it was given its width.
- **Answers to a layout left come last** when a changed node is asked again: the preview's
  answers at Preview's width were worked out again first (a test counts 3 measures and 7
  requests before, 2 and 5 after).
- **Markdown's blocks are compared by key**, the key hashed with the fast hasher, and a
  block the last reading had is taken from it; find walks the texts only with a query or
  marks; the status bar counts in one walk; a block's place is its place in the page.

Where the 17 ms go now (the bench draws with the software device: some 40 % of its busy
time is that device, which a window's GPU does): the editor's frame some 6 ms; the
preview's some 8 ms of update, of which reading the whole text again is about 3 (the
reading is linear in the text: a change reads it all, for references and footnotes may
reach any block), about 3 ms of layout (placing 3,600 blocks again below the one that
changed: all of them are mounted, so the panes know where every heading is) and 1.6 of
draw.

Elsewhere, in turn with the tree before: the gallery's 200 pictures and Markdown's are the
same; `grid` lays out in 115 µs a frame where it took 109 (600 cells changing every frame
pay the bookkeeping of what reads the height); `document` asks 168 requests a frame where
it asked 205; the dashboard at 3,000 rows answers as before or a little faster (filter shown
9.0 ms, sort 0.9, messages 24.6, search back 26.3, three runs each); OneTerm's tests pass.

## 2026-12-12, the night — what the evening's counts left, done (on 45a03119)

The evening's entry (below) ended with a list of what the counts found and was left. The
user's word after it: every part of Quadra, nothing left with "not done". This is what each
became, what was tried and not kept, and where Quadra now stands in gui-bench.

### What was left, and what it became

Without a window, the shipped build, the median of three turns of each build, turn about:

| What was left | Changed | Before | After |
|---|---|---:|---:|
| The editor placed every line that shows for one letter typed | A line that shows whole is kept with its text, tokens and row as the instances it was painted with, and the gutter's numbers too; painted again as it was, it is copied (`editor/painted.rs`) | `editor` 155 µs a frame (paint 143) | 74 (paint 61) |
| The first paint of a large file read 50,000 lines in 105 to 112 ms | A word is looked for in its kind's list where it is, folded on the stack; stale lines are walked piece by piece (`Buffer::lines_from`) | 105–112 ms | 24 ms |
| The terminal painted every row for any change | A row is kept by the engine's id and stamp of its content, with its classes, link and cursor, and copied, or moved when output scrolls; its four faces found once a paint (`quadra-term/src/kept.rs`) | `terminal`, a line a frame: 124 µs (paint 119) | 28 (paint 22) |
| | | `terminal-fire`, every cell a frame: 615 µs (paint 320) | 558 (paint 258) |
| A layer uploaded one range from its first change to its last | A rebuild knows what it pushed and what it copied to another place, and uploads that | `list`: 382 instances uploaded a frame for 9 written | 109 |
| A drawing was rasterized over the whole picture for each shape | A fill sums only the box its edges touch, one coverage serves every shape and is laid over in its box, a stroke visits in each row the pixels near it | 400 shapes at 800 x 600: 763 ms in colour, 212 as a mask | 30, 8 |
| The start's software device ran threads of its own, and kept 10 MB after the move | No threads for the device of the start (one that stays keeps them); what a device held is released and the device trimmed when the renderer leaves it | dashboard, median of four starts: 233 ms of the processor at 30 rows, 203 in the list, 61.7 and 60.5 MB | 188, 172; 60.5, 59.7 (the trim alone: 72.4 to 62.2 MB) |
| A layout node was 272 bytes, 184 of them its four answers | Each answer kept as eight numbers, the flags of the four in one field | 272 bytes; dashboard at 3,000 rows 108.1 MB | 224; 106.0 MB; the `grid` scene 464 to 444 µs |

The terminal's scenes (`terminal`, `terminal-fire`) are new in the bench; their "before"
is this round's tree without these changes. `terminal-fire` keeps rows that change every
frame only once they are painted again as they are: a first version that kept every row
cost 2% there. Of what is left of its frame, 274 µs is the engine's (`oneterm-vt`, not
Quadra's).

### What was tried and not kept

- **Starting on the hardware device alone.** 70 ms less of the processor and 12 MB less,
  but the window shows nothing until 100 to 180 ms where it shows its first frame at 45:
  the start keeps both devices (specs/07, "Start-up").
- **One factory of the system's image codecs a thread**, where a file opened made one: 62 µs
  to read a size and 29 µs to decode either way. The system keeps the codecs' class; the
  time is the codec's reading.
- **A box of a size fixed both ways answering a measure without going into it.** No scene
  and no probe of the dashboard went through it: nothing measured changed.

### Where Quadra stands in gui-bench

From outside, with real windows (`tools/guibench.py`, every size, the display on and the
compositor at 33 passes a second, as in the afternoon's run), Quadra at 45a03119 beside the
afternoon's Quadra (2a345e1f) and mygo, the ranked app nearest to it, from that run; ms of
the processor until the app rests, at 33k elements (the hover probes, which take the real
pointer, were not run):

| | Quadra, afternoon | Quadra, now | mygo |
|---|---:|---:|---:|
| Type | 2.7 | 2.8 | 5.3 |
| Toggle | 2.8 | 1.6 | 6.2 |
| Menu | 2.7 | 1.5 | 3.1 |
| Sort | 4.7 | 5.8 | 11.0 |
| Filter, there / back | 9.2 / 15.0 | 10.1 / 15.8 | 8.7 / 17.5 |
| Search, there / back | 13.9 / 32.3 | 14.4 / 33.2 | 10.2 / 33.7 |
| Messages, there / back | 42.9 / 41.6 | 37.4 / 39.3 | 35.0 / 41.8 |
| Overview, there / back | 42.7 / 44.0 | 39.2 / 38.4 | 43.7 / 35.0 |
| Scroll, ms a second | 32 | 32 | 116 |
| Live updates, ms a second | 19 | 18 | 17 |
| Start, processor ms (30 rows) | 237 | 212 | 176 |
| Window shown, ms (30 rows) | 55 | 59 | 188 |
| Private MB, 30 / 3,000 rows | 69.3 / 121.7 | 60.3 / 106.3 | 108.3 / 132.9 |
| The list of 10,000: private MB, scroll ms a second | 67.1, 34 | 59.7, 30 | 106.6, 61 |

The two runs of Quadra are of two sessions. Where one figure rose (the sort, 4.7 to 5.8;
the rest at 3,000 rows, 147 to 182 ms), the evening's start (a844e305) and now were run turn
about, three turns at 3,000 rows (the compositor at 11 passes a second, so the figures are
higher than above and compared only with each other), the median of the turns' medians:
the sort 19.0 and 19.8, the rest 145 and 128 ms; the messages page 39.9 / 38.1 and 34.7 /
35.4 there and back, the overview 38.4 / 39.6 and 34.7 / 35.1, the search 27.0 / 39.7 and
24.7 / 39.4, a filter 30.8 and 26.8. Nothing rose.

### What stays as it is, and why

- **A search that hides most rows** (14.4 against 10.2 at 33k). In the process (the
  dashboard's probe, no window): the response's frame is 6.5 ms, nearly all of it the
  update pass taking 45,000 nodes out of the tree, the layout tree and their rows' scopes
  (145 ns a node: marked dead, their subtrees freed in the layout tree, the scopes ended;
  layout and paint are nothing); dropping what they held comes after the response, 4.5 ms
  on the loop's turns. The remaining 3.4 ms of the 14.4 is not in Quadra's passes (the
  window's message, the present). Each step of the removal is one the node needs; removing
  fewer nodes would be the virtual list, which the benchmark's `app` does not allow.
- **A filter and a page there and back** are within a tenth of mygo's either way, and the
  same cost: rows made or removed by the thousand, laid out (a page of messages measures
  33,000 wrapping texts: 21 ms of layout).
- **The live updates** (18 against 17): the spinner turns every frame, and a frame's passes
  are 30 µs; the rest of its 300 µs is the driver's, in drawing three runs and presenting.
  What would take the frames away is the compositor turning the spinner itself (a visual of
  DirectComposition with an animation), which Quadra's renderer does not have: a window is
  one swap chain.
- **The start's processor** (212 against 176): what is left above mygo is the software
  device, which shows the window's first frame at 59 ms where mygo shows its window at 188;
  its threads and its memory were cut (above), and the rest is the price of that frame.
- **Memory a row** (15.9 KB against mygo's 8.5): Quadra is below mygo at every size all the
  same (106.3 MB against 132.9 at 3,000 rows). Counted on a table of 3,000 rows of the
  dashboard's shape (15 nodes, 5 texts a row, with a counting allocator): the two arrays of
  nodes are 8 KB a row (a tree node 256 bytes, four cache lines of fields the passes read;
  a layout node 224), the rest 60 blocks a row, each one a row needs while it shows: a
  view's list of children and each child, a node's children in the tree and in the layout
  tree, a text's glyphs and tokens (shaped once), its widget. None is a copy.
- **Hit testing** visits 18 nodes a pointer move: the hover probes cost Quadra 1.2 to 1.6
  ms, the least of the apps (the afternoon's run).
- **What no program here runs** (the evening's list: the Win32 window's own path, the
  shell's services, the updater, a pty; the kit's components, charts, data views and
  Markdown as use and not as a first frame) was not run in this round either.

## 2026-12-12, the evening — every function timed, in every part (on a844e305)

The afternoon's work (the entry below) looked where the benchmark's dashboard was slow. The
user asked for the same over the whole framework, with a profiler that counts and times
functions. This is the method, what it found, what was changed and what is left.

### Method

A scratch copy of the tree (`.tmp/hp`, a git worktree, never committed) in which a script
marks every function of six lines or more in 19 crates to be counted and timed by the
profiling crate `hotpath` 0.34: 1,426 functions. Its attributes are procedural macros,
which the framework does not take (specs/01), so nothing of it is in the tree. The programs
run were the dashboard's probes without a window, the gallery's pages and Markdown's
screens drawn to pictures, the bench's seven scenes, and a terminal of 150 x 35 cells fed
a screen of coloured cells and then lines that scroll. 1,041 of the functions ran.

What the instrument does to the figures, and how they were read:

- A timed call costs some 30 ns and keeps a record: a function called millions of times
  fills the memory (a first run of the dashboard at 3,000 rows ended at the machine's
  limit). So a first run **counts only**, and the functions called most are then left
  unmarked before a run that times.
- The time of a function **includes what it calls**, and small functions are inflated by
  the timer. The counts are the evidence (calls a frame, a line, a node); a time says where
  to look.
- Every change was **measured again without the instrument**, in the shipped build, the
  build before and the build after run turn about. What was only looked at keeps the
  instrument's figure, and says so.

### What was found and changed

| Where | What the counts showed | Changed |
|---|---|---|
| Text, `Paragraph::wrap` and `Text::paint` | The caret stops, made lazily since 144bc34d, were made for **every** text all the same: breaking the lines asked for the x of each line's start and end, and painting asked for the boxes of an empty selection. 14,374 lists for 14,374 texts shaped | A line's x comes from its tokens, an empty range has no box: 211 lists |
| Code editor, `Buffer::line_start` | 8.5 calls for every line painted, each a walk down the tree of sums and a look through a piece of 2 KB: 27% of a frame of typing | The buffer keeps the starts of the two lines asked for last |
| Code editor, the gutter | The line of every cursor found again for every line number | Found once a paint |
| Code editor, `Highlighter::tokens` | Every line that shows read by the tokenizer again for one letter typed: 72 lines a frame, half of what was left of the frame | The lines asked for last keep their tokens with their text and the state they started in (2f, below) |
| Lists that measure their rows, `Heights::resize` | Two prefix sums for every row added: 200,115 calls to make the gallery's list of 100,000 rows | The sums a row's entry covers are read directly: a step a row (counted, not timed) |

The figures, the median of five turns of each build, turn about:

| The bench's scenes without a window, µs a frame | Before | After |
|---|---:|---:|
| `editor`, a letter typed in the middle of 100,000 lines | 396 (paint 381) | 162 (paint 149); 241 before the tokens were kept |
| `editor-scroll` | 9 | 7 |
| `grid`, 600 texts changed | 482 (layout 152) | 437 (layout 117) |
| `document`, `list`, `cells` | 135, 6, 1 | 134, 6, 1 |

| The dashboard at 3,000 rows, the processor alone, ms | Before | After |
|---|---:|---:|
| To the messages page | 30.2 | 26.4 |
| To the overview | 29.7 | 27.9 |
| A letter typed in the search | 16.9 | 15.5 |
| A filter | 6.3 | 5.8 |
| A sort, a hover, a scroll, a live update | 1.2, 0.06, 0.03, 0.004 | the same |

The dashboard's memory at 3,000 rows went from 110.1 to 107.9 MB: 13.9 KB a row where it
was 14.4.

From outside, with real windows (`tools/guibench.py`, the two builds turn about, three
turns, 3,000 rows): the processor's time for the messages page 40.5 to 36.5 ms, for the
overview 38.9 to 36.7, for the search cleared 39.9 to 38.1; the rest within the turns'
spread. The session's display was off for this run (4 compositor passes a second, where
the afternoon's had 33): the two builds are compared with each other here, and these
figures with no other run's, nor with the other apps'. Where Quadra now stands against
them on the pages (43 to 44 ms against 35 in the afternoon) wants a run with the display
on.

### What was looked at and left

- **The code editor still places every line that shows for one letter typed**: 72 lines
  (the window's and the band around it) at 2.1 µs each, now that the tokenizer reads only
  the line typed in. The widget is one node, and a node paints whole. Keeping each line's
  instances until its text, its colours or its place change would make a letter cost a
  line; not done.
- **The first paint of a large file reads it from its first line** to the lines that
  show, on the window's thread: 50,000 lines of Rust take 105 to 112 ms (a release build,
  no instrument), 78 of them in the tokenizer, which is 38 ns a byte, and 18 in finding the
  lines. The counts say where a line's time goes: 32 steps, each trying the language's
  markers in turn, and 22 looks through a set of words, word by word. A faster scanner, or
  the read done in slices between frames, is the answer; not done. It is the largest thing
  found and left.
- **The terminal view paints every row for any change**: 212 µs for 150 x 35 cells, 40 ns a
  cell, whether a screen changed or a letter was echoed (the instrumented build, with the
  harness's text of one width; not measured without). The same answer as the editor's, by
  row; not done. The engine's own work on the same bytes was 175 µs.
- **A layer uploads one range**, from its first changed instance to its last
  (`Dirty::Range`). The `list` scene writes 9 instances a frame and uploads 382 (55 KB),
  which is what one range over two places far apart gives; that this is the cause was
  read, not measured.
- **The first paint of a vector drawing** is rasterized on the window's thread: 3.9 ms on
  average for the 13 of Markdown's screens (the instrumented build), once each.
- **Hit testing** visits 18 nodes a pointer move in the dashboard: left.
- **Reading an image's size** costs 0.7 to 2.8 ms a file, on the pool's threads, where it
  already was.
- The atlas uploads only the glyphs that are new; the semantic tree is described only when
  asked for; `Length::resolve`, the function called most everywhere (7 times a node laid
  out), is a few instructions inlined.

### What no program here runs

The instrument sees only what runs. Not run at all: the Win32 window's own path (messages,
the swap chain, UI Automation: 42% of `quadra-native-win`'s marked functions ran), the
shell's services, the updater, a pty. Run once only, as a first frame and not as use: the
kit's components (the gallery's pictures), charts, the data views, Markdown. A terminal
with a real window is measured in OneTerm's repository.

## 2026-12-12, the afternoon — where Quadra was behind in gui-bench, and what was done (on 2a345e1f)

The morning's run (the entry below) left Quadra behind MyGo where rows and pages are made
and removed: a search 26.7 / 55.7 ms against 8.4 / 31.8, a page 70 against 34 to 43, a
filter 13.8 against 8.2. The user asked for every such place to be worked on, processor and
memory, with nothing a user can do traded away. This is what was found, what was changed
and what is left. The session is the morning's: a remote desktop, 33 compositor passes a
second, the pointer free (the hover probes ran with the real pointer).

### What was found

- **By thread** (`QueryThreadCycleTime` for every thread of the app around a probe): all of
  it is the window's thread, Quadra's own work; the driver's threads are 0.4 to 0.7 ms.
- **By function** (the window's thread suspended a thousand times a second, its stack
  walked with the debug information of a dist build): the profile is flat. A page of 3,000
  rows is two fifths layout (a quarter of the page shaping text), a third making the nodes,
  a seventh dropping the old page; and through all of it some third was the system's heap.
- **The heap's time was not its instructions.** A heap of a few instructions a block (one
  list of freed blocks a size) measured no faster than the system's. What a block costs is
  where it is: a list that runs through blocks freed long ago hands out memory that is out
  of the cache, in the order it was freed. A heap that fills a page of one size before it
  begins the next (specs/14, "The heap") took a fifth off a page and two fifths off the
  rows that leave.
- **An app got slower as it was used.** The trees hand a removed node's slot to the next
  node made, in the order the slots came free; rows leave a list in no order, and after a
  few filters and pages what was made together lay megabytes apart in the trees' arrays.
  In one process a page cost a fifth more after a round of filters and searches than
  before it, with either heap. The benchmark's probes run one after another in one
  process, so its figures had this in them.
- **A sort walked 18,000 nodes to paint twenty**: every row moves, and what a moved row
  holds was walked though it is outside the band.

### What was changed

Five commits: Quadra's heap (eb8fc57d); layout styles shared, the fast hasher on the maps
of these paths, caret stops made when asked for (144bc34d); the lowest free slots first
(e052f05d); a node outside the band that only moved is not walked (2a345e1f). After the
run below: the arrays of nodes grow by a quarter (68ae4cbb), and the heap is a feature of
the facade that an app with an allocator of its own turns off (cbdd385b). Nothing an app
writes changed, and the dashboard's code is as it was.

### Quadra before and after, with the apps nearest to it

`tools/guibench.sh --pointer quadra mygo nsh-rs nsh`, the four in one run
(`.tmp/bench/guibench-20261212-1241.jsonl`); "before" is the morning's run of the same
session. Processor ms until the app rests, the median of 18 samples, at 3,000 rows (33,000
elements); "there / back" where the two ways differ. NSH's two apps are flagged `culling`
by the benchmark and are not ranked against the others in this scenario.

| | Quadra before | Quadra | MyGo | NSH Rust (flagged) | NSH TSX (flagged) |
|---|---|---|---|---|---|
| Hover, a nav item | 1.2 | 1.2 | 2.7 | 1.7 | 1.8 |
| Hover, a row | 1.6 | 1.6 | 2.6 | 2.4 | 2.4 |
| A letter typed | 2.4 | 2.7 | 5.3 | 5.4 | 4.9 |
| Toggle | 2.5 | 3.0 | 5.7 | 4.0 | 5.2 |
| Menu | 1.8 | 2.8 | 3.2 | 10.5 | 11.3 |
| Sort | 7.2 | 4.8 | 10.9 | 12.4 | 18.2 |
| Filter | 11.3 / 19.4 | 9.2 / 15.0 | 8.7 / 17.5 | 10.9 / 15.2 | 8.7 / 11.8 |
| Search, typed / cleared | 26.7 / 55.7 | 13.9 / 32.3 | 10.2 / 33.7 | 11.4 / 25.8 | 12.4 / 23.7 |
| To the messages page (the two probes) | 70.2 | 42.9, 44.0 | 35.0, 35.0 | 24.9, 24.0 | 21.7, 20.5 |
| To the overview (the two probes) | 72.1 | 41.6, 42.7 | 41.8, 43.7 | 30.0, 28.8 | 30.2, 27.2 |
| A second of scrolling | 32 to 38 | 30 to 32 | 74 to 116 | 70 to 73 | 71 to 72 |
| A second of live updates | 19 to 23 | 19 | 16 to 18 | 13 to 14 | 13 to 14 |
| Window after, ms (30 rows) | 48 | 55 | 188 | 344 | 294 |
| Startup, processor ms | 237 | 237 | 176 | 150 | 144 |
| Private MB at 30 rows | 66.9 | 69.3 | 108.3 | 78.7 | 80.0 |
| Private MB at 3,000 rows | 131 | 121.7 | 132.9 | 77.2 | 80.6 |
| KB a row | 22.1 | 18.1 | 8.5 | none | none |
| List of 10,000: private MB | 66.3 | 67.1 | 106.6 | 49.7 | 50.9 |
| List of 10,000: sort | 2.5 / 2.4 | 3.8 / 3.1 | 4.3 / 2.7 | 14.9 / 14.1 | 42.5 / 16.3 |
| List of 10,000: a second of scrolling | 34 | 34 | 61 | 70 | 69 |
| List of 1,000,000: sort | 32.1 / 6.0 | 32.1 / 5.2 | 276.1 / 6.2 | 51.7 / 22.5 | 3880.5 / 80.6 |

The two page probes each go one way and come back the other, so each way is measured
twice: the table has them by where they go.

**Two runs are not one.** The morning's run had no pointer and this one has; MyGo's own
sort read 6.9 in the morning and 10.9 here, its filter 8.2 and 11.9, its toggle 3.1 and 5.7.
So the ranks of this table hold within this run, and "before" is not "after" for the small
figures: Quadra's toggle reads 2.5 and 3.0, its menu 1.8 and 2.8. Whether the changes cost
the small interactions anything was measured apart, the baseline's binary and this one's in
turns by the benchmark's own harness, with the pointer, twice each
(`.tmp/bench/ab.jsonl`):

| 3,000 rows | Before (two turns) | After (two turns) |
|---|---|---|
| Hover, nav / row | 1.3, 1.3 / 1.6, 1.6 | 1.4, 1.4 / 1.7, 1.7 |
| A letter typed | 2.0, 3.3 | 3.0, 1.9 |
| Toggle | 3.4, 2.7 | 3.1, 3.0 |
| Menu | 2.2, 2.7 | 2.8, 2.9 |
| Sort | 7.4, 7.0 | 5.8, 6.6 |
| Filter | 17.7, 18.0 | 11.5, 14.2 |
| Search, typed / cleared | 23.6 / 55.8, 22.7 / 59.7 | 15.5 / 34.7, 15.9 / 35.6 |
| To the messages page | 60.2, 60.7 | 44.2, 43.7 |
| To the overview | 61.5, 63.1 | 42.5, 43.7 |
| A second of live updates | 20.6, 20.5 | 18.6, 17.3 |
| Private MB | 127.3, 127.1 | 124.1, 124.4 |

The small interactions are what they were, within what two turns differ by. At 10,000 rows
(110,000 elements) the same turns: a page 201 to 320 ms, then 136 to 225; a search cleared
265 to 312, then 178 to 193; private memory 300 MB, then 275.

Startup and the memory of a small app differ by some 5 MB and 80 ms between two starts of
one binary.

**After that run**, the arrays of nodes were made to grow by a quarter where they doubled
(`quadra_prim::slots::push_close`): 45,000 nodes kept room for 65,000. Private memory at
3,000 rows, two starts each: 120.1 and 119.3 MB, then 110.2 and 110.0, which is 14 KB a
row where the table has 18.1; the probes cost what they did.

### The comparison bench, to see the heap on other work

`tools/bench.sh compare 5` on the baseline (6b35875c, built in a scratch worktree) and on
these commits, one after the other in this session (32 frames a second):

| | Before | After |
|---|---|---|
| counter: startup | 60.0 ms | 58.7 ms |
| counter: idle memory | 39.4 MB | 39.4 MB |
| list / grid / document: CPU per frame | 0.56 / 1.33 / 0.83 ms | 0.52 / 1.26 / 0.84 ms |
| list / grid / document: peak memory | 50.8 / 58.8 / 57.9 MB | 51.0 / 58.4 / 57.7 MB |

Nothing lost where little is allocated. The terminal's throughput (`tools/doomfire.sh`) was
not measured again.

### Hover, the nine apps

The hover probes were not in the morning's run (the pointer was the user's). With the real
pointer, on the morning's binaries, processor ms a hover at 30 rows and at 3,000 (a nav
item, then a row):

| App | Nav, 30 | Nav, 3,000 | Row, 30 | Row, 3,000 |
|---|---|---|---|---|
| quadra | 1.4 | 1.2 | 1.4 | 1.6 |
| zgui | 2.2 | 2.2 | 2.2 | 3.5 |
| gpui-kit | 8.3 | 159.0 | 7.9 | 158.8 |
| gpui-kit-tuned | 3.0 | 10.6 | 4.5 | 158.6 |
| gpui-kit-fast | 4.7 | 10.1 | 5.8 | 82.8 |
| mygo | 2.4 | 2.8 | 2.8 | 2.6 |
| rune | 11.1 | 48.4 | 2.6 | 12.6 |
| nsh (flagged) | 1.8 | 1.8 | 2.5 | 2.5 |
| nsh-rs (flagged) | 1.8 | 1.8 | 2.3 | 2.0 |

### Where Quadra stands against the nine

zgui, GPUI's three and Rune were not measured again: in the morning they cost two to
twenty times Quadra's figures on every probe that grows with the app, and nothing of
theirs changed. Against all eight others, at 3,000 rows:

- **First or level**: hover, a letter typed, toggle, menu, sort, filter, scrolling, the
  time to the window, the size of the executable, memory at 3,000 rows among the ranked
  apps, the virtual list's sort and scroll, and, against the ranked apps, a search cleared
  and the way to the overview.
- **Behind by a third or less**: a search typed (13.9 against MyGo's 10.2, and GPUI's 10.6
  to 12.5 in the morning, whose way back is 230 and more), and the way to the messages page
  (43 to 44 against MyGo's 35).
- **Behind**: a second of live updates (19 ms against 13 to 18), the processor's time to
  start (237 ms against 144 to 200), memory a row (14 KB against MyGo's 8.5), memory of a
  small app against Rune (69 MB against 60), and NSH's two apps where the benchmark flags
  them: pages, a search cleared, memory at 3,000 rows and in the list.

### What is left, and why

- **A search typed** removes 2,990 rows, 45,000 nodes: each is marked gone, its layout node
  freed, its row's scope ended, in the frame (7 ms), and what it held is dropped after it
  (some 5 ms more, by the loop's timer). The profile of it has no part above a seventh.
- **A page** is 33 ms in process, 14 of them making 45,000 nodes, 15 laying them out (text
  shaped for 18,000 paragraphs among them), 4 painting: the paint pass still walks every
  new node once, the ones outside the band too. Stopping at a new node outside the band
  would change when a layer inside one is first painted; not done.
- **Live updates** are frames that cost microseconds in process. From outside, by thread,
  at 30 rows: the window's thread 25.7 ms a second and a thread of the driver's 11.3, where
  MyGo's are 18.0 and 5.7 and NSH's 21.4 and 6.7. The sampler caught the window's thread
  at work in one sample in a hundred, too few to break it down: of those, nine in ten were
  under the Direct3D calls of a frame, more than half of them the present. What a frame
  submits (five draws, 1,155 instances, whatever changed) was not worked on.
- **The processor's time to start** is the software device that draws the first frames
  (specs/07, "Start-up"). A build without it, measured: the processor's time 155 to 167 ms
  where it is 220 to 330, and the window after 133 to 137 ms where it is 48 to 51. Kept as
  it is: what it buys is seen, what it costs is not, and without it Quadra would still not
  be the first on this figure.
- **Memory a row**: 15 nodes of 256 and 272 bytes in the two trees (8 KB of the 14), six
  texts of 448 with their values and lists. The shared styles took 2.5 KB of 22, the room
  the arrays kept 3.4, the caret stops some more; the rest is the size of a node, which was
  not changed: 184 of the layout node's 272 bytes are the four answers it keeps, and fewer
  of them is another incremental layout.
- **NSH's figures** on pages and searches are of apps the benchmark flags `culling` and
  does not rank in this scenario. Quadra builds, lays out and shapes every row, as the
  benchmark's rules ask of an app that is ranked.

### What was tried and not kept

- One list of freed blocks a size for the whole heap: a page 60 ms, as the system's heap.
- The system's segment heap, by the manifest: a page 51 ms, and 8 MB more at every size.
- Empty pages given back to the system at once: a search cleared 41 ms where keeping them
  four seconds gives 33.
- The hardware device alone at start: above.

OneTerm was not tested against these commits: its build (`tools/oneterm.sh`) was stopped by
the machine running short of memory while it linked, with its libraries compiled and no
error until then.

## 2026-12-12 — gui-bench with more apps, the nine again with a compositor that refreshes (on e86b1f27)

The night's run below left open what a run with the display on would say. The user opened a
remote desktop session in the morning and the same nine were measured in it:
`tools/guibench.sh`, 2026-12-12 from 08:44 to 09:44, one app after another, 54 cells. In
every one the screen was open (no window over the app's), the compositor let a waiting
caller through 32 or 33 times a second (a remote session's pace here; 60 with the display
itself on, 2026-12-04), and a sample ended when the app had rested 150 ms: the probes have
the benchmark's counts of samples (18, nine each way). The user's terminal was open in the
session and took input in the run's first minutes (three seconds before one of zgui's
cells), none after. No response failed to come to rest and no app ended before its cell
did. The hover probes were left out: they take the real pointer, which was the user's.

**What was verified.** The response and its way back were seen in the window's picture in
every probe but nine: zgui's page of messages at three sizes (as on 2026-12-04), a typed
letter of gpui-kit at one size and of gpui-kit-fast at two, the sort of Quadra's list of a
million rows (as on 2026-12-04) and of rune's two lists. Quadra's typed letter and page of
messages, unseen in the night, are seen at every size, as the night's entry said they would
be.

**What the figures say of Quadra**, among the seven apps the benchmark does not flag, at
3000 rows unless said (NSH's two apps hold the same 80 MB at every size here too):

- *Cheapest* on a typed letter (2.4 ms; zgui and mygo 4.3 and 4.4), the toggle (2.5; mygo
  3.1, the next 28) and the menu (1.8; mygo 3.0, the next 22), each flat from 30 rows to
  3000; on a second of scrolling (32 to 38 ms a second; zgui 58 to 97, mygo 76 to 119); on
  the time to the window (48 ms; the next 128); and on the lists: a sort of 10,000 rows is
  2.5 ms (the next 5.6) and a second of scrolling 34 ms (the next 57).
- *Level with mygo* on the sort (7.2 against 6.9) and on the memory (131 MB against 133; the
  others 287 to 365). At 30 rows rune holds less (60 MB against 67).
- *Behind mygo* on the filter (13.8 against 8.2), on the two pages (70 and 72 against 34 and
  43) and on the search, where the gap is the widest: 26.7 ms one way against mygo's 8.4,
  gpui-kit-tuned's 10.6 and gpui-kit's 12.5, and 55.7 the way back against mygo's 31.8 (the
  gpui-kit builds pay 232 to 388 on the way back). Quadra's search grows by 0.73 ms for a
  thousand elements, mygo's by 0.13; its pages by 2.0, mygo's by 0.9 to 1.2.
- *The live updates* cost Quadra 19 to 23 ms a second and mygo 17; zgui 33 to 38. In the
  night, with a compositor that let 4 or 5 frames a second through, Quadra's read 3.

So the night's question has its answer: mygo is ahead of Quadra where rows are made and
taken away (a search, a filter, a page), by 1.7 to 3.2 times at 3000 rows, and Quadra ahead
of it or level everywhere else. What a search and a page cost Quadra by its own harness is
in the entries of 2026-12-04; how far a figure of this mode repeats was not measured again
(one run).

### What an interaction costs the process (processor ms until it rests, the median)

Seen: at how many of the sizes the window's picture showed the response and its way back;
`–` where the toolkit gives no picture. `!n`: n responses never came to rest.

**Type** (`key-type`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 2.2 | 2.4 | 1.6 | 2.4 | < 0.01 | 2.4 / 2.3 | 4/4 |
| zgui | 4.2 | 4.2 | 3.9 | 4.3 | < 0.01 | 4.3 / 4.6 | 4/4 |
| gpui-kit | 7.9 | 15.2 | 36.4 | 106.2 | 3.04 | 106.2 / 106.7 | 3/4 |
| gpui-kit-tuned | 7.1 | 14.8 | 36.3 | 106.5 | 3.06 | 106.5 / 106.5 | 4/4 |
| gpui-kit-fast | 4.7 | 5.7 | 6.3 | 10.2 | 0.16 | 10.2 / 9.3 | 2/4 |
| nsh | 5.5 | 4.8 | 4.9 | 5.4 | < 0.01 | 5.4 / 3.6 | 4/4 |
| nsh-rs | 5.1 | 5.2 | 5.4 | 5.3 | < 0.01 | 5.3 / 3.4 | 4/4 |
| mygo | 3.4 | 3.9 | 2.1 | 4.4 | 0.03 | 4.4 / 4.3 | 4/4 |
| rune | 4.3 | 9.7 | 17.8 | 54.2 | 1.52 | 54.2 / 54.2 | 4/4 |

**Toggle** (`click-compare`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 3.4 | 3.2 | 3.3 | 2.5 | < 0.01 | 2.5 / 2.5 | 4/4 |
| zgui | 16.6 | 18.2 | 19.5 | 28.2 | 0.35 | 29.8 / 28.2 | 4/4 |
| gpui-kit | 8.3 | 24.3 | 58.0 | 161.9 | 4.68 | 161.9 / 161.9 | 4/4 |
| gpui-kit-tuned | 7.6 | 22.8 | 57.2 | 160.2 | 4.65 | 162.8 / 159.3 | 4/4 |
| gpui-kit-fast | 7.6 | 13.7 | 30.9 | 82.2 | 2.29 | 82.1 / 82.4 | 4/4 |
| nsh | 5.0 | 5.0 | 5.0 | 5.2 | < 0.01 | 5.4 / 5.2 | 4/4 |
| nsh-rs | 4.2 | 4.9 | 4.6 | 5.0 | 0.02 | 4.9 / 5.0 | 4/4 |
| mygo | 3.2 | 3.6 | 3.2 | 3.1 | < 0.01 | 3.7 / 3.1 | 4/4 |
| rune | 18.9 | 42.5 | 104.2 | 268.0 | 7.61 | 243.7 / 290.9 | 4/4 |

**Menu** (`click-menu`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 2.6 | 2.4 | 2.6 | 1.8 | < 0.01 | 1.6 / 1.8 | 4/4 |
| zgui | 17.9 | 21.0 | 20.9 | 22.5 | 0.10 | 25.4 / 19.9 | 4/4 |
| gpui-kit | 8.5 | 24.9 | 57.7 | 163.0 | 4.70 | 162.9 / 165.0 | 4/4 |
| gpui-kit-tuned | 7.1 | 22.5 | 58.0 | 159.3 | 4.64 | 159.9 / 159.3 | 4/4 |
| gpui-kit-fast | 6.6 | 13.2 | 33.8 | 88.1 | 2.50 | 87.7 / 88.8 | 4/4 |
| nsh | 10.3 | 10.6 | 10.6 | 11.1 | 0.02 | 11.1 / 4.2 | 4/4 |
| nsh-rs | 10.6 | 10.3 | 10.1 | 9.9 | < 0.01 | 9.9 / 4.6 | 4/4 |
| mygo | 3.2 | 2.8 | 3.0 | 3.0 | < 0.01 | 3.0 / 3.0 | 4/4 |
| rune | 20.0 | 37.0 | 81.7 | 210.9 | 5.85 | 243.8 / 199.5 | 4/4 |

**Sort** (`click-sort`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 2.8 | 3.4 | 4.8 | 7.2 | 0.13 | 7.1 / 7.5 | 4/4 |
| zgui | 3.0 | 5.0 | 8.8 | 20.8 | 0.54 | 24.3 / 19.0 | 4/4 |
| gpui-kit | 7.8 | 23.7 | 58.0 | 169.7 | 4.94 | 169.3 / 169.8 | 4/4 |
| gpui-kit-tuned | 7.6 | 21.2 | 57.2 | 164.2 | 4.81 | 165.6 / 163.3 | 4/4 |
| gpui-kit-fast | 7.0 | 12.8 | 33.5 | 93.0 | 2.66 | 95.3 / 91.5 | 4/4 |
| nsh | 4.1 | 8.0 | 10.5 | 19.0 | 0.42 | 20.9 / 18.6 | 4/4 |
| nsh-rs | 4.5 | 8.1 | 8.6 | 11.3 | 0.17 | 11.9 / 11.3 | 4/4 |
| mygo | 3.1 | 3.1 | 5.1 | 6.9 | 0.12 | 8.4 / 6.9 | 4/4 |
| rune | 18.8 | 36.7 | 80.6 | 212.7 | 5.93 | 214.3 / 211.1 | 4/4 |

**Filter** (`click-filter`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 3.0 | 4.6 | 7.6 | 13.8 | 0.32 | 11.3 / 19.4 | 4/4 |
| zgui | 16.3 | 19.8 | 27.2 | 52.8 | 1.12 | 49.2 / 171.2 | 4/4 |
| gpui-kit | 7.7 | 22.0 | 48.1 | 137.7 | 3.95 | 123.3 / 181.7 | 4/4 |
| gpui-kit-tuned | 8.3 | 21.8 | 50.6 | 134.1 | 3.82 | 121.6 / 185.0 | 4/4 |
| gpui-kit-fast | 7.4 | 15.5 | 35.0 | 87.0 | 2.42 | 78.1 / 118.4 | 4/4 |
| nsh | 5.2 | 6.1 | 7.8 | 11.4 | 0.18 | 9.3 / 13.3 | 4/4 |
| nsh-rs | 5.5 | 6.4 | 9.1 | 13.3 | 0.23 | 9.9 / 14.7 | 4/4 |
| mygo | 3.4 | 4.1 | 5.5 | 8.2 | 0.14 | 5.7 / 15.5 | 4/4 |
| rune | 21.9 | 47.0 | 118.5 | 289.9 | 8.18 | 280.9 / 355.8 | 4/4 |

**Search** (`key-search`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 2.2 | 5.5 | 11.6 | 26.7 | 0.73 | 26.7 / 55.7 | 4/4 |
| zgui | 7.2 | 12.9 | 25.1 | 68.4 | 1.87 | 68.4 / 613.2 | 4/4 |
| gpui-kit | 7.5 | 7.0 | 8.7 | 12.5 | 0.17 | 12.5 / 387.8 | 4/4 |
| gpui-kit-tuned | 7.2 | 8.0 | 8.3 | 10.6 | 0.10 | 10.6 / 238.6 | 4/4 |
| gpui-kit-fast | 7.7 | 9.7 | 17.2 | 45.5 | 1.18 | 45.5 / 232.0 | 4/4 |
| nsh | 9.7 | 10.1 | 12.0 | 12.5 | 0.08 | 12.5 / 23.3 | 4/4 |
| nsh-rs | 9.1 | 11.1 | 12.6 | 12.9 | 0.09 | 12.9 / 25.4 | 4/4 |
| mygo | 4.0 | 4.6 | 7.1 | 8.4 | 0.13 | 8.4 / 31.8 | 4/4 |
| rune | 5.5 | 9.0 | 16.6 | 43.0 | 1.15 | 43.0 / 230.8 | 4/4 |

**Messages** (`page-messages`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 5.9 | 11.2 | 23.6 | 70.2 | 1.98 | 70.2 / 72.4 | 4/4 |
| zgui | 17.3 | 54.1 | 153.2 | 409.5 | 12 | 409.5 / 597.3 | 1/4 |
| gpui-kit | 9.6 | 21.0 | 47.2 | 123.0 | 3.45 | 123.0 / 236.3 | 4/4 |
| gpui-kit-tuned | 8.9 | 20.9 | 47.0 | 119.2 | 3.35 | 119.2 / 233.5 | 4/4 |
| gpui-kit-fast | 6.6 | 18.7 | 54.6 | 171.0 | 5.08 | 171.0 / 245.8 | 4/4 |
| nsh | 13.5 | 13.5 | 17.2 | 21.0 | 0.24 | 21.0 / 27.7 | 4/4 |
| nsh-rs | 12.4 | 15.5 | 16.1 | 24.2 | 0.34 | 24.2 / 28.9 | 4/4 |
| mygo | 4.9 | 7.9 | 12.5 | 33.9 | 0.89 | 33.9 / 41.6 | 4/4 |
| rune | 29.4 | 73.6 | 162.6 | 410.0 | 12 | 410.0 / 532.4 | 4/4 |

**Overview** (`page-overview`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 6.3 | 11.1 | 23.2 | 72.1 | 2.04 | 72.1 / 69.6 | 4/4 |
| zgui | 16.8 | 54.7 | 191.6 | 605.4 | 18 | 605.4 / 423.9 | 4/4 |
| gpui-kit | 10.8 | 31.9 | 87.8 | 237.6 | 6.93 | 237.6 / 121.8 | 4/4 |
| gpui-kit-tuned | 10.0 | 32.0 | 85.6 | 232.8 | 6.79 | 232.8 / 118.6 | 4/4 |
| gpui-kit-fast | 8.9 | 24.7 | 78.4 | 247.9 | 7.41 | 247.9 / 170.0 | 4/4 |
| nsh | 20.7 | 21.8 | 23.8 | 28.9 | 0.25 | 28.9 / 21.8 | 4/4 |
| nsh-rs | 19.7 | 20.3 | 20.7 | 28.9 | 0.29 | 28.9 / 26.6 | 4/4 |
| mygo | 4.7 | 8.8 | 15.4 | 43.2 | 1.17 | 43.2 / 33.9 | 4/4 |
| rune | 28.8 | 86.1 | 208.1 | 534.9 | 15 | 534.9 / 411.2 | 4/4 |

### A second of scrolling and of the live updates (processor ms a second)

| App | 558 | 3.5k | 11k | 33k |
|---|---|---|---|---|
| quadra, scroll | – | 32 | 34 | 38 |
| quadra, live | 19 | 20 | 20 | 23 |
| zgui, scroll | – | 58 | 65 | 97 |
| zgui, live | 33 | 35 | 35 | 38 |
| gpui-kit, scroll | – | 675 | 1203 | 1517 |
| gpui-kit, live | 42 | 147 | 450 | 997 |
| gpui-kit-tuned, scroll | – | 531 | 1101 | 1211 |
| gpui-kit-tuned, live | 29 | 33 | 40 | 72 |
| gpui-kit-fast, scroll | – | 389 | 975 | 1246 |
| gpui-kit-fast, live | 31 | 37 | 45 | 69 |
| nsh, scroll | – | 103 | 91 | 86 |
| nsh, live | 18 | 15 | 15 | 14 |
| nsh-rs, scroll | – | 86 | 87 | 88 |
| nsh-rs, live | 14 | 15 | 14 | 14 |
| mygo, scroll | – | 76 | 86 | 119 |
| mygo, live | 17 | 17 | 17 | 17 |
| rune, scroll | – | 151 | 379 | 640 |
| rune, live | 25 | 96 | 311 | 831 |

### Startup, memory and idle

| App | Window ms (30 rows) | At rest after ms | Processor ms | At rest after ms (3000 rows) | Private MB (30) | Private MB (3000) | KB a row | Idle processor ms/s | Binary MB |
|---|---|---|---|---|---|---|---|---|---|
| quadra | 48 | 158 | 237 | 160 | 66.9 | 131.1 | 22.1 | 0.02 | 2.5 |
| zgui | 2709 | 2709 | 2489 | 2909 | 145.0 | 365.4 | 76.0 | 0.00 | 31.4 |
| gpui-kit | 296 | 317 | 196 | 633 | 77.9 | 307.6 | 79.2 | 6.53 | 25.5 |
| gpui-kit-tuned | 261 | 287 | 196 | 637 | 78.0 | 308.3 | 79.4 | 5.72 | 25.5 |
| gpui-kit-fast | 273 | 295 | 200 | 510 | 82.3 | 287.4 | 70.7 | 0.00 | 29.0 |
| nsh | 253 | 282 | 137 | 218 | 80.0 | 80.6 | 0.2 | 0.00 | 26.1 |
| nsh-rs | 308 | 315 | 142 | 185 | 78.7 | 77.5 | -0.4 | 0.00 | 43.1 |
| mygo | 252 | 331 | 170 | 141 | 107.5 | 133.0 | 8.8 | 0.58 | 16.3 |
| rune | 128 | 283 | 176 | 642 | 59.6 | 290.1 | 79.5 | 0.00 | 28.8 |

### The virtual list

| App | 10,000 rows: private MB | 10,000 rows: at rest after ms | 10,000 rows: sort ms (there / back) | 10,000 rows: scroll ms/s | 1,000,000 rows: private MB | 1,000,000 rows: at rest after ms | 1,000,000 rows: sort ms (there / back) | 1,000,000 rows: scroll ms/s |
|---|---|---|---|---|---|---|---|---|
| quadra | 66.3 | 143 | 2.5 / 2.4 | 34 | 67.4 | 139 | 32.1 / 6.0 | 34 |
| zgui | 141.2 | 2529 | 10.8 / 10.0 | 57 | 144.9 | 2533 | 36.4 / 10.7 | 130 |
| gpui-kit | 71.6 | 193 | 7.3 / 8.1 | 99 | 75.5 | 221 | 32.2 / 8.1 | 110 |
| gpui-kit-tuned | 71.7 | 223 | 6.5 / 6.7 | 97 | 75.4 | 193 | 32.2 / 7.5 | 100 |
| gpui-kit-fast | 72.8 | 220 | 5.6 / 4.8 | 102 | 76.7 | 221 | 31.5 / 5.9 | 103 |
| nsh | 50.8 | 155 | 42.1 / 18.0 | 85 | 66.8 | 249 | 3940.4 / 82.5 | 86 |
| nsh-rs | 49.8 | 155 | 16.1 / 16.3 | 86 | 61.3 | 156 | 51.1 / 23.6 | 82 |
| mygo | 105.1 | 149 | 7.7 / 3.9 | 67 | 109.8 | 140 | 274.8 / 4.9 | 72 |
| rune | 61.0 | 188 | 32.4 / 32.3 | 76 | 175.9 | 433 | 416.1 / 405.2 | 78 |

## 2026-12-11, the night — gui-bench with more apps: nine on this machine (on 6647b077)

The user's request (2026-12-11): the port of gui-bench to Windows taken to
github.com/huacnlee/gui-bench, the fork that adds apps to the benchmark (at its commit
5be1e05), Quadra beside them, the way of measuring, the method and the apps kept wherever
they can be. What is built and how, what is not ported, and what the harness does for the
new apps: specs/14, "The benchmark with more apps". `tools/guibench.sh` builds eighteen of
the fork's apps and editions for Windows; **the comparison is of nine**, the user's decision
that evening: the apps a machine left alone can measure and verify, which are zgui, gpui-kit
with its two editions (`tuned`, `fast`), NSH's two apps (`nsh`, the TSX app packaged by the
`nsh` CLI; `nsh-rs`, its Rust API), mygo and rune, and Quadra (`bench/dashboard`).

**The conditions, which bound what the figures say.** `tools/guibench.sh`, 2026-12-11 from
22:04 to 00:43, one app after another, the machine without input from three minutes before
the first cell: 54 cells (an app at 30, 300,
1000 and 3000 rows and its list at 10,000 and 1,000,000), every one with the display off and
the screen locked. The compositor let a waiting caller through 4 or 5 times a second in
every cell (what that count reads with the display off had not been seen before), so a
sample is the processor the app used in the 2 s after the input and until it rested, less
its idle, and a probe has a third of the benchmark's samples (six, three each way). No
response failed to come to rest and no app ended before its cell did. The figures are
costs, not latencies, as on 2026-12-04, and are not to be set beside the run with the
display on of that day: a sample there ends when the app rests.

**What was verified.** The response and its way back were seen in the window's picture at
every size for all nine apps on the toggle, the menu, the sort, the filter and the search,
and at all but one cell on the page back to the overview. They were not seen for several
apps on a typed letter (Quadra, gpui-kit-fast and mygo at no size; zgui and gpui-kit with
its `tuned` edition at some) and on the page of messages (Quadra and nsh-rs at no size, zgui
and nsh at one size only, gpui-kit-tuned and rune at three of the four), nor on the sort of
the lists of gpui-kit and its editions. For Quadra both were taken apart after the run, on
this binary and on the one of 2026-12-04 (`dash-D`), which do the same. Each response
shows; it is the way back that does not compare, and by the 2 s between two pictures of
this mode, not by the app: after a typed letter and its removal the 20 pixels that differ
are the caret, one pixel wide, in another half of its blink; and the first picture of the
overview after the live updates is one update older than the app (a frame comes late with
the display off), so the four cards' numbers differ when the overview is back, and no
pixel does when the same probe is run again. With the display on, on 2026-12-04, a sample
ended in milliseconds and both were seen at every size. The other apps' unseen cells were
not taken apart, and stand unverified. A wheel that did not arrive would read as a low
scroll; that the wheel moves each of the nine under a locked screen was seen once an app in
the pictures before the run, not in the run itself.

**How far a figure repeats.** The evening's quick run had measured the same binaries at 30
rows under the same conditions three hours before: over the 72 probes the two runs share,
the two medians differ by a factor of 1.6 at the median and by more than 2.4 for a tenth of
them (3 at most), the night's run the higher in 62. So an order between two apps that are
within some two times of each other is not established by this run; a slope over the four
sizes and a gap of five times are. A probe has three samples each way.

**The menu of NSH's apps** opens in a window of its own and is held open, in this mode for
the 2 s of a sample and not the benchmark's half second: its cost one way (20 to 25 ms) is
of 2 s with the menu open.

**The benchmark's flag.** NSH's two apps carry the benchmark's `culling`, and the benchmark
does not rank their `app` results against the others'. Their memory here is the same at 30
rows and at 3000 (80 MB), where every other app's grows by 9 to 79 KB a row.

**What the figures say of Quadra**, among the seven apps that are not flagged:

- *Flat as the app grows* (a slope under 0.1 ms for a thousand elements) on a typed letter,
  the toggle, the menu and the sort, as mygo is, and zgui on two of them; gpui-kit, its
  editions and rune grow by 2 to 15 ms for a thousand on most.
- *Beside mygo, not ahead of it*: at 3000 rows a sort reads 2.7 ms for mygo and 10.1 for
  Quadra, a filter 7.5 and 16.9, a page 29 to 33 and 50 to 55, the menu a millisecond or two
  for both; a typed letter reads 19.1 and 7.9, the search 25.7 and 25.1. Some 2 ms of each
  of mygo's figures is its idle taken off (1 ms a second, over the 2 s of a sample; Quadra's
  idle is none), and with them back every one of these gaps is within what two runs differ
  by, but for the sort and the typed letter, which are at its edge. Which of the two is
  cheaper on these is for a run with the display on to say.
- *Lowest in this run* on a second of scrolling (20 to 22 ms a second at every size; the
  next is zgui at 34 to 44) and of the live updates (3 ms a second; zgui 6 to 7), both by
  less than the two times above; on the time to the window (48 ms; the next 113, each
  measured once a cell); on the executable (2.5 MB; the others 16 to 43) and on the memory at
  3000 rows (127 MB; mygo 133, the others 287 to 365), which do repeat. At 30 rows rune holds
  less (61 MB against 67).
- *The lists*: Quadra's sort of 10,000 rows is the cheapest (2 ms) and its scroll (17 and 12
  ms a second); at a million rows a sort costs it 25 ms one way, where mygo's costs 233,
  rune's 352 and nsh's 3500 (a median of three samples).

A zero in mygo's menu at 3000 rows is the idle taken off a cost smaller than it. Not
measured: the hover probes, which take the real pointer; and any of this with the display
on, which would verify the cells that are not and give a scroll and live updates paced by a
compositor that refreshes.

### What an interaction costs the process (processor ms until it rests, the median)

Seen: at how many of the sizes the window's picture showed the response and its way back;
`–` where the toolkit gives no picture. `!n`: n responses never came to rest.

**Type** (`key-type`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 7.4 | 12.3 | 7.5 | 7.9 | < 0.01 | 7.9 / 6.3 | 0/4 |
| zgui | 9.9 | 9.6 | 11.0 | 10.2 | 0.01 | 10.2 / 10.0 | 1/4 |
| gpui-kit | 16.4 | 70.9 | 181.6 | 477.2 | 14 | 477.2 / 486.6 | 2/4 |
| gpui-kit-tuned | 36.7 | 77.7 | 174.1 | 474.1 | 13 | 474.1 / 466.2 | 2/4 |
| gpui-kit-fast | 31.1 | 32.3 | 40.5 | 48.4 | 0.53 | 48.4 / 48.1 | 0/4 |
| nsh | 5.6 | 6.4 | 7.1 | 8.8 | 0.09 | 8.8 / 4.0 | 4/4 |
| nsh-rs | 6.5 | 6.7 | 6.4 | 6.0 | < 0.01 | 6.0 / 3.9 | 4/4 |
| mygo | 17.6 | 19.4 | 19.3 | 19.1 | 0.02 | 19.1 / 19.3 | 0/4 |
| rune | 4.1 | 10.8 | 19.0 | 47.4 | 1.29 | 47.4 / 47.0 | 4/4 |

**Toggle** (`click-compare`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 7.1 | 9.3 | 8.1 | 7.4 | < 0.01 | 15.4 / 7.4 | 4/4 |
| zgui | 7.2 | 11.6 | 9.8 | 19.5 | 0.34 | 16.6 / 21.4 | 4/4 |
| gpui-kit | 15.7 | 36.7 | 110.1 | 276.7 | 8.01 | 276.7 / 277.5 | 4/4 |
| gpui-kit-tuned | 19.3 | 31.7 | 67.1 | 162.1 | 4.38 | 162.1 / 172.0 | 4/4 |
| gpui-kit-fast | 19.1 | 24.7 | 51.7 | 101.9 | 2.55 | 106.6 / 101.2 | 4/4 |
| nsh | 8.3 | 8.2 | 9.6 | 10.5 | 0.07 | 8.5 / 10.6 | 4/4 |
| nsh-rs | 5.9 | 6.5 | 3.9 | 6.2 | < 0.01 | 6.2 / 6.5 | 4/4 |
| mygo | 10.1 | 14.0 | 11.6 | 8.8 | < 0.01 | 9.3 / 8.7 | 4/4 |
| rune | 24.0 | 39.1 | 92.6 | 229.5 | 6.33 | 202.9 / 232.7 | 4/4 |

**Menu** (`click-menu`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 1.0 | 2.0 | 1.0 | 2.3 | 0.03 | 2.3 / 2.3 | 4/4 |
| zgui | 10.4 | 10.0 | 12.2 | 12.7 | 0.08 | 12.7 / 14.5 | 4/4 |
| gpui-kit | 4.7 | 19.6 | 61.2 | 149.9 | 4.41 | 149.4 / 150.3 | 4/4 |
| gpui-kit-tuned | 9.8 | 25.2 | 58.1 | 150.1 | 4.26 | 148.1 / 154.3 | 4/4 |
| gpui-kit-fast | 9.5 | 18.3 | 34.5 | 86.6 | 2.34 | 89.9 / 86.6 | 4/4 |
| nsh | 23.3 | 22.1 | 22.5 | 25.5 | 0.09 | 25.5 / 11.6 | 4/4 |
| nsh-rs | 20.4 | 18.9 | 19.0 | 20.3 | 0.02 | 20.3 / 6.1 | 4/4 |
| mygo | 1.1 | 2.4 | 2.1 | 0.0 | < 0.01 | 0.6 / 0.0 | 4/4 |
| rune | 18.7 | 35.7 | 65.8 | 169.4 | 4.57 | 215.0 / 137.7 | 4/4 |

**Sort** (`click-sort`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 8.6 | 8.0 | 7.0 | 10.1 | 0.06 | 9.7 / 11.0 | 4/4 |
| zgui | 4.7 | 4.3 | 10.5 | 18.3 | 0.44 | 21.9 / 16.2 | 4/4 |
| gpui-kit | 4.9 | 20.1 | 61.0 | 151.0 | 4.43 | 150.0 / 151.7 | 4/4 |
| gpui-kit-tuned | 12.0 | 24.8 | 60.2 | 149.6 | 4.20 | 150.7 / 149.6 | 4/4 |
| gpui-kit-fast | 10.4 | 17.9 | 36.3 | 89.3 | 2.41 | 89.3 / 90.6 | 4/4 |
| nsh | 4.5 | 10.6 | 11.3 | 17.1 | 0.32 | 18.6 / 17.1 | 4/4 |
| nsh-rs | 5.2 | 8.5 | 10.5 | 11.4 | 0.15 | 11.2 / 14.2 | 4/4 |
| mygo | 2.3 | 3.8 | 4.3 | 2.7 | < 0.01 | 4.2 / 2.3 | 4/4 |
| rune | 21.2 | 45.8 | 85.9 | 190.7 | 5.05 | 203.0 / 190.7 | 4/4 |

**Filter** (`click-filter`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 7.7 | 11.1 | 14.2 | 16.9 | 0.24 | 14.4 / 21.6 | 4/4 |
| zgui | 8.0 | 15.5 | 19.0 | 42.8 | 1.01 | 38.4 / 140.1 | 4/4 |
| gpui-kit | 14.9 | 53.7 | 123.6 | 333.2 | 9.61 | 326.7 / 432.7 | 4/4 |
| gpui-kit-tuned | 22.0 | 37.7 | 71.6 | 154.8 | 4.01 | 137.9 / 187.1 | 4/4 |
| gpui-kit-fast | 21.8 | 40.2 | 54.2 | 116.0 | 2.75 | 115.5 / 135.0 | 4/4 |
| nsh | 7.8 | 9.7 | 12.7 | 13.7 | 0.16 | 10.0 / 17.5 | 4/4 |
| nsh-rs | 7.1 | 8.3 | 9.0 | 13.9 | 0.20 | 7.9 / 15.6 | 4/4 |
| mygo | 2.3 | 2.4 | 4.1 | 7.5 | 0.17 | 6.9 / 13.5 | 4/4 |
| rune | 35.0 | 66.6 | 133.5 | 384.6 | 11 | 380.9 / 412.0 | 4/4 |

**Search** (`key-search`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 7.0 | 10.3 | 16.3 | 25.1 | 0.53 | 25.1 / 52.6 | 4/4 |
| zgui | 10.2 | 14.7 | 29.2 | 66.8 | 1.74 | 66.8 / 496.8 | 4/4 |
| gpui-kit | 16.9 | 18.0 | 49.1 | 71.3 | 1.70 | 71.3 / 739.2 | 4/4 |
| gpui-kit-tuned | 37.7 | 37.1 | 47.6 | 53.1 | 0.49 | 53.1 / 253.2 | 4/4 |
| gpui-kit-fast | 49.6 | 53.2 | 61.9 | 93.1 | 1.34 | 93.1 / 245.2 | 4/4 |
| nsh | 15.0 | 14.5 | 18.4 | 20.8 | 0.19 | 20.8 / 28.4 | 4/4 |
| nsh-rs | 15.1 | 15.6 | 16.9 | 17.2 | 0.06 | 17.2 / 28.8 | 4/4 |
| mygo | 19.7 | 19.9 | 21.3 | 25.7 | 0.19 | 25.7 / 49.9 | 4/4 |
| rune | 4.6 | 10.1 | 16.4 | 38.3 | 1.00 | 38.3 / 189.8 | 4/4 |

**Messages** (`page-messages`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 2.2 | 9.7 | 18.2 | 54.5 | 1.57 | 54.5 / 56.1 | 0/4 |
| zgui | 14.2 | 48.0 | 124.3 | 315.6 | 9.12 | 315.6 / 465.6 | 1/4 |
| gpui-kit | 4.8 | 19.7 | 51.4 | 115.1 | 3.30 | 115.1 / 210.7 | 4/4 |
| gpui-kit-tuned | 9.9 | 26.9 | 49.4 | 116.0 | 3.14 | 116.0 / 206.8 | 3/4 |
| gpui-kit-fast | 10.2 | 25.7 | 57.3 | 161.6 | 4.61 | 161.6 / 216.4 | 4/4 |
| nsh | 21.4 | 17.9 | 22.5 | 25.2 | 0.17 | 25.2 / 29.3 | 1/4 |
| nsh-rs | 17.0 | 17.5 | 24.0 | 26.5 | 0.29 | 26.5 / 29.8 | 0/4 |
| mygo | 5.0 | 9.8 | 15.8 | 29.4 | 0.71 | 29.4 / 39.7 | 4/4 |
| rune | 36.7 | 58.4 | 129.8 | 343.3 | 9.48 | 343.3 / 507.8 | 3/4 |

**Overview** (`page-overview`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 2.6 | 7.2 | 20.1 | 49.5 | 1.43 | 49.5 / 51.3 | 4/4 |
| zgui | 12.7 | 50.6 | 148.0 | 449.6 | 13 | 449.6 / 325.3 | 4/4 |
| gpui-kit | 6.2 | 37.4 | 85.3 | 211.3 | 6.10 | 211.3 / 119.7 | 4/4 |
| gpui-kit-tuned | 11.2 | 37.7 | 84.2 | 208.4 | 5.91 | 208.4 / 114.8 | 4/4 |
| gpui-kit-fast | 11.1 | 29.6 | 75.2 | 219.4 | 6.39 | 219.4 / 155.7 | 4/4 |
| nsh | 22.3 | 14.7 | 23.6 | 30.1 | 0.35 | 30.1 / 28.0 | 3/4 |
| nsh-rs | 18.6 | 16.3 | 14.5 | 27.6 | 0.33 | 27.6 / 28.4 | 4/4 |
| mygo | 5.3 | 8.8 | 20.1 | 33.1 | 0.83 | 33.1 / 31.4 | 4/4 |
| rune | 34.4 | 73.6 | 179.7 | 506.3 | 15 | 506.3 / 346.0 | 4/4 |

### A second of scrolling and of the live updates (processor ms a second)

| App | 558 | 3.5k | 11k | 33k |
|---|---|---|---|---|
| quadra, scroll | – | 22 | 20 | 20 |
| quadra, live | 3 | 3 | 3 | 3 |
| zgui, scroll | – | 34 | 38 | 44 |
| zgui, live | 6 | 6 | 7 | 7 |
| gpui-kit, scroll | – | 167 | 466 | 1086 |
| gpui-kit, live | 21 | 72 | 178 | 502 |
| gpui-kit-tuned, scroll | – | 120 | 289 | 737 |
| gpui-kit-tuned, live | 17 | 20 | 18 | 28 |
| gpui-kit-fast, scroll | – | 121 | 209 | 539 |
| gpui-kit-fast, live | 19 | 21 | 21 | 40 |
| nsh, scroll | – | 30 | 31 | 29 |
| nsh, live | 7 | 7 | 7 | 7 |
| nsh-rs, scroll | – | 29 | 32 | 29 |
| nsh-rs, live | 7 | 6 | 7 | 7 |
| mygo, scroll | – | 63 | 67 | 82 |
| mygo, live | 28 | 27 | 26 | 30 |
| rune, scroll | – | 38 | 58 | 150 |
| rune, live | 9 | 38 | 123 | 332 |

### Startup, memory and idle

| App | Window ms (30 rows) | At rest after ms | Processor ms | At rest after ms (3000 rows) | Private MB (30) | Private MB (3000) | KB a row | Idle processor ms/s | Binary MB |
|---|---|---|---|---|---|---|---|---|---|
| quadra | 48 | 135 | 186 | 125 | 67.4 | 126.8 | 20.5 | 0.00 | 2.5 |
| zgui | 2593 | 2593 | 2412 | 2817 | 144.9 | 365.1 | 75.9 | 0.00 | 31.4 |
| gpui-kit | 322 | 531 | 190 | 596 | 77.9 | 307.6 | 79.2 | 0.68 | 25.5 |
| gpui-kit-tuned | 249 | 266 | 179 | 647 | 78.2 | 307.9 | 79.2 | 1.02 | 25.5 |
| gpui-kit-fast | 260 | 522 | 187 | 458 | 78.8 | 287.2 | 71.9 | 0.00 | 29.0 |
| nsh | 257 | 518 | 132 | 253 | 79.9 | 80.6 | 0.2 | 0.00 | 26.1 |
| nsh-rs | 267 | 517 | 124 | 252 | 78.7 | 77.1 | -0.5 | 0.00 | 43.1 |
| mygo | 113 | 181 | 136 | 135 | 107.1 | 132.8 | 8.9 | 1.02 | 16.3 |
| rune | 123 | 282 | 154 | 546 | 60.6 | 290.0 | 79.1 | 0.65 | 28.8 |

### The virtual list

| App | 10,000 rows: private MB | 10,000 rows: at rest after ms | 10,000 rows: sort ms (there / back) | 10,000 rows: scroll ms/s | 1,000,000 rows: private MB | 1,000,000 rows: at rest after ms | 1,000,000 rows: sort ms (there / back) | 1,000,000 rows: scroll ms/s |
|---|---|---|---|---|---|---|---|---|
| quadra | 65.9 | 403 | 2.1 / 1.7 | 17 | 70.5 | 120 | 24.8 / 4.8 | 12 |
| zgui | 141.4 | 2537 | 8.3 / 17.1 | 40 | 145.4 | 2410 | 31.6 / 8.5 | 102 |
| gpui-kit | 71.9 | 257 | 12.4 / 12.8 | 36 | 75.5 | 269 | 36.4 / 10.4 | 25 |
| gpui-kit-tuned | 71.7 | 254 | 8.9 / 8.7 | 38 | 75.5 | 270 | 36.9 / 11.2 | 35 |
| gpui-kit-fast | 72.9 | 256 | 10.1 / 7.0 | 33 | 76.5 | 266 | 46.3 / 12.9 | 36 |
| nsh | 50.9 | 276 | 37.2 / 17.4 | 32 | 66.9 | 265 | 3500.5 / 71.0 | 27 |
| nsh-rs | 49.7 | 255 | 17.9 / 15.3 | 27 | 61.1 | 253 | 40.0 / 22.6 | 29 |
| mygo | 105.9 | 148 | 7.7 / 4.7 | 44 | 109.6 | 129 | 233.1 / 5.1 | 44 |
| rune | 60.9 | 167 | 31.6 / 32.6 | 27 | 176.9 | 390 | 351.7 / 339.6 | 28 |

## 2026-12-04, the afternoon — what making nodes asks of the allocator (on 850186f4)

After the day's changes a search and a page that is made were the largest of what the
dashboard costs at 3,000 rows. Both are the same work: a search typed takes 2,990 rows out,
a search cleared makes them again, and a page is made whole. Taken apart in process (the
CPU alone, no listener, the binary of dc859d51, `DASHBOARD_FRAMES=1`):

| A frame at 3,000 rows | Update | Layout | Paint |
|---|---|---|---|
| The overview made (45,000 nodes, 15,000 texts) | 29 ms | 23 ms | 3.6 ms |
| The messages made | 21.6 ms | 35 to 37 ms | 1.8 ms |
| A search cleared: 3,000 rows made | 24.7 to 27 ms | 25 to 26.8 ms | 3.8 to 4.7 ms |
| A search typed: 2,990 rows leave | 16.5 to 19 ms | 0.02 ms | 0.01 ms |

Of a page's layout, 15 to 16 ms is the first measure of its 15,000 texts (a microsecond
each: the paragraph made, its words from the cache, its lines); the measures a layout
repeats, three of each text, are 1 ms together and were left alone. Of the rows that
leave, some seven tenths of the time is the nodes freed (a timer around the parts of
`Tree::remove`, for the run): their widgets, paragraphs and lists dropped, block by block.

### Counted

A counting allocator was put into the bench app for the count and taken out again (it
needs `unsafe`, which two crates alone may have, so it is not in the repository): it counts
the requests and the returns between two points, and for a debug build keeps where each
request is made. The overview made asked for **471,932 blocks**: more than ten a node.
By kind of node, mounted and then shown once (1,000 of each, the test harness's text):

| | Before: mounted | first frame | After: mounted | first frame |
|---|---|---|---|---|
| A box of a fixed size | 2.0 | 0 | 2.0 | 0 |
| A row holding a box | 9.0 | 0 | 6.0 | 0 |
| A row holding two boxes | 11.0 | 0 | 8.0 | 0 |
| A row holding a text of one word | 12.0 | 12.5 | 8.0 | 5.6 |
| A row holding a text of three words | 12.0 | 16.6 | 8.0 | 5.7 |
| A row with a hover style | 6.0 | 0 | 6.0 | 0 |
| An order of the dashboard (15 nodes, 5 texts) | 109.7 | 62.3 | 75.7 | 35.2 |

And each probe of the app itself at 3,000 rows (the median of a probe's runs; a search is
typed and cleared in turns, and the median is of both):

| Probe | Requests before | after | Returns before | after |
|---|---|---|---|---|
| The overview made | 471,932 | 304,605 | 344,576 | 215,911 |
| The messages made | 312,136 | 165,255 | 321,690 | 234,018 |
| A search | 459,832 | 292,942 | 219,033 | 177,129 |
| A filter | 115,798 | 73,313 | 54,796 | 42,820 |
| A sort | 63 | 62 | 32 | 31 |

### What was changed

Where an order's blocks were asked for (a row of the dashboard, by the place of the
request), and what became of each:

| Blocks a row | Where | Now |
|---|---|---|
| 15 | A layout node's style | 9: the style that says nothing is one, shared (a text, a box around one thing) |
| 9 + 9 | The ids a box collects from its children, and their copy into the node | 9: `Tree::give_children` keeps the list it is given |
| 9 + 9 | The children's layout nodes listed, and their copy into the layout tree | 9: `LayoutTree::give_children` |
| 5 + 5 + 5 | A text's values boxed, boxed again by its colour's patch, and a list of what is under the node to mark | 5: the box there is is written over, the node marked without a list |
| 5 + 5 | A text's words at the widget, and their copy in the paragraph | 5: the paragraph is the one keeper |
| 5 | A paragraph's list of runs, with one entry for a text without runs | 0: the style's face is beside it |
| 10 + 11 + 10 | Glyphs, caret stops and a line's tiles, each grown two or three times as they were filled | 5 + 5 + 5: made once at the size the text gives |
| 5 + 5 | Tokens and lines, for four where one is held | 5 + 5, at the size of what they hold |

(cdaba067 the tree's part, 850186f4 the text's.) The pictures of the gallery's hundred
pages, dark and light, are the same to the pixel before and after (`tools/shots.sh` with
`QUADRA_REFERENCE`).

**The size of a block counts more than the number of requests.** With a paragraph's lists
made once but at the size growth would have ended at (the next power of two), the page of
messages took 54 ms, as it did with the lists left to grow; made at the size of the text,
49.5. So it is the smaller blocks that the page gained from there (reckoned from the
lists' sizes, some 5 MB less to ask for at 3,000 rows), and not the requests saved. The
rows that leave went the other way for the same change, 16.3 ms to 17.7, and came back
under where they were, to 15, once a paragraph kept two blocks fewer.

### In process, in turns

The binary before (dc859d51) and after, each run in turns with the other, the least of a
turn's runs, the CPU alone, 3,000 rows, four turns while the machine was quiet. "After" is
all of the above but the last row of the table (tokens and lines at their size): with it
the binary measured the same in the two quiet turns it had, and then the machine was in
use for the rest of the day.

| ms | No listener: before | after | A listener: before | after |
|---|---|---|---|---|
| The messages made | 55.8 to 57.2 | 45.4 to 47.6 | 64.8 to 66.9 | 53.0 to 54.6 |
| The overview made | 53.5 to 54.7 | 45.3 to 47.1 | 68.7 to 70.8 | 60.2 to 61.9 |
| A search (the rows leave) | 16.2 to 16.7 | 14.8 to 15.2 | 17.4 to 17.9 | 16.2 to 16.9 |
| A filter | 5.3 | 4.8 to 4.9 | 8.6 to 8.7 | 8.2 to 8.3 |
| A sort | 1.5 to 1.6 | 1.5 to 1.7 | 5.9 to 6.1 | 5.4 to 5.5 |

By pass, with the tree's part and the glyphs, stops and tiles made once (the paragraph's
other cuts came after and are not in these): a search cleared, update 24.7 to 27 ms, then
19.5 to 20, and layout 25 to 26.8, then 22.7 to 22.9; the overview made, update 29 to
29.6, then 25.5 to 25.9, and layout 23 to 23.3, then 21.2 to 21.6; the messages made,
layout 35.4 to 37, then 30.5 to 30.7.

From outside the binary of 850186f4 was measured once at 3,000 rows, later, with the
machine in use and input posted (no real pointer): a filter 29.1 ms of processor, a sort
15.5, a search 35.8 and 92.1 back, the messages made 88.9 and 98.6 back, the overview
100.9 and 90.4 back. The morning's figures of dc859d51 beside them (24.0, 14.7, 39.5 and
111, 110, 120) were of a quieter machine: the pages and the search cleared are the lower
for the cuts, the rest is within what the day's use of the machine moves.

### The rows that leave: taken out at once, dropped after the frame (on b5af80f6)

A search typed is rows that leave: at 3,000 rows 15 to 19 ms of the update pass, and
nothing else in the frame. From outside its cost grows with the rows (the morning's run:
1.7, 3.9, 12.2 and 35.7 ms of processor at 30, 300, 1,000 and 3,000). Two things were in
it.

1. **The drops.** Removing a node dropped what it held in the frame: its widget, with a
   text's paragraph and tiles, its handlers and its lists, seven tenths of a removal. A
   removed node is now gone at once for everything that asks (no handle finds it, its
   scope ends, its layer leaves the scene, its layout nodes are freed), and what it held
   waits, with its slot, for `Tree::bury`. The app buries after the frame is shown, on the
   turns of a timer of no delay, which the OS gives a turn when no input and no painting
   waits: 8 ms a turn.
2. **A search of the list for each row.** `Tree::remove` takes a node out of its
   parent's list and the layout tree out of its own: for the rows of a keyed list that
   are gone, a search of 3,000 for each of 2,990, in both trees. With the drops out of
   the frame that was nearly two fifths of what was left (a timer around the parts of a
   removal, over a run: 23.5 and some 29 of 137 ms). They leave at once now
   (`Tree::remove_children` in both trees): the list is gone through once.

In process, the CPU alone, 3,000 rows, the binary of 850186f4 and of this commit in turns
(five turns, three with a listener; the median of a run's samples; the machine was in
use, so the ranges are wide). The rig times the response, then lets the timer's turns
pass and times them apart:

| ms | Response before | Response after | Dropped after the frame |
|---|---|---|---|
| A search typed: 2,990 rows leave | 14.5 to 19.4 | 4.6 to 6.1 | 8.3 to 11.1 |
| A filter: the rows of one status leave | 5.7 to 7.0 | 2.5 to 3.5 | 1.6 to 2.6 |
| A search typed, with a listener | 19.4 to 20.3 | 6.2 to 7.2 | 9.1 to 11.1 |
| A filter, with a listener | 9.1 to 10.7 | 6.1 to 6.3 | 1.9 to 2.1 |
| The messages made: the overview leaves | 64 to 74 | 54 to 62 | 14 to 17 |
| The overview made: the messages leave | 59 to 72 | 60 to 70 | 17 to 20 |

The work is the same, moved: response and drops together are what the response was (a
search 13 to 17 ms). **From outside the figure does not fall**, and was not expected to:
the harness counts the processor until the app rests, and the drops are in the count. A
search typed, four turns each: 32.4 to 34.4 ms before (and one turn at 41.1), 34.4 to
35.9 after; a filter 25.7 to 26.1 (one at 31.7), then 25.2 to 25.7 (one at 29.6). What
changed is when the picture is there, which that harness
does not time.

**The length of a slice** was measured from outside, with the length set by hand in one
binary (three turns, the search typed): 2 ms a turn 42.8 to 45.0 ms of processor, 8 ms
35.4 to 36.1, all at once 33.9 to 35.2, where the binary before took 34.3 to 34.7. A turn
of the loop is not free: at 2 ms the turns themselves were a quarter of the cost. At
8 ms, half a refresh, an input that arrives while a slice runs waits no longer than that.

What is left in the frame of a search typed, some 5 ms: the scopes of the rows ended
(their signals and bindings), the walk that marks 45,000 nodes gone, and the layout
tree's nodes freed. Not measured: the time from the key to the picture in a real window
(it needs the system's event tracing, and elevation).

### The allocator itself, as an experiment

To see how much of a page is the allocator, the bench app of dc859d51 was built once with
another allocator as its global one (mimalloc 0.1; not kept, and no dependency was added):
a page that is made 58 ms, then 42; a search 18, then 10.5; a filter 7, then 4.7. So some
quarter of a page and two fifths of the rows that leave were the system allocator's time
at that count of blocks. An app can choose its allocator; whether Quadra's apps should is
the user's decision (a dependency with C in it, specs/01 R15), and it adds to what is
above rather than replacing it.

### What is left

An order of the dashboard still asks for some 111 blocks, and they are the shape of what
is built: 15 boxed views and 10 lists of them (the description of a box, gone when it is
mounted); 9 layout styles; two lists of children a parent, the tree's and the layout
tree's, 18; a widget and a box of text values a text, 10; a paragraph's four lists and a
text's tiles, 25; the words shaped for the first time, some 8; a hover style 4; and the
app's own strings, some 10. The rows that leave return what they hold of these, some 75
blocks a row. Fewer would mean the two trees sharing one list of children, or a paragraph
in one block: neither was tried.

## 2026-12-04, the day — gui-bench with the display on; a scroll and a sort (on dc859d51)

After the night's figures a sort and a second of scrolling were the two places where
Quadra was not first. Each was taken apart by what it costs Quadra, and what was found is
below. And the display was on and the user by the machine, so the six apps were measured
again as an attended run:
`tools/guibench.py` with `--pointer`, the hover probes with the real pointer, each response
looked for in the window's picture.

**A correction to the night's entry below.** The harness told a slow compositor by the
compositor's own count of refreshes (`DWM_TIMING_INFO.cRefresh`). On this system that count
moves once a second whatever the display does: with the display on it read one a second as
well. So "one refresh a second" was not measured; that the display was off in the night is
known from the hours without input and from how the windows drew (some four frames a
second, a present blocked for 200 to 650 ms). The harness now counts how often a second
`DwmFlush` lets it through: 60 or 61 here with the display on (077869fb). What that count
reads with the display off has not been seen.

### The six apps with the display on

2026-12-04 from 08:14 to 09:09, one app after another: 36 cells, the compositor at 60
passes a second in each, no response that never came to rest; a sample ends when the app
has rested 150 ms, and the probes take the benchmark's counts of samples. Quadra's rows
are of its last binary (`bench/dashboard` at dc859d51), measured alone from 10:41 to
10:48 under the same conditions, for the app at its four sizes; that run was stopped
before the two lists (the machine ran short of memory and the session ended its
background work), so Quadra's two list cells are of the run of the six, where its binary
was the night's last (5ac7e5b1). The four changes below are what differs between the two
binaries. Processor ms of the process until it rests, the median; the apps in order of
cost at 3,000 rows (33k elements):

| What | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|
| Hover a row | quadra 1.1 | zgui 2.8 | freya 8.8 | gpui-kit-fast 76.9 | gpui-kit 153 | egui 261 |
| Hover the nav | quadra 0.86 | zgui 1.5 | gpui-kit-fast 7.7 | freya 7.9 | gpui-kit 153 | egui 264 |
| Type | quadra 1.5 | zgui 2.7 | gpui-kit-fast 6.4 | freya 21.5 | gpui-kit 102 | egui 213 |
| Toggle | quadra 2.8 | zgui 28.2 | freya 113 | gpui-kit-fast 154 | egui 346 | gpui-kit 452 |
| Menu | quadra 2.0 | zgui 25.4 | freya 52.3 | gpui-kit-fast 89.0 | gpui-kit 155 | egui 363 |
| Sort | quadra 14.7 | zgui 40.4 | freya 59.5 | gpui-kit-fast 89.8 | gpui-kit 157 | egui 474 |
| Filter | quadra 24.0 | zgui 72.7 | gpui-kit-fast 155 | egui 383 | freya 391 | gpui-kit 466 |
| Search | gpui-kit 10.0 | quadra 39.5 | gpui-kit-fast 41.5 | egui 73.1 | zgui 107 | freya 1765 |
| Search, back | quadra 111 | gpui-kit-fast 230 | gpui-kit 366 | egui 535 | zgui 617 | freya 2572 |
| Messages | quadra 110 | gpui-kit 113 | gpui-kit-fast 162 | egui 308 | zgui 459 | freya 2021 |
| Overview | quadra 120 | gpui-kit 216 | gpui-kit-fast 232 | egui 483 | zgui 638 | freya 874 |
| A second of scrolling | quadra 53.8 | zgui 162 | freya 1002 | gpui-kit-fast 1229 | gpui-kit 1479 | egui 2387 |
| A second of live updates | quadra 34.4 | zgui 63.9 | freya 318 | gpui-kit-fast 404 | egui 997 | gpui-kit 1003 |
| Memory (private MB) | quadra 162 | gpui-kit 259 | gpui-kit-fast 288 | egui 369 | freya 381 | zgui 425 |
| Idle (ms a second) | quadra 0.13 | gpui-kit-fast 0.22 | zgui 0.47 | egui 2.5 | freya 3.1 | gpui-kit 8.9 |

Quadra before the day's changes, in the run of the six, against the same binary's night
figures and the last binary:

| What | Night, display off (5db02675) | Day, before (5ac7e5b1) | Day, after | zgui, day |
|---|---|---|---|---|
| Hover a row | – | 1.5 | 1.1 | 2.8 |
| Hover the nav | – | 0.94 | 0.86 | 1.5 |
| Type | 8.2 | 1.4 | 1.5 | 2.7 |
| Toggle | 15.3 | 7.9 | 2.8 | 28.2 |
| Menu | 3.1 | 1.8 | 2.0 | 25.4 |
| Sort | 56.0 | 56.2 | 14.7 | 40.4 |
| Filter | 59.1 | 52.8 | 24.0 | 72.7 |
| Search | 40.3 | 35.5 | 39.5 | 107 |
| Search, back | 98.2 | 114 | 111 | 617 |
| Messages | 95.3 | 110 | 110 | 459 |
| Overview | 104 | 127 | 120 | 638 |
| A second of scrolling | 88.6 | 116 | 53.8 | 162 |
| A second of live updates | 4.2 | 40.3 | 34.4 | 63.9 |
| Memory (private MB) | 159 | 158 | 162 | 425 |
| Idle (ms a second) | 0.09 | 0.11 | 0.13 | 0.47 |

The night's column is of a compositor that let some four frames a second through, and of
samples two seconds long: a second of scrolling or of the live updates is other work
there (the spinner drew four times, not sixty), so it is beside the day's, not before it.

#### What an interaction costs the process (processor ms until it rests, the median)

Seen: at how many of the sizes the window's picture showed the response and its way back;
`–` where the toolkit gives no picture. `!n`: n responses never came to rest.

**Hover row** (`hover-row`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 1.1 | 1.0 | 1.0 | 1.1 | < 0.01 | 1.1 / 1.1 | 4/4 |
| zgui | 1.3 | 1.8 | 2.0 | 2.8 | 0.04 | 2.8 / 2.4 | 4/4 |
| egui | 6.6 | 26.2 | 87.4 | 260.8 | 7.83 | 260.8 / 260.4 | 4/4 |
| freya | 2.7 | 3.1 | 5.2 | 8.8 | 0.19 | 8.8 / 8.2 | 4/4 |
| gpui-kit | 5.8 | 19.4 | 57.1 | 153.1 | 4.50 | 153.1 / 151.6 | 4/4 |
| gpui-kit-fast | 4.7 | 10.9 | 28.5 | 76.9 | 2.21 | 76.9 / 75.9 | 4/4 |

**Hover nav** (`hover-nav`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 0.9 | 0.9 | 0.9 | 0.9 | < 0.01 | 0.9 / 0.9 | 4/4 |
| zgui | 1.4 | 1.5 | 1.7 | 1.5 | < 0.01 | 1.5 / 1.5 | 4/4 |
| egui | 6.7 | 27.1 | 92.7 | 263.8 | 7.91 | 263.8 / 264.3 | 4/4 |
| freya | 2.8 | 2.9 | 4.5 | 7.9 | 0.16 | 7.9 / 7.5 | 4/4 |
| gpui-kit | 6.7 | 19.6 | 55.3 | 153.5 | 4.50 | 153.5 / 154.1 | 4/4 |
| gpui-kit-fast | 3.8 | 4.4 | 5.1 | 7.7 | 0.12 | 7.7 / 7.9 | 4/4 |

**Type** (`key-type`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 1.7 | 1.5 | 2.0 | 1.5 | < 0.01 | 1.5 / 2.4 | 4/4 |
| zgui | 3.8 | 4.2 | 3.6 | 2.7 | < 0.01 | 2.7 / 2.8 | 4/4 |
| egui | 11.6 | 30.3 | 81.3 | 213.0 | 6.15 | 213.0 / 213.3 | 4/4 |
| freya | 3.6 | 5.6 | 9.6 | 21.5 | 0.54 | 21.5 / 21.3 | 4/4 |
| gpui-kit | 6.2 | 13.0 | 36.8 | 102.1 | 2.96 | 102.1 / 102.6 | 4/4 |
| gpui-kit-fast | 4.1 | 4.8 | 4.9 | 6.4 | 0.06 | 6.4 / 7.0 | 4/4 |

**Toggle** (`click-compare`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 1.8 | 1.9 | 2.2 | 2.8 | 0.03 | 2.8 / 2.8 | 4/4 |
| zgui | 14.9 | 18.5 | 19.8 | 28.2 | 0.37 | 28.1 / 28.9 | 4/4 |
| egui | 13.4 | 36.4 | 117.4 | 345.8 | 10 | 349.8 / 343.0 | 4/4 |
| freya | 39.1 | 48.6 | 61.7 | 112.6 | 2.22 | 112.4 / 113.8 | 4/4 |
| gpui-kit | 62.4 | 258.8 | 312.7 | 452.1 | 9.64 | 452.0 / 452.7 | 4/4 |
| gpui-kit-fast | 47.5 | 59.7 | 88.9 | 153.8 | 3.21 | 153.8 / 156.5 | 4/4 |

**Menu** (`click-menu`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 2.1 | 1.9 | 1.8 | 2.0 | < 0.01 | 2.0 / 2.1 | 4/4 |
| zgui | 22.1 | 23.4 | 23.2 | 25.4 | 0.09 | 25.7 / 24.9 | 4/4 |
| egui | 13.7 | 37.8 | 119.6 | 362.9 | 11 | 362.9 / 364.4 | 4/4 |
| freya | 6.3 | 9.3 | 19.9 | 52.3 | 1.43 | 52.5 / 52.3 | 4/4 |
| gpui-kit | 7.3 | 20.4 | 55.0 | 154.6 | 4.51 | 152.9 / 158.1 | 4/4 |
| gpui-kit-fast | 5.8 | 12.3 | 31.3 | 89.0 | 2.56 | 88.0 / 93.2 | 4/4 |

**Sort** (`click-sort`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 1.9 | 2.8 | 6.0 | 14.7 | 0.40 | 15.6 / 13.8 | 4/4 |
| zgui | 2.4 | 4.9 | 13.4 | 40.4 | 1.18 | 42.5 / 37.5 | 4/4 |
| egui | 13.5 | 43.4 | 150.3 | 473.5 | 14 | 473.5 / 474.8 | 4/4 |
| freya | 4.7 | 8.4 | 18.7 | 59.5 | 1.70 | 60.2 / 58.4 | 4/4 |
| gpui-kit | 5.9 | 20.3 | 55.5 | 157.3 | 4.63 | 158.6 / 155.7 | 4/4 |
| gpui-kit-fast | 5.5 | 12.4 | 32.0 | 89.8 | 2.59 | 90.3 / 88.4 | 4/4 |

**Filter** (`click-filter`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 2.3 | 4.1 | 11.7 | 24.0 | 0.66 | 20.3 / 39.6 | 4/4 |
| zgui | 15.6 | 26.1 | 36.4 | 72.7 | 1.68 | 71.2 / 209.1 | 4/4 |
| egui | 13.0 | 40.7 | 145.4 | 383.1 | 11 | 368.7 / 463.8 | 4/4 |
| freya | 47.9 | 63.7 | 126.1 | 391.1 | 11 | 739.8 / 385.8 | 4/4 |
| gpui-kit | 62.2 | 240.8 | 319.7 | 465.7 | 10 | 460.4 / 475.9 | 4/4 |
| gpui-kit-fast | 50.2 | 61.5 | 89.9 | 154.9 | 3.18 | 147.8 / 183.6 | 4/4 |

**Search** (`key-search`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 2.6 | 4.4 | 11.3 | 39.5 | 1.16 | 39.5 / 110.8 | 4/4 |
| zgui | 5.1 | 14.3 | 35.4 | 106.8 | 3.12 | 106.8 / 617.1 | 4/4 |
| egui | 11.6 | 16.6 | 30.3 | 73.1 | 1.89 | 73.1 / 534.9 | 4/4 |
| freya | 6.7 | 29.0 | 210.0 | 1765.1 | 56 | 1765.1 / 2572.5 | 4/4 |
| gpui-kit | 6.3 | 7.2 | 6.8 | 10.0 | 0.11 | 10.0 / 366.3 | 4/4 |
| gpui-kit-fast | 6.3 | 8.5 | 14.6 | 41.5 | 1.10 | 41.5 / 229.8 | 4/4 |

**Messages** (`page-messages`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 3.9 | 13.8 | 37.5 | 110.5 | 3.26 | 110.5 / 122.8 | 4/4 |
| zgui | 13.4 | 66.0 | 159.5 | 459.2 | 13 | 459.2 / 635.9 | 1/4 |
| egui | 12.2 | 31.6 | 94.4 | 308.4 | 9.19 | 308.4 / 481.6 | 4/4 |
| freya | 9.3 | 49.7 | 284.7 | 2021.4 | 64 | 2021.4 / 883.1 | 4/4 |
| gpui-kit | 7.3 | 19.7 | 44.6 | 113.2 | 3.20 | 113.2 / 221.3 | 4/4 |
| gpui-kit-fast | 5.6 | 17.4 | 51.2 | 161.7 | 4.82 | 161.7 / 230.0 | 4/4 |

**Overview** (`page-overview`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 4.0 | 13.9 | 37.8 | 119.8 | 3.56 | 119.8 / 113.1 | 4/4 |
| zgui | 16.6 | 60.7 | 202.6 | 638.1 | 19 | 638.1 / 461.4 | 4/4 |
| egui | 14.4 | 46.1 | 155.5 | 482.5 | 14 | 482.5 / 308.4 | 4/4 |
| freya | 11.0 | 51.6 | 178.7 | 873.9 | 27 | 873.9 / 2028.1 | 1/4 |
| gpui-kit | 8.4 | 30.8 | 79.1 | 216.3 | 6.31 | 216.3 / 112.9 | 4/4 |
| gpui-kit-fast | 7.5 | 23.6 | 72.9 | 232.3 | 6.95 | 232.3 / 164.7 | 4/4 |

#### A second of scrolling and of the live updates (processor ms a second)

| App | 558 | 3.5k | 11k | 33k |
|---|---|---|---|---|
| quadra, scroll | – | 49 | 43 | 54 |
| quadra, live | 35 | 37 | 29 | 34 |
| zgui, scroll | – | 110 | 138 | 162 |
| zgui, live | 62 | 59 | 61 | 64 |
| egui, scroll | – | 1205 | 1350 | 2387 |
| egui, live | 117 | 460 | 999 | 997 |
| freya, scroll | – | 226 | 451 | 1002 |
| freya, live | 79 | 102 | 152 | 318 |
| gpui-kit, scroll | – | 931 | 1186 | 1479 |
| gpui-kit, live | 205 | 877 | 1002 | 1003 |
| gpui-kit-fast, scroll | – | 628 | 1108 | 1229 |
| gpui-kit-fast, live | 148 | 166 | 223 | 404 |

#### Startup, memory and idle

| App | Window ms (30 rows) | At rest after ms | Processor ms | At rest after ms (3000 rows) | Private MB (30) | Private MB (3000) | KB a row | Idle processor ms/s |
|---|---|---|---|---|---|---|---|---|
| quadra | 52 | 165 | 268 | 207 | 69.0 | 161.8 | 32.0 | 0.13 |
| zgui | 3184 | 3205 | 2978 | 3073 | 146.9 | 425.1 | 95.9 | 0.52 |
| egui | 299 | 485 | 326 | 1051 | 272.5 | 369.3 | 33.4 | 8.63 |
| freya | 295 | 461 | 199 | 739 | 59.2 | 381.0 | 110.9 | 4.00 |
| gpui-kit | 372 | 1317 | 238 | 1500 | 74.5 | 259.1 | 63.7 | 7.47 |
| gpui-kit-fast | 348 | 413 | 245 | 524 | 82.4 | 287.6 | 70.8 | 0.23 |

#### The virtual list

| App | 10,000 rows: private MB | 10,000 rows: at rest after ms | 10,000 rows: sort ms (there / back) | 10,000 rows: scroll ms/s | 1,000,000 rows: private MB | 1,000,000 rows: at rest after ms | 1,000,000 rows: sort ms (there / back) | 1,000,000 rows: scroll ms/s |
|---|---|---|---|---|---|---|---|---|
| quadra | 63.5 | 142 | 3.3 / 3.1 | 46 | 70.8 | 130 | 30.4 / 3.9 | 48 |
| zgui | 141.2 | 2738 | 8.0 / 7.8 | 116 | 145.2 | 3098 | 35.7 / 10.1 | 246 |
| egui | 268.9 | 436 | 9.3 / 9.8 | 169 | 272.6 | 436 | 32.4 / 10.6 | 159 |
| freya | 51.6 | 187 | 6.2 / 6.1 | 133 | 55.3 | 184 | 31.2 / 7.7 | 133 |
| gpui-kit | 69.9 | 1367 | 6.7 / 7.3 | 141 | 73.8 | 4850 | 29.8 / 6.3 | 135 |
| gpui-kit-fast | 73.2 | 230 | 4.7 / 4.0 | 209 | 76.9 | 240 | 28.8 / 3.8 | 211 |

### What was changed in Quadra

Each its own commit. The in-process figures are the dashboard at 3,000 rows (33,228
elements), the CPU alone, each binary in turns against the one before it; the machine was
not at rest for all of them, so they are given as what the turns ranged over.

1. **A new order of children was a search of the list for each child** (2a0edb35), in the
   node tree and in the layout tree: 4.5 million comparisons in each for a sort of 3,000
   rows. A sort without a listener 5.0 to 6.8 ms, then 2.4 to 3.6.
2. **The hit test looked at every row of a long column** (ee3bfb32) to turn away those
   outside the band its layer is painted for. Where 16 children or more are in a line
   down their box, the band's are now found by halving (specs/09, "Hit testing"). A
   refresh of a scroll 0.46 to 0.61 ms, then 0.03 to 0.05; the hover of a row 0.18 ms,
   then 0.06; the toggle 0.45, then 0.19. Nothing is kept but whether a node's children
   are such a line, looked at once after a layout.
3. **A row of a keyed list is a node for a listener** (ae55484a), as the content of a
   scroll is, unless it has a role: a sort tells the rows and not the texts in them
   (3,000 nodes without a name where 15,000 texts were), and so does anything that
   moves the table. With a listener: the toggle, which moves the table, 3.0 to 4.6 ms,
   then 0.4 to 0.6; a sort 13.2 to 18.5, then 9.8 to 12.9; a status 14.7 to 22.2, then
   13.4 to 18.0. The role is `Role::Moved` now (`Role::Scrolled` before): a breaking
   change, as that role's coming was (5db02675). A page that is made has 3,000 nodes
   more to tell; that did not show in what its turns ranged over.
4. **An update asked each node many times what tells its changes** (dc859d51): every change
   asked every node above it, up to the window, and a text asked each row and scroll
   above it what it means. Found by timing the parts of an update in place, after the
   sort's gain in 3 was smaller than its count of nodes promised. The parts (finding
   what tells the changes, the walk, the listener's nodes kept): the overview made
   again 17.9, 10.8 and 3.2 ms, then 10.6, 10.9 and 1.8; the search 21.1, 15.2 and 1.6,
   then 12.1, 12.9 and 1.0; a sort 0.7, 4.9 and 1.0, then 0.6, 4.3 and 0.5.

### What is left

- **The walk of an update** is now most of what a listener costs a sort (4.3 of 5.4 ms)
  and a third of a page that is made (11 ms): it enters every box under the node it
  tells, some 100 ns a box. Where in a box that goes was not taken apart.
- **A sort from outside** is 14.7 ms, where it costs the tree some 2.5 ms and telling a listener some 5.5:
  the rest is the adapter's part of 3,000 nodes, and the frame.
- **A page that is made** is still what grows fastest (the messages 110 ms, the
  overview 120 at 3,000 rows from outside).
- **The paint walk** tries each child of a long column against the band as the hit test
  did (some 25 ns a row, when a scroll passes its band): the same search would do.
- **The virtual list** pays a little for the two first changes, from inside (the base
  and the last binary in turns, twice each, at 10,000 and at 1,000,000 rows): a refresh
  of a scroll 0.018 to 0.021 ms, then 0.021 to 0.023; its rows are a new list of
  children at every recycle, and the hit test looks at its line of them again after
  each layout. Quadra's list cells from outside were not measured with the last binary.
- Not measured this day: the resize storm; a response timed by the system's event
  tracing (it needs elevation).

### The wait of moves, with the display on

The night left open what the wait of moves saves on a display that refreshes (its fix 4:
moves alone are told to a listener when they rest), and whether its 7 ms on a page in the
rig is real. The last binary's real window at 3,000 rows, from outside, with the wait and
without it (`DASHBOARD_REST=0`) in turns, twice each, from 10:57 to 11:05:

| | With the wait | Without |
|---|---|---|
| A second of scrolling (ms) | 43.8, 59.5 | 91.6, 78.2 |
| The messages page, and back (ms) | 104.1 / 108.5, 99.4 / 105.7 | 101.8 / 107.7, 102.1 / 109.1 |
| The overview, and back (ms) | 105.6 / 100.6, 105.4 / 98.6 | 105.0 / 101.9, 109.6 / 102.0 |
| A sort (ms) | 15.5, 16.6 | 16.9, 13.1 |

So it saves some 20 to 45 ms of a second of scrolling, a third to a half of it, and costs
a page nothing that shows: the 7 ms of the rig are not in the real window. It stays.

## 2026-12-04 — gui-bench on Windows: six apps on this machine (on 5db02675)

The user's request (2026-12-03, for the night): the whole of gui-bench on Windows, measured
as the original measures where that can be kept; egui, Freya, GPUI, gpui-fast, zgui and
Quadra (the CPU alone, and with the GPU) on this machine, one after another; every figure
that can be had; and what the figures find in Quadra fixed and measured again. What is
measured and how: specs/14, "The benchmark's apps on Windows" and "A dashboard that grows".

**Two harnesses, and why.** The benchmark's harness is a Wayland compositor that stamps
another process's frames. On Windows those stamps need the system's event tracing, and that
needs elevation, which an unattended run does not have and does not ask for. So:

- `tools/guibench.sh` measures **all six apps from outside, the same way**: each is the
  benchmark's app, unchanged, a process with a real window, driven by messages posted to
  the window at the benchmark's points, and measured as a process. What it gives is what an
  interaction **costs the process's processor until it rests**, a second of scrolling and of
  the live updates, startup, memory and idle. It is a cost, not a latency.
- `tools/dashboard.sh` measures **Quadra alone from inside**, as on 2026-12-03: a response
  from the input to the end of the GPU's work, and for the CPU alone. These are the rows
  "Quadra GPU" and "Quadra CPU"; no other app has them here.

**What of the original is kept:** the apps as the benchmark's repository has them at
`09e4a1f` (its lock files, its toolchain `nightly-2026-04-16`, release builds), their command
line, the sizes (30, 300, 1,000 and 3,000 rows; the list of 10,000 and 1,000,000), the
points and keys of the probes, a second input that brings the state back (measured too:
"there / back"), startup, memory, idle. The counts of samples are the benchmark's (18 a
probe; the hovers' 30) with the display on; this night's are a third of them, each two
seconds long (below).

**What is not, and what it means for a number:**

| The original | Here | So |
|---|---|---|
| A response timed by the compositor: input to the commit and the end of the GPU's work | The processor time of the app's process from the input until it rests for 150 ms | A cost, not a latency: every thread's work, every frame the input sets off; no wait for the GPU. Capacity at 144 Hz cannot be read from it |
| Input through the compositor | Messages posted to the window | The real pointer is elsewhere: the hover probes are left out without `--pointer` (an attended run) |
| The response looked for in the screen's pixels | The window's picture (`PrintWindow`) | No picture of Freya's window, and egui's never showed a change; with the display off the others' pictures lag or are stale. "Seen" in the tables is at how many sizes the picture agreed |
| A key as the compositor sends it | The key's down and, 30 ms later, its up, posted; the app's loop makes the character | A key costs what it costs; a sample cannot be shorter than 30 ms |
| A display of 144 Hz, frames missed counted | Inputs at 144 a second by the clock, the processor used in the second | Frames missed are not counted from outside |
| The wheel in pixels | The wheel in notches (9.6 in a second) | A notch is each toolkit's own distance |
| The resize storm | – | Not measured |

**The night's conditions, which a reader must know.** The run was unattended: the display
was off (the harness read one refresh a second from the compositor's own count, which
the day's entry above found says nothing: it reads the same with the display on) and
nothing was verified by eye. What an app draws is paced by the compositor:
its frames then come up to two seconds after an input, in pieces, and a present may block
for a quarter of a second. So a sample here is the processor the process used in the two
seconds after the input and until it rested, less what it uses idle in that time, and the
cost of a second of scrolling or of the spinner is of that state and compares the apps
only in it. The harness does not turn the display on or post input as the user: the
machine locks itself by policy, and a run must not work around that. (The session's count
of seconds without input was set back by each run of the gate, some five times in the
night; which of its tests does that was not found. Nothing of the benchmark's did.) An attended run in the
morning (`tools/guibench.sh --pointer`, display on) gives the hovers, pictures that verify,
and paced numbers of a display that refreshes.

### The six apps from outside

`tools/guibench.sh`, 2026-12-04 from 01:21 to 03:03, one app after another, nothing else
running: 36 cells (an app at a size), all of them with the compositor at one refresh a
second, no response that never came to rest. Quadra's rows are of its last binary
(`bench/dashboard` at 5db02675, fix 5 below), measured alone the same night under the same
conditions, from 05:14 to 05:31; in the run of the six its binary had fix 4 and not
fixes 3 and 5, and what differs between the two, a second of scrolling, is in fix 5's
numbers. Its cell
of 30 rows is of 05:48, measured again: in the run of 05:14 the first two starts of the
window took 441 and 94 ms, where the 23 other starts of the night took 27 to 51. Elements
as the benchmark's spec counts them: 558, 3.5k, 11k and 33k are 30, 300, 1,000 and 3,000
rows. The hover probes are not here: they need the real pointer.

**Who listens.** A window on this machine is asked for its accessibility tree within half a
second of showing (`WM_GETOBJECT` for the client object; the sender was not found, and the
user's desktop was not changed to be rid of it). So every number of Quadra's below has in
it what telling a listener costs: Quadra builds its semantic tree when asked and sends each
change. The lock files of the other five name AccessKit's Windows adapter as well; whether
each of them builds a tree when asked, and what of it it sends again, was not looked into.

#### What an interaction costs the process (processor ms until it rests, the median)

Seen: at how many of the sizes the window's picture showed the response and its way back;
`–` where the toolkit gives no picture. `!n`: n responses never came to rest.

**Type** (`key-type`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 9.1 | 10.0 | 9.4 | 8.2 | < 0.01 | 8.2 / 9.6 | 1/4 |
| egui | 20.7 | 33.0 | 77.3 | 187.0 | 5.12 | 187.0 / 184.6 | 0/4 |
| freya | 3.6 | 7.2 | 11.0 | 23.6 | 0.59 | 23.6 / 23.6 | – |
| gpui-kit | 33.0 | 54.8 | 184.8 | 476.9 | 14 | 476.9 / 479.7 | 2/4 |
| gpui-kit-fast | 25.7 | 32.2 | 29.1 | 39.2 | 0.35 | 39.2 / 40.2 | 2/4 |
| zgui | 11.1 | 10.4 | 10.1 | 8.6 | < 0.01 | 8.6 / 10.6 | 1/4 |

**Toggle** (`click-compare`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 10.9 | 10.1 | 12.2 | 15.3 | 0.15 | 18.7 / 15.3 | 4/4 |
| egui | 5.9 | 25.5 | 75.9 | 221.4 | 6.59 | 228.1 / 221.4 | 0/4 |
| freya | 33.6 | 27.4 | 62.9 | 84.9 | 1.70 | 90.6 / 84.9 | – |
| gpui-kit | 20.1 | 62.5 | 157.4 | 289.0 | 7.92 | 316.0 / 285.6 | 4/4 |
| gpui-kit-fast | 21.7 | 32.0 | 49.3 | 103.7 | 2.47 | 108.0 / 103.5 | 4/4 |
| zgui | 9.5 | 11.3 | 13.5 | 20.3 | 0.32 | 23.2 / 20.3 | 4/4 |

**Menu** (`click-menu`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 1.7 | 1.9 | 2.7 | 3.1 | 0.04 | 3.3 / 3.1 | 4/4 |
| egui | 11.7 | 24.4 | 79.1 | 233.1 | 6.88 | 234.3 / 233.1 | 0/4 |
| freya | 4.7 | 5.7 | 17.4 | 40.5 | 1.12 | 39.4 / 43.1 | – |
| gpui-kit | 10.5 | 25.0 | 59.5 | 147.4 | 4.16 | 167.9 / 141.2 | 4/4 |
| gpui-kit-fast | 8.6 | 16.1 | 35.5 | 89.0 | 2.46 | 89.0 / 89.0 | 4/4 |
| zgui | 14.2 | 16.4 | 12.5 | 14.7 | < 0.01 | 21.1 / 14.7 | 4/4 |

**Sort** (`click-sort`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 10.8 | 15.7 | 27.0 | 56.0 | 1.37 | 56.0 / 56.6 | 4/4 |
| egui | 11.5 | 30.7 | 101.8 | 323.6 | 9.69 | 323.8 / 323.6 | 0/4 |
| freya | 7.0 | 15.1 | 27.2 | 69.9 | 1.89 | 73.2 / 69.9 | – |
| gpui-kit | 10.2 | 24.8 | 55.3 | 149.3 | 4.23 | 149.3 / 149.9 | 4/4 |
| gpui-kit-fast | 8.2 | 15.7 | 36.1 | 91.5 | 2.55 | 94.4 / 89.7 | 4/4 |
| zgui | 7.1 | 6.0 | 13.7 | 39.1 | 1.04 | 42.7 / 38.1 | 4/4 |

**Filter** (`click-filter`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 11.1 | 16.5 | 26.0 | 59.1 | 1.46 | 47.0 / 65.7 | 4/4 |
| egui | 8.1 | 28.3 | 80.5 | 310.8 | 9.40 | 253.6 / 357.6 | 0/4 |
| freya | 37.4 | 58.4 | 108.3 | 334.1 | 9.20 | 647.9 / 322.6 | – |
| gpui-kit | 21.9 | 49.1 | 119.8 | 292.3 | 8.23 | 222.0 / 435.9 | 4/4 |
| gpui-kit-fast | 23.4 | 32.2 | 51.0 | 98.9 | 2.28 | 94.5 / 129.3 | 4/4 |
| zgui | 11.5 | 17.5 | 24.3 | 63.0 | 1.56 | 62.9 / 184.9 | 4/4 |

**Search** (`key-search`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 10.5 | 12.4 | 20.9 | 40.3 | 0.92 | 40.3 / 98.2 | 4/4 |
| egui | 18.3 | 17.0 | 30.3 | 66.2 | 1.55 | 66.2 / 376.9 | 0/4 |
| freya | 9.7 | 29.2 | 193.4 | 1475.4 | 47 | 1475.4 / 2201.6 | – |
| gpui-kit | 35.4 | 40.1 | 42.9 | 39.9 | 0.07 | 39.9 / 762.9 | 4/4 |
| gpui-kit-fast | 39.8 | 43.7 | 53.8 | 75.2 | 1.07 | 75.2 / 245.6 | 4/4 |
| zgui | 14.8 | 22.1 | 41.4 | 107.4 | 2.85 | 107.4 / 537.0 | 4/4 |

**Messages** (`page-messages`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 3.4 | 13.1 | 31.8 | 95.3 | 2.80 | 95.3 / 105.5 | 0/4 |
| egui | 10.4 | 25.3 | 67.7 | 216.8 | 6.38 | 216.8 / 331.7 | 0/4 |
| freya | 11.7 | 43.8 | 243.4 | 1728.9 | 55 | 1728.9 / 753.9 | – |
| gpui-kit | 10.5 | 20.8 | 51.5 | 109.7 | 3.01 | 109.7 / 201.9 | 4/4 |
| gpui-kit-fast | 9.1 | 22.3 | 57.1 | 161.5 | 4.68 | 161.5 / 219.8 | 4/4 |
| zgui | 14.8 | 52.8 | 137.9 | 372.5 | 11 | 372.5 / 549.0 | 0/4 |

**Overview** (`page-overview`)

| App | 558 | 3.5k | 11k | 33k | Slope ms/1k | There / back at 33k | Seen |
|---|---|---|---|---|---|---|---|
| quadra | 3.6 | 11.2 | 34.2 | 103.8 | 3.09 | 103.8 / 96.0 | 4/4 |
| egui | 11.9 | 33.2 | 106.7 | 329.0 | 9.82 | 329.0 / 214.9 | 0/4 |
| freya | 11.0 | 45.3 | 156.1 | 747.9 | 23 | 747.9 / 1750.1 | – |
| gpui-kit | 12.2 | 28.4 | 87.4 | 199.8 | 5.73 | 199.8 / 112.0 | 4/4 |
| gpui-kit-fast | 11.4 | 29.2 | 75.6 | 220.5 | 6.42 | 220.5 / 158.9 | 4/4 |
| zgui | 19.2 | 57.6 | 170.0 | 535.4 | 16 | 535.4 / 391.8 | 4/4 |

#### A second of scrolling and of the live updates (processor ms a second)

| App | 558 | 3.5k | 11k | 33k |
|---|---|---|---|---|
| quadra, scroll | – | 30 | 42 | 89 |
| quadra, live | 3 | 3 | 3 | 4 |
| egui, scroll | – | 1098 | 1222 | 1930 |
| egui, live | 40 | 171 | 994 | 995 |
| freya, scroll | – | 97 | 225 | 518 |
| freya, live | 24 | 37 | 56 | 106 |
| gpui-kit, scroll | – | 167 | 447 | 1250 |
| gpui-kit, live | 20 | 61 | 186 | 529 |
| gpui-kit-fast, scroll | – | 98 | 211 | 545 |
| gpui-kit-fast, live | 16 | 20 | 18 | 35 |
| zgui, scroll | – | 35 | 50 | 57 |
| zgui, live | 7 | 8 | 9 | 12 |

#### Startup, memory and idle

| App | Window ms (30 rows) | At rest after ms | Processor ms | At rest after ms (3000 rows) | Private MB (30) | Private MB (3000) | KB a row | Idle processor ms/s |
|---|---|---|---|---|---|---|---|---|
| quadra | 27 | 133 | 211 | 158 | 68.1 | 158.9 | 31.3 | 0.01 |
| egui | 391 | 524 | 287 | 967 | 270.5 | 365.6 | 32.8 | 1.16 |
| freya | 258 | 299 | 160 | 1141 | 59.2 | 381.4 | 111.1 | 2.52 |
| gpui-kit | 247 | 288 | 189 | 590 | 77.9 | 307.8 | 79.2 | 0.83 |
| gpui-kit-fast | 227 | 468 | 194 | 535 | 78.6 | 287.0 | 71.9 | 0.03 |
| zgui | 2548 | 2568 | 2395 | 3044 | 146.2 | 425.4 | 96.3 | 0.59 |

#### The virtual list

| App | 10,000 rows: private MB | 10,000 rows: at rest after ms | 10,000 rows: sort ms (there / back) | 10,000 rows: scroll ms/s | 1,000,000 rows: private MB | 1,000,000 rows: at rest after ms | 1,000,000 rows: sort ms (there / back) | 1,000,000 rows: scroll ms/s |
|---|---|---|---|---|---|---|---|---|
| quadra | 60.3 | 139 | 2.3 / 4.0 | 19 | 69.8 | 138 | 25.7 / 7.9 | 20 |
| egui | 268.3 | 368 | 9.5 / 8.2 | 77 | 272.2 | 354 | 30.6 / 9.5 | 75 |
| freya | 51.7 | 370 | 3.8 / 9.4 | 64 | 55.3 | 347 | 29.0 / 5.6 | 62 |
| gpui-kit | 71.5 | 287 | 10.9 / 8.9 | 27 | 75.4 | 350 | 37.9 / 11.7 | 28 |
| gpui-kit-fast | 72.8 | 339 | 6.5 / 8.8 | 33 | 76.5 | 320 | 36.3 / 13.0 | 30 |
| zgui | 141.4 | 2932 | 8.7 / 11.9 | 53 | 145.0 | 2772 | 31.4 / 13.7 | 117 |

### Reading the tables

At 3,000 rows (33k elements), the least first; ms of processor, a second of scrolling and of
the live updates in ms a second:

| What | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|
| Type | quadra 8.2 | zgui 8.6 | freya 23.6 | gpui-kit-fast 39.2 | egui 187.0 | gpui-kit 476.9 |
| Toggle | quadra 15.3 | zgui 20.3 | freya 84.9 | gpui-kit-fast 103.7 | egui 221.4 | gpui-kit 289.0 |
| Menu | quadra 3.1 | zgui 14.7 | freya 40.5 | gpui-kit-fast 89.0 | gpui-kit 147.4 | egui 233.1 |
| Sort | zgui 39.1 | quadra 56.0 | freya 69.9 | gpui-kit-fast 91.5 | gpui-kit 149.3 | egui 323.6 |
| Filter | quadra 59.1 | zgui 63.0 | gpui-kit-fast 98.9 | gpui-kit 292.3 | egui 310.8 | freya 334.1 |
| Search | gpui-kit 39.9 | quadra 40.3 | egui 66.2 | gpui-kit-fast 75.2 | zgui 107.4 | freya 1475.4 |
| Search, back | quadra 98.2 | gpui-kit-fast 245.6 | egui 376.9 | zgui 537.0 | gpui-kit 762.9 | freya 2201.6 |
| Messages | quadra 95.3 | gpui-kit 109.7 | gpui-kit-fast 161.5 | egui 216.8 | zgui 372.5 | freya 1728.9 |
| Overview | quadra 103.8 | gpui-kit 199.8 | gpui-kit-fast 220.5 | egui 329.0 | zgui 535.4 | freya 747.9 |
| A second of scrolling | zgui 57 | quadra 89 | freya 518 | gpui-kit-fast 545 | gpui-kit 1250 | egui 1930 |
| A second of live updates | quadra 4 | zgui 12 | gpui-kit-fast 35 | freya 106 | gpui-kit 529 | egui 995 |
| Until the window, 30 rows (ms) | quadra 27 | gpui-kit-fast 227 | gpui-kit 247 | freya 258 | egui 391 | zgui 2548 |
| Memory, 30 rows (private MB) | freya 59.2 | quadra 68.1 | gpui-kit 77.9 | gpui-kit-fast 78.6 | zgui 146.2 | egui 270.5 |
| Memory, 3,000 rows (private MB) | quadra 158.9 | gpui-kit-fast 287.0 | gpui-kit 307.8 | egui 365.6 | freya 381.4 | zgui 425.4 |
| Idle (ms a second), 30 rows | quadra 0.01 | gpui-kit-fast 0.03 | zgui 0.59 | gpui-kit 0.83 | egui 1.16 | freya 2.52 |

**What the numbers are not.** They are costs to the process, every thread of it, in two
seconds: not what a user waits. A sample two seconds long has a floor of a few ms of
whatever the app does in two seconds with the pointer in it and a field focused (Type is
some 9 ms at every size for Quadra and for zgui; in Quadra the key itself is under 0.1 ms
of the CPU, below). The apps are the benchmark's, written by its rules, so a number is of
the app as much as of the toolkit; zgui's 2.5 s to its window is 2.4 s of processor at
every size and was not looked into.

**Quadra from outside against Quadra from inside** (the CPU alone with a listener, below;
3,000 rows): the menu 3.1 ms outside and 0.1 inside, the toggle 15.3
and 2.9, a sort 56.0 and 16.4, a status hidden 47.0 and
13.9 (shown 65.7 and 29.6), the search 40.3 and 19.4
(back 98.2 and 78.7), the messages page 95.3 and 74.6, the
overview 103.8 and 78.5; a second of scrolling 89 ms outside,
where 144 refreshes of a glide are 56 ms inside. The two agree in order and in
what grows. Outside is more by a few ms where nothing is told to the listener and by 15 to
40 ms where the orders move or are made: the system's adapter taking the nodes it is sent
(the inside's listener is a table of nodes) and the frames' part on the driver's threads.

### Quadra from inside: with the GPU, and the CPU alone

`tools/dashboard.sh` at 5db02675, as on 2026-12-03 (the entry below
says how): the rows "Quadra GPU" (a response to the end of the GPU's work, the benchmark's
definition) and "Quadra CPU" of the comparison, which no other app has on this machine, and
the CPU alone again with a listener that takes every update. A page that is made varies
by some 10 % between runs of one binary this night (the messages 61 to 69 ms of the CPU).

#### A response, to the end of the GPU's work

Elements as the spec counts them (Quadra's nodes): 558 (743), 3.5k (4,793), 11k (15,293), 33k (45,293)

| Probe | 558: median (p95) ms | 3.5k: median (p95) ms | 11k: median (p95) ms | 33k: median (p95) ms | Slope ms/1k | Capacity at 144 Hz |
|---|---|---|---|---|---|---|
| Hover row | 2.5 (2.7) | 2.5 (2.6) | 2.5 (2.8) | 2.6 (2.8) | < 0.01 | ≥ 33k |
| Hover nav | 2.5 (4.5) | 2.5 (4.4) | 2.5 (3.4) | 2.5 (3.7) | < 0.01 | ≥ 33k |
| Type | 2.3 (2.4) | 3.3 (3.4) | 4.8 (5.0) | 4.8 (5.0) | 0.06 | ≥ 33k |
| Toggle | 2.9 (3.0) | 2.8 (3.1) | 2.9 (3.0) | 3.1 (3.3) | < 0.01 | ≥ 33k |
| Menu | 2.6 (2.7) | 2.6 (2.8) | 2.7 (2.8) | 2.9 (3.6) | 0.01 | ≥ 33k |
| Sort | 2.8 (3.0) | 2.9 (3.6) | 3.7 (4.2) | 7.7 (8.2) | 0.16 | 25k |
| Filter | 2.9 (3.1) | 3.3 (4.0) | 4.5 (7.5) | 10.3 (23.5) | 0.23 | 9.7k |
| Search | 2.4 (3.4) | 3.1 (6.7) | 7.2 (19.0) | 21.9 (63.4) | 0.61 | 3.6k |
| Messages | 3.8 (4.1) | 9.3 (13.6) | 23.8 (24.9) | 76.5 (109.1) | 2.24 | 1.3k |
| Overview | 3.8 (4.2) | 9.1 (10.2) | 23.4 (24.8) | 66.5 (79.5) | 1.93 | 1.6k |

key-search: 558: hides every order 2.2 ms, brings them back 3.3 ms; 3.5k: hides every order 3.0 ms, brings them back 6.6 ms; 11k: hides every order 6.6 ms, brings them back 18.5 ms; 33k: hides every order 20.9 ms, brings them back 61.0 ms

click-filter: 558: hides a status 2.9 ms, shows it 3.0 ms; 3.5k: hides a status 3.1 ms, shows it 3.9 ms; 11k: hides a status 4.2 ms, shows it 7.3 ms; 33k: hides a status 9.6 ms, shows it 21.2 ms

click-sort: 558: sorts 2.8 ms, unsorts 2.9 ms; 3.5k: sorts 3.0 ms, unsorts 2.9 ms; 11k: sorts 3.7 ms, unsorts 3.7 ms; 33k: sorts 8.0 ms, unsorts 7.6 ms

#### Refreshes missed at 144 Hz (modelled), to the end of the GPU's work

| Measurement | 558 | 3.5k | 11k | 33k | Holds 144 Hz up to |
|---|---|---|---|---|---|
| Glide | – | 0.7 % | 1.4 % | 1.4 % | 3.5k |
| Fling | – | 1.4 % | 1.4 % | 1.4 % | < 3.5k |
| Live | 1.0 % | 1.0 % | 1.0 % | 1.0 % | < 558 |

#### The virtual list, to the end of the GPU's work

| Rows | Nodes | Hover row: median (p95) ms | Sort: median ms, there / back | Glide missed | Fling missed |
|---|---|---|---|---|---|
| 10,000 | 287 | 2.0 (3.9) | 2.5 / 2.2 | 0.7 % | 0.7 % |
| 1,000,000 | 287 | 2.0 (2.2) | 27.8 / 3.8 | 0.7 % | 0.7 % |

#### A response, the CPU alone

Elements as the spec counts them (Quadra's nodes): 558 (743), 3.5k (4,793), 11k (15,293), 33k (45,293)

| Probe | 558: median (p95) ms | 3.5k: median (p95) ms | 11k: median (p95) ms | 33k: median (p95) ms | Slope ms/1k | Capacity at 144 Hz |
|---|---|---|---|---|---|---|
| Hover row | 0.0 (0.0) | 0.0 (0.0) | 0.1 (0.1) | 0.2 (0.2) | < 0.01 | ≥ 33k |
| Hover nav | 0.0 (0.0) | 0.0 (0.0) | 0.0 (0.0) | 0.0 (0.0) | < 0.01 | ≥ 33k |
| Type | 0.0 (0.0) | 0.0 (0.0) | 0.0 (0.1) | 0.0 (0.0) | < 0.01 | ≥ 33k |
| Toggle | 0.1 (0.1) | 0.1 (0.2) | 0.2 (0.3) | 0.4 (0.5) | < 0.01 | ≥ 33k |
| Menu | 0.0 (0.1) | 0.0 (0.0) | 0.0 (0.1) | 0.0 (0.1) | < 0.01 | ≥ 33k |
| Sort | 0.1 (0.2) | 0.2 (0.3) | 0.8 (1.0) | 5.3 (6.8) | 0.17 | ≥ 33k |
| Filter | 0.2 (0.2) | 0.5 (1.1) | 2.1 (4.5) | 9.3 (19.9) | 0.29 | 15k |
| Search | 0.1 (0.4) | 1.0 (4.0) | 3.9 (15.3) | 18.9 (56.1) | 0.59 | 5.7k |
| Messages | 0.8 (1.0) | 5.3 (6.0) | 19.4 (22.2) | 72.1 (95.9) | 2.22 | 4k |
| Overview | 0.9 (1.1) | 4.8 (6.3) | 18.0 (20.4) | 57.1 (65.8) | 1.74 | 3.9k |

key-search: 558: hides every order 0.1 ms, brings them back 0.4 ms; 3.5k: hides every order 0.8 ms, brings them back 3.7 ms; 11k: hides every order 3.4 ms, brings them back 14.8 ms; 33k: hides every order 17.4 ms, brings them back 54.7 ms

click-filter: 558: hides a status 0.1 ms, shows it 0.2 ms; 3.5k: hides a status 0.3 ms, shows it 1.1 ms; 11k: hides a status 1.1 ms, shows it 4.2 ms; 33k: hides a status 6.8 ms, shows it 18.8 ms

click-sort: 558: sorts 0.1 ms, unsorts 0.1 ms; 3.5k: sorts 0.2 ms, unsorts 0.2 ms; 11k: sorts 0.9 ms, unsorts 0.8 ms; 33k: sorts 5.6 ms, unsorts 5.1 ms

#### Refreshes missed at 144 Hz (modelled), the CPU alone

| Measurement | 558 | 3.5k | 11k | 33k | Holds 144 Hz up to |
|---|---|---|---|---|---|
| Glide | – | 0.0 % | 0.0 % | 0.0 % | ≥ 33k |
| Fling | – | 0.0 % | 0.0 % | 0.0 % | ≥ 33k |
| Live | 0.0 % | 0.0 % | 0.0 % | 0.0 % | ≥ 33k |

#### The virtual list, the CPU alone

| Rows | Nodes | Hover row: median (p95) ms | Sort: median ms, there / back | Glide missed | Fling missed |
|---|---|---|---|---|---|
| 10,000 | 287 | 0.0 (0.0) | 0.3 / 0.2 | 0.0 % | 0.0 % |
| 1,000,000 | 287 | 0.0 (0.1) | 24.7 / 1.0 | 0.0 % | 0.0 % |

#### With a listener to the window's semantics, the CPU alone

## A response, the CPU alone

Elements as the spec counts them (Quadra's nodes): 558 (743), 3.5k (4,793), 11k (15,293), 33k (45,293)

| Probe | 558: median (p95) ms | 3.5k: median (p95) ms | 11k: median (p95) ms | 33k: median (p95) ms | Slope ms/1k | Capacity at 144 Hz |
|---|---|---|---|---|---|---|
| Hover row | 0.0 (0.1) | 0.0 (0.0) | 0.1 (0.1) | 0.2 (0.2) | < 0.01 | ≥ 33k |
| Hover nav | 0.0 (0.0) | 0.0 (0.0) | 0.0 (0.0) | 0.0 (0.0) | < 0.01 | ≥ 33k |
| Type | 0.0 (0.0) | 0.0 (0.0) | 0.0 (0.0) | 0.0 (0.0) | < 0.01 | ≥ 33k |
| Toggle | 0.1 (0.3) | 0.3 (0.7) | 0.7 (1.3) | 2.9 (3.7) | 0.08 | ≥ 33k |
| Menu | 0.1 (0.1) | 0.0 (0.1) | 0.0 (0.1) | 0.1 (0.3) | < 0.01 | ≥ 33k |
| Sort | 0.1 (0.3) | 0.9 (1.2) | 3.4 (4.3) | 16.4 (18.4) | 0.51 | 16k |
| Filter | 0.3 (0.4) | 1.5 (2.3) | 4.0 (7.9) | 14.5 (32.9) | 0.44 | 9.9k |
| Search | 0.1 (0.6) | 1.4 (6.8) | 5.7 (22.4) | 21.7 (80.1) | 0.67 | 3.6k |
| Messages | 1.0 (1.3) | 5.9 (6.5) | 22.2 (24.9) | 74.6 (81.1) | 2.28 | 3.7k |
| Overview | 1.2 (1.8) | 6.2 (7.7) | 23.0 (25.1) | 78.5 (85.3) | 2.40 | 3.1k |

key-search: 558: hides every order 0.1 ms, brings them back 0.5 ms; 3.5k: hides every order 1.2 ms, brings them back 6.5 ms; 11k: hides every order 4.7 ms, brings them back 19.9 ms; 33k: hides every order 19.4 ms, brings them back 78.7 ms

click-filter: 558: hides a status 0.2 ms, shows it 0.3 ms; 3.5k: hides a status 0.9 ms, shows it 2.1 ms; 11k: hides a status 3.3 ms, shows it 7.7 ms; 33k: hides a status 13.9 ms, shows it 29.6 ms

click-sort: 558: sorts 0.1 ms, unsorts 0.1 ms; 3.5k: sorts 0.9 ms, unsorts 0.9 ms; 11k: sorts 3.4 ms, unsorts 3.3 ms; 33k: sorts 16.9 ms, unsorts 15.0 ms

### What the figures found in Quadra, and what was done

Each with its own commit; the dashboard at 3,000 rows (33,228 elements, 45,293 nodes).

1. **The hit test walked every node of a scrolled content** (897a6168): the CPU alone, the
   hover of a row 3.9 ms to 0.2, the toggle 8.2 to 0.4, a sort 15.4 to 3.9, a refresh of a
   glide 28 ms to under 1 (67 % of the refreshes of 144 Hz missed, then none).
2. **A listener was sent the subtree of the node around a change** (166c0d44), found once
   it was known that a window here always has a listener: the CPU alone with a listener
   (`DASHBOARD_LISTEN=1`), the menu 9.04 ms to 0.08, the toggle 12.18 to 3.26, a status
   29.20 from 34.45, a sort 15.40 from 16.95, the search 77.46 from 94.18. Without a
   listener nothing changed (the toggle 0.39, a sort 4.29).
3. **A box that says nothing was asked what it means** on every walk of an update
   (656bb468): with a listener the toggle 3.26 ms to 3.06, a sort 15.40 to 14.56, a status
   29.20 to 27.56.
4. **A listener was told of every move at once** (54edddd1): a scroll moves every node
   under it, and each frame of it sent them all. Moves alone now wait until they rest for
   100 ms, or a second after the first; a change is still told at once. In the real window
   with the display off, a second of scrolling (144 wheel messages) cost 218, 270 and 331
   ms of processor told at once (`DASHBOARD_REST=0`) and 218, 222 and 225 ms resting:
   little, because that compositor lets four frames a second through, so there was little
   to hold back. What it is for is a display that refreshes, where each frame was an
   update, and that was not measured this night. **What it costs, not explained:** from
   inside with a listener a page made reads some 7 ms more since this commit (the messages
   67 ms before it and 74 with it, the overview 75 and 81, three builds of each in turns;
   73 and 79 on the last commit). The updates' lists, the nodes sent and the time of the
   walk are the same in both, measured in place; the turn of the loop it asks for was
   taken out and the cost stayed; with the wait compiled out it is gone (66 and 75).
   Without a listener nothing differs (61 and 59 in both).
   In the real window, from outside, two runs with the wait and two without
   (`DASHBOARD_REST=0`) in turns: the messages page 99 and 99 ms with it, 93 and 94
   without (its way back 108 and 108, 104 and 102); the overview 103 and 100, 103 and 101;
   a status 56 and 54, 53 and 52; the toggle 16 and 18, 18 and 20; a second of scrolling
   95 and 97, 103 and 94. So some 5 of the rig's 7 ms show on one of the two pages and
   nothing on the other, inside what two samples of one run differ by: not settled.
5. **A scroll told a listener every node under it** (5db02675), each with its new place in
   the window. Taken apart in the real window first (the binary of fix 4): a second of 144
   wheel messages 135 to 140 ms of processor and 80 to 90 after it; a second of 16
   messages the same; one notch alone 34 to 42 ms and 4 to 7 after. So the cost was not of
   the wheel messages nor of the frames (some four a second, their passes in
   microseconds) but of each update told. A listener is now given a node's place from the
   corner of the node that holds it, which the system's adapter takes as a transform and
   adds up, and what a scroll moves is a node of its own that a reader is not shown
   (specs/12, "A place is given from the node around"): a scroll tells one node. The
   same second of 144 messages: 50 to 54 ms and 27 to 32 after; one notch 5 to 10 ms and
   4 to 5 after. From outside, a second of scrolling 49, 96 and 234 ms at 300, 1,000 and
   3,000 rows became 30, 42 and 89 (the virtual list's 22 and 23 read 19 and 20,
   and 12 and 14 in a run between: its spread). From inside with a listener told of moves at once, a refresh of a glide
   10.2 ms to 4.1: one node is sent where 33,000 were, and what is left is the walk under
   what scrolls (below); with the wait of fix 4 no update is told while the glide lasts
   (0.39 ms, as without a listener). A node that moves with nodes under it (a card, a row
   of a table that has the role) is one node to tell as well; in this app the orders are
   boxes that say nothing, so a sort still tells their texts (14 to 16 ms before and after).

That change is a breaking one for who reads the updates (`Role::Scrolled` is new; the
bounds of an update are from the node that holds each). It was verified through UI
Automation for one node inside another (`tests/access.rs`); no screen reader was run, and
the runs of an input's text were not read in a window that is scrolled. OneTerm's head
builds against it and its 266 tests pass (`tools/oneterm.sh`).

### What is left

- **For the user, attended:** `tools/guibench.sh --pointer` with the display on gives the
  hover probes, pictures that verify each response, and a second of scrolling and of the
  live updates on a display that refreshes; with elevation, the system's event tracing
  would time a response as the benchmark does (not set up). The resize storm is not
  measured. That path (the benchmark's counts of samples, a rest of 150 ms) has not run
  since the input was corrected: every run of this night was of the slow compositor.
  `tools/guibench.sh` itself ran end to end once, in its quick form for two apps.
- **The wait of moves** (fix 4): what it saves on a display that refreshes is unmeasured,
  and its 7 ms on a page made in the rig is unexplained. `DASHBOARD_REST=0` is there to
  measure both with the display on.
- **The walk under what scrolls**: an update that tells a scroll's one node still enters
  every box under it to leave their nodes out, 3.7 ms at 45,000 nodes for each update told
  (once a rest with the wait). A node that only moved can be told with the children the
  listener holds, without a walk: designed, not built.
- **The wait for the GPU** is still most of a small response from inside: 2.4 ms a frame
  on this adapter, with one frame in a hundred near 10 ms. With the display off a present
  of the real window blocked for 200 to 650 ms; whether the 10 ms frames are the
  compositor's as well is to be looked at with the display on.
- **A page that is made** (the messages, the overview: some 60 ms of the CPU at 3,000
  rows, 2 ms per 1,000 elements) is what grows fastest in Quadra now, and the search that
  brings every order back (56 ms) is the same work.
- **A sort, a filter and the toggle with a listener** tell every order's texts again:
  the orders are boxes that say nothing, as the benchmark's rules have the app written,
  so each text is placed from the scroll's content and moves when its row does. A table
  whose rows have the role tells the rows.
- **The hit test tries every sibling** of a long container: 0.15 ms an event at 3,000
  rows, twice a wheel message (the wheel and the hover after the frame), which is what a
  scroll and the hover of a row still grow with.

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
