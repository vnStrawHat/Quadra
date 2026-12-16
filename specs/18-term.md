# 18. Terminal (`quadra-term`)

The terminal a Quadra app shows: the view of a terminal engine's grid, the keys and the pointer
going back to the program, and the delivery of the program's output. The engine is
`oneterm-vt` (the user's own crate, R15): parser, grid, scrollback, reflow, selection, damage,
key and mouse encoders, the pseudo console. Quadra writes none of that again; behaviour/17 stays
the reference for what the user sees, and its model, parser and limits sections are the engine's
(its `docs/user/limits.md`).

Resumed by the user on 2026-11-15 for the OneTerm app (its specs, in its repository). It was on hold since 2026-11-11.

## Pieces

| Piece | Where | Role |
|---|---|---|
| `Session` | `quadra-term` | the UI thread's handle on one terminal: the engine behind a lock, the snapshot the view draws, the link, the signals an app reads |
| `Feeder` | `quadra-term` | `Send`: what a transport's reader thread calls with output. It feeds the engine under the lock and returns the replies the transport must write; it posts what the app must hear to the UI thread |
| `Link` | `quadra-term` | what a transport gives a session: `write(bytes)`, `resize(size)`, `close()`. Closures: the transport crate needs no knowledge of this one |
| `terminal(&session)` | `quadra-term` | the view: one widget that paints the rows that show and takes keys, text, the pointer and the wheel |
| `echo()` | `quadra-term` | a link that writes what is typed back as output: tests and the gallery |
| `Pty` | `quadra-term` (the `pty` feature) | a local shell behind the pseudo console of `oneterm_vt::pty`, on its poller by the engine's `Registered` (safe code), and the thread that polls it |

Dependencies: `quadra-term` uses `oneterm-vt` with `kitty-graphics` (Sixel is in the engine's
core), and with `pty` (and `polling`) only under its own `pty` feature, which an app with local
shells turns on (OneTerm, the `doomfire` bench); the view and the session never use it. The app
joins them: the shell's output callback is the session's `Feeder`, the session's `Link` is the
shell's handle.

## Delivery

- A transport's reader thread calls `Feeder::feed(bytes, now)`: the lock is taken, the bytes
  fed, the event batch read, the lock let go. Replies (`VtEvent::Reply`, colour answers, the
  OSC 7501 query's) are returned in order and the transport writes them after what it already
  queued, so a key half written is never cut.
- What the UI must hear goes through one inbox (specs/11): `Output` (a repaint is due: posted
  once while none is pending, so a burst costs one frame), `Title`, `Cwd` (OSC 7, and OSC 9;9,
  which Windows shells send), `Bell`, `Notification` (OSC 9, 777 or 99: below), `NoticeClose`,
  `NoticeAlive`, `Progress`, `Status` (OSC 7501, below; OSC
  133 A applies its prompt rule), and the end of the stream with the exit code. OSC 52 stores are
  dropped until an app setting lets them through. The UI thread drains it, updates the session's signals and marks the
  view for paint.
- The UI thread takes the lock for `snapshot_update` and `palette()` in the update (output,
  a resize, a key, the pointer, the theme), never in paint; drawing reads the snapshot alone (the engine's two-phase hand-off). Synchronized output (`?2026`) is the
  engine's: a held frame is `Unchanged`. A program that draws without a pause opens its next
  update in the read that closes one, so the UI thread, which takes its snapshot later, would
  find every frame held: the feeder feeds with `Terminal::feed_frame`, which stops right
  after a closed update, and copies a second snapshot there, which the next update shows
  while the latest is held (each keeps what it copied).

## The view

- One widget, a surface (02): it paints the viewport rows from the snapshot. Cell size from the
  mono face of the kit at the code size: the advance of `0` by the line height, each snapped to
  whole device pixels, the height then to the nearer of the two with the width's parity (the
  larger on a tie), so a drawn line has one thickness both ways and is centred both ways
  ("Drawn characters"); padding around the grid, a value a side (8 px each unless the look says).
- The cell's width can be set (`TermLook::cell_width`, in pixels at the look's size; `None`, the
  advance of `0`): it grows with the text size as the face does, and is snapped the same. A glyph
  stays in the middle of its cells, so a wider cell spaces the text out.
- Its size sets the grid: `cols = (width - left - right) / cell`, `rows = (height - top - bottom)
  / line`, at least 1 by 1.
  A change resizes the engine and then the link with the same size, after layout, once a frame.
  `Session::when_sized(f)` runs `f` once with the grid's size when a view has sized it (at
  once if one has): a transport that tells its program the size only at start (a pseudo
  console) starts there, so a program that reads its size once reads the real one.
  `Session::grid()` is a signal of the grid's size as a view last sized it (80 by 24 until
  one has), written where the size differs, whatever the session's link: what an app shows
  of it (`120 × 32`) follows the window, a split, the font's size.
- Per row: one quad per run of equal background; a glyph per cell at its column (a wide cell
  spans two), from the mono face (bold and italic faces for those attributes, each of the four
  found once a paint); underline and strike as quads; inverse swaps, faint is the foreground at
  60 %, hidden draws no glyph.
- A row's text is kept as it was painted (`kept.rs`), by the engine's id and stamp of the
  row's content with the class of each column, the link under the pointer and the cursor's
  cells, under the same look: painted again as it was it is copied, and on another line of
  the screen (output that scrolls) moved by its lines, which are whole device pixels. A row
  seen for the first time is kept at once; one whose content changed, when it is painted
  again as it is: an animation that changes every row every frame is not copied for
  nothing. Rows that did not show are forgotten. A test holds what a terminal shows after
  output that scrolled to what one given the output at once shows.
  Colours: the engine's palette with the theme as its base (`set_theme_colors`): 0-15 from
  `token::ANSI`, default foreground, background and cursor from the theme's roles.
- Minimum contrast (`TermLook::min_contrast`, a ratio of WCAG 2; 1, the default, is off): a
  glyph's colour is moved toward white or black, the nearer that reaches the ratio against its
  cell's background (the most it can when neither does), after inverse and before faint. It is
  worked out where a cell's colours are resolved, once a pair of colours (a small memo the paint
  keeps), never a pixel. Left as they are: colours a program named exactly (24-bit, and the
  palette past 15), the text on a block cursor, and box drawing, block elements, geometric shapes
  and the separators of patched fonts, the symbols for legacy computing (U+2500 to U+25FF,
  U+E0B0 to U+E0D7, U+1FB00 to U+1FBFF), whose colour is their drawing's.
- The look (`TermLook`, a signal given with `Terminal::look`; `font(size, line)` is a look that
  never changes): the family (empty, the kit's mono face), its fallback families, size, line
  height (times the size), weight, the cell's width, the padding (`Edges`: top, right, bottom,
  left), the minimum contrast, and colours that stand over the theme's (`TermColors`:
  foreground, background, cursor, selection, the sixteen ANSI). A new look sets the node's text
  values, the padding and the palette, and sizes the grid again after layout: the view is not
  mounted again, the session keeps its screen.
- Ligatures (`TermLook::ligatures`, off by default; off, a glyph a cell): a row's cells are shaped
  in tokens, so the font's ligatures and contextual forms (on by default in a face, `liga` and
  `calt`) show: a token is a run of narrow cells of one style run, a scalar each, and no blank;
  wide cells, clusters, drawings (as for contrast) and the cell of a block cursor stay a glyph a
  cell. The grid stays: a token's glyphs fall in groups by the character they start at (the
  shaped glyph's `cluster`), and each group is put at its character's column, in the middle of
  the cells it covers (to the next group's column): a ligature of two characters spans their
  two cells. A glyph's colour is its group's cell's. Tokens go through the text system's cache
  of words, so a row that did not change costs lookups, not shaping; nothing is shaped by row.
- Drawn characters: box drawing (U+2500 to U+257F), block elements (U+2580 to U+259F), the
  sextants (U+1FB00 to U+1FB3B) and the separators of patched fonts U+E0B0 to U+E0BF are not the
  font's: each is drawn to its cells'
  box in whole device pixels, a coverage mask keyed by the character and the box's size,
  tinted by its colour as a glyph is, so it joins its neighbours and the line height leaves
  no gap. Every mask is the mirror, about the box's vertical and horizontal middle, of the
  character mirrored that way (`╭` of `╮` and `╰`, `▀` of `▄`, `┣` of `┫`; tested):
  - A line is centred: its thickness takes the parity of the side it crosses, so both its
    edges fall on pixel edges and as many pixels lie either side; a cell's sides share a
    parity, so a cell's lines are as thick down as across (light, the nearest to a
    tenth of the box's height of that parity; heavy, to twice that). A double line is two
    light strokes and a gap, the whole of that parity. Lines run to the box's edges; arms
    meet at a square; double junctions draw their inner and outer corners.
  - Dashes (2, 3 or 4 a cell) are centred in equal parts. An arc is a quarter circle of half the
    box's shorter side less a pixel, tangent to the lines from the middles of its two edges, so
    the pixels at the edges are the straight lines' and it joins them exactly. Diagonals run corner to corner.
  - Blocks fill their part of the box exactly (eighths, halves, quadrants): an edge inside a
    pixel covers it by the part it covers. Shades are 25, 50 and 75 % coverage.
  - A sextant fills parts of a grid of two columns by three rows: the columns those of the half
    blocks, split at the middle (a pixel shared there half covered), the rows split at the
    whole pixels nearest a third and two thirds of the height, so the rows tile the cell and
    differ by a pixel at most, and a sextant and its complement make the full block.
  - The separators are drawn once and mirrored, their straight sides on the cell's edges: the
    triangle (E0B0, E0B2) and the chevron (E0B1, E0B3) to the middle of the opposite edge; the
    half circle (E0B4, E0B6), half an ellipse on the flat edge as wide and as tall as the cell,
    and its arc (E0B5, E0B7); the corner triangles (E0B8 lower left, E0BA lower right, E0BC
    upper left, E0BE upper right), the half of the cell on one side of a corner-to-corner
    diagonal; that diagonal alone (E0B9 and E0BF backslash, E0BB and E0BD slash). Outlines and
    diagonals are strokes of the light weight.
  - Every drawn character is checked at boxes of both parities, at 1x and 2x, against what
    its Unicode name says (the names, from the Unicode Character Database, kept beside the
    test): each edge's strokes (none, light, heavy, double; how thick, centred), whole arms
    up to where they meet and nothing outside them, the number of dashes, an arc on its
    circle, a diagonal's corners, a block's coverage to the pixel, shades, a sextant's parts,
    a half circle's shape and stroke, a corner triangle's area by the pixel, and separators;
    and the characters drawn are exactly the ones named.
- Smoothing (`TermLook::grayscale`, on by default): glyphs are smoothed by pixel even where
  Windows smooths by subpixel (ClearType), so coloured text and drawings show no coloured
  fringes; off, as Windows smooths.
- A blank is a space or a tab: the engine keeps the tab a program printed in the cell it
  started at (a copy gives it back), and it draws nothing, in a token or a glyph a cell.
- Semantic highlighting (`TermLook::highlighting`, off by default): text in the default
  foreground is coloured by what it means, per class (`Highlight`): the prompt's sign, the
  command and its options; the words of errors, success, warnings, information and debugging
  (whole words, any case, a fixed list; `not supported` is an error); paths, IPv4 and IPv6
  addresses, MAC addresses, dates and times, numbers, quoted strings, operators, brackets, URLs
  (`quadra_text::find_urls`), and the permission bits of `ls -l` (type, read, write, execute,
  special, none). A cell a program coloured keeps its colour; URLs and addresses are also
  underlined. The unit is a logical line (rows joined by soft wraps, a viewport's first row
  starts one). Its role comes from the shell's OSC 133 zones on the cells: a line whose first
  marked cell is a prompt, after a line that was not a prompt or that closed its prompt (has
  input cells), is a prompt line (the sign is the last sign glyph before the first input cell,
  or the last non-blank there; what follows is the command); one whose first marked cell is
  output is output; anything else, or the viewport's first line, is told by the prompt's look
  (`user@host:~$ `, `[user ~]# `, `C:\path>`, `PS C:\path>`), and by the shell's own looks its
  session says (`Session::set_shell_profile(ShellProfile)`, `Unix` until told; another one reads
  the lines again): `Cmd` its `>` continuation, `PowerShell` its `>>` and a location behind a
  provider (`PS Microsoft.PowerShell.Core\FileSystem::\server\share>`), `Dumb` (a router, a
  serial line) any first word that ends in a sign (`core-sw1#`). On a prompt line the path in the
  prompt is a path, the first word after the sign is the command (again after `;`, `|`, `&&`,
  `||`), words with `-` are options (and with `/` for `Cmd` and `Dumb`), the rest is left. On an output line the matchers run in
  order, each only on what the ones before left: strings, permissions, keywords, MAC, IPv6,
  dates and times, IPv4, paths, numbers, options, operators and brackets; URLs over all. After a
  command ended (OSC 133 `D` with a status), while the viewport is at the bottom, the sign of the
  prompt above the newest one takes success's colour for 0, error's otherwise. Colours:
  `TermColors::highlights`, a colour a class; unset, an ANSI colour of the palette each class
  names (`Highlight::ansi`), so a colour theme colours it too. Cost: classes are kept by row id,
  with the row's stamp, its line's rows and the mark of the line above; a paint scans only lines
  whose key changed, and a line with no default-foreground character is not scanned.
- Fallback families (`TermLook::fallbacks`, tried in order for a character the face lacks, before
  the system's; specs/08): the text system has one list for the whole app, so a view sets it
  when its look's list differs from the one it set last (at first none, so a view with no list
  leaves `App::font_fallbacks` as it is), and the text system leaves its words alone when the
  list is the one it has. Setting them empties the shaping cache; the view shapes its cells as it
  paints, so its repaint shows the new faces. The last list set wins over `App::font_fallbacks`.
- The gutter (`TermLook::gutter`, off by default): a column at the left of the grid with, per
  row that shows, the time the row was first written and its line number, `[HH:MM:SS] 12`,
  in the mono face: the number right-aligned in `digits` cells after one, so it ends 4 px
  before the grid. Its width is whole cells, `11 + digits` of them, and 8 px (4 each side);
  `digits` is those of the highest line number shown so far: nothing is kept ahead, it
  grows when a line number needs more (at line 10, 100, 1,000) and the grid is sized again
  then. The grid, the pointer's cells and the caret start after it. Colours
  (`TermColors`): `gutter_fg` (else the foreground mixed half with the background), `gutter_bg`
  (else the terminal's background), `clock_fg` and `line_number_fg` (else `gutter_fg`).
- Times live with the engine, stamped by the feed with its `now` (so a view not shown keeps
  them): seconds after the first stamp, a deque for the primary screen's rows from the id of
  its first row. A row is stamped once, when the cursor reaches it or a row below it has
  content, and never again (a prompt keeps the time it was drawn); rows that leave the history
  drop their stamps; `ScreenCleared` drops the stamps of the screen's rows; a shrink drops those
  past the newest row. A column change gives every row a new id: the stamps are kept, aligned
  to the bottom (told from a burst of output by the lines the engine produced since). A row with
  no stamp shows the newest, one above the first the oldest; `[--:--:--]` when nothing was
  stamped. Line numbers count from the top of the history: the oldest row kept is 1, so they
  move once the history is full, and a clear of the history starts them again. On the alternate
  screen the gutter is empty. The clock is the local time: one anchor (an instant and the
  system's clock at the platform's offset) taken at mount turns instants into times.
- Cursor: a block when focused, an outline when not; bar and underline as the program asks
  (DECSCUSR); it blinks on the kit's caret timer, a paint only. Hidden when the program hides
  it or the viewport is scrolled back past it.
- Selection: the engine's (`Selection`), drawn as a fill under the text in the theme's
  selection role.
- ponytail: every row that shows is painted again on a change; per-row damage
  (`SnapshotUpdate::Partial`) when a full screen's repaint shows in the frame.

## Images (Sixel, kitty)

- What: an image the engine decoded, a Sixel one (`DCS q`) or a kitty one (`APC G`, direct
  data: RGB, RGBA, PNG, zlib, chunks). A placement shows the part `source_origin` +
  `source_size` of its image stretched to `display_size` device pixels, at its top-left
  cell's origin plus `pixel_offset` (a Sixel one: the whole image at its own size). Every
  image is over the backgrounds, the selection and the cursor and under the text, whatever its
  layer: text printed over an image's cell takes that cell, and stays readable; between
  images a higher `z_index` is drawn later. It is clipped to the grid and moves with its rows:
  one partly above the viewport shows its part in view; one on the hidden screen is not
  drawn.
- Delivery: the reader thread takes the images after each feed (`take_graphics`, under the
  lock), premultiplies their pixels once and queues them with the engine; the UI thread takes
  the queue in its update, with the snapshot, into the session's images keyed by the engine's
  id. A new image posts `Output`. Paint draws each from pieces of the colour atlas (specs/11,
  "Images"), keyed by the image and the piece, so a frame uploads nothing it already has.
- Freed: on `GraphicReleased` (the engine's rule: its rows reset, cleared from the alternate
  screen, trimmed from the history, RIS, its own limits). One released before the UI took it
  never reaches it, so a session without a view holds no more than the engine keeps alive.
  While synchronized output (`?2026`) holds the snapshot, the engine keeps the frame's
  placements and holds `GraphicReleased` back (a second at most): a program that swaps
  images a frame (a video, a frame's data over many reads) never shows an empty one.
  An image keeps its pixels while it lives (the engine hands them out once): a piece the
  atlas lost is made again from them.
- The cell's size in device pixels (the cell and the line at the scale) is told to the engine
  (`set_cell_pixels`) at each update, so an image's footprint and `CSI 14 t` follow a new
  font or DPI; images already placed keep theirs (the engine's rule).
- Limits are the engine's: 4096 px a side, 256 placements, 256 MiB of live pixels (the
  oldest go), 128 MiB waiting to be taken. DA1 says Sixel (`?62;4;22c`); a kitty program finds
  its protocol by `a=q`, answered `OK`. The kitty limits are the engine's too: 4096 px a
  side, 128 MiB and 1,024 stored images; files, shared memory, animation and Unicode
  placeholders are refused (`EINVAL`), so programs fall back to direct data.

## Input

- Keys: the platform key and modifiers become a `KeyEvent` and `Terminal::encode_key_event`
  turns them into bytes; `None` sends nothing. A typed character is a `Character` key, with
  Shift when it needs it on a US layout (a capital, `!`, `?`): under the kitty protocol's
  report-all-keys flag a key is its unshifted code, and Shift is what keeps a capital one.
  Text of several characters at once (an input method's commit: a word, an emoji joined by
  ZWJ) is no key and goes as it is, UTF-8, in every mode. A key's release is sent too (`KeyEventKind::Release`, a key that types its
  unshifted character): the engine writes it only for a program that asked for event types
  (kitty's report-event-types), as a game or a key viewer does. A key the app's keymap binds (copy, paste, new tab) is the
  app's first: the view is a focus scope's leaf, and bindings run before it.
- Paste: `Terminal::encode_paste(text)` (bracketed when asked, controls dropped). Copy: the
  selection's text. Both through the clipboard the app provides (specs/09); never the real one
  in a test.
- Pointer: with mouse reporting on and Shift not held, presses, releases, drags and the wheel
  go to the program (`encode_mouse_*`); otherwise a press and drag select (a second press a
  word, a third the line, by the count the tree gives a press, specs/09, and the drag after
  it goes on by words or lines; Alt a block). Shift and a press takes the selection there is
  to the cell pressed: its start and its kind are kept (after two clicks it reaches by
  words), and a drag goes on from there; with no selection it starts one as a press without
  Shift does. The wheel scrolls the history (three rows a notch), or sends
  arrows on the alternate screen when the program asked for alternate scroll.
- The pointer's shape is the program's when it names one (OSC 22, CSS names: `default` an
  arrow, `pointer` a hand, `grab` a hand and `grabbing` Move since the system has no closed
  hand, `cell` a crosshair, the resize names), the text cursor otherwise or for a name the
  system has no cursor for; a link under Ctrl shows the hand over it. The engine's
  `PointerReset` (OSC 22 with no name, a pop to nothing, a screen without a shape, RIS) gives
  the text cursor back. The engine answers OSC 22 queries from `Config::pointer_shapes`: the
  session declares the CSS names it has a cursor for, `text` the default, `default` grabbed.
- The colour scheme: the view tells the engine dark or light by its background's luminance
  (`set_color_scheme`, below a half is dark) whenever it gives it the theme's colours, and
  writes the report the engine returns to a program that asked for updates (`?2031`); the
  query (`CSI ? 996 n`) is answered by the engine.
- The history has the scroll containers' bar down the view's right edge (specs/06, "The
  scrollbar"; `bar_by_hand`; the widget is a leaf of the layout, so the view is a box of its
  place that holds the widget and the thumb over it): as long as the view is of the history, shown as the pointer
  moves over the terminal or the history is scrolled, and a drag of its thumb goes through
  the history by rows (the terminal keeps the focus; only what a drag wrote moves the view,
  never what the session told the bar, so rows that came since scroll nothing). The session tells it where the view is after what scrolled it and as
  the pointer moves over the terminal; output tells it nothing (a burst costs the bar
  nothing) and neither does a paint. None on the alternate screen, which has no history.
  The keys (`TermCommand::Scroll`, bound by `bind_keys`): Shift+PageUp and Shift+PageDown a
  page (the rows that show less one), Ctrl+Shift+Home the top and Ctrl+Shift+End the bottom.
- Typing scrolls back to the bottom. Focus in and out is told to the program when it asked
  (`encode_focus`): the view's focus, and the window's keyboard while the view has the focus
  (`Tree::on_active`), so switching windows is told.
- Input methods (`Tree::on_composition`): while one composes, its text is drawn at the cursor
  over the cells it covers: the background of the cursor's cell behind it, the text in the
  terminal's foreground, underlined, the clause being converted underlined twice as thick. A
  character is as wide as the engine measures it (`scalar_width`: a wide one two cells, one of
  no width with the character before it); what does not fit before the row's end is not
  drawn. The cursor is hidden meanwhile. Nothing is sent to the program until the text is
  committed, which arrives as typed text (as above) and ends the composition; so do an empty
  composition and the focus leaving. The input method's window opens at the cursor's cell
  (`Widget::caret`). A change paints the view (it has no paint of its own by row) without
  taking a new snapshot.
- Settings (`TermSettings`, a signal the app gives with `Terminal::settings`, read as events
  come): `copy_on_select` (a selection is copied when the button is released), `middle_paste`
  (the middle button pastes, unless the program takes it), `scroll` (times the rows of the
  wheel), `alternate_scroll` (on the alternate screen the wheel sends arrows even when the
  program did not ask). A right press the program does not take is left to what is around the
  view: the app's context menu (`quadra_design::context_menu` around the terminal).
- What the user sends, for an app that repeats it elsewhere (input channels, OneTerm's specs/oneterm.md):
  `Session::on_input(f)` (one hook; another replaces it) is told each `Input` after it is
  written: `Keys(bytes)` as the view encoded a key, typed text or Tab, `Text(text)` typed or
  committed by an input method, `Paste(text)` from the view's paste or `Session::paste`;
  `Session::send(&input)` writes what an app types for the user (an accepted completion) and
  tells it too. The
  mouse, focus reports, replies, the wheel's arrows and what `deliver` writes are not told.
  `Session::deliver(&input)` writes one to another session as its own: keys as they are, text
  and a paste encoded by its engine (a paste bracketed only when its program asked), and the
  view back at the bottom; its hook is not told, so two sessions never echo each other.
- What a menu does: `Session::selection_text`, `paste(text)`, `select_all`, `clear_history`
  (the scrollback, as ED 3 would).
- OSC 52: a program's text for the clipboard (`c`) is written to it, always; a program that asks
  for it (`?`) is answered (`52;c;<base64>` and BEL) only when `TermSettings::clipboard_read`
  says so, off by default. The view gives the session its clipboard and settings as it mounts.
- Links: an OSC 8 hyperlink (the engine's id on each cell, its target from the snapshot) or a
  URL in the text (`quadra_text::find_urls` over the logical line, so a URL that wraps is one
  link), looked for in the snapshot the view drew last; the rows of the line above and below
  those that show (32 at most each way) are read from the engine, so a URL wrapped off them is
  whole, its cells underlined where they show. An OSC 8 link runs over the cells of its
  id along the logical line, and over the rows above and below whose nearest cells have the
  same link, as a program that places its rows itself (a multiplexer) wraps none of them.
  Rows of a link the program gave no `id` are one link only when their text read together is
  the target from its start, since all links to one target share theirs. With `Terminal::on_link(f)`, a press of the left button with Ctrl
  on a link calls `f(TermLink { url, text, row })` and does nothing else: no selection, and neither
  the press nor its release goes to a program that reports the mouse. `url` is an OSC 8 target
  as the program gave it (no scheme is filtered here: what opens, what asks first and what is
  refused is the app's); `text` is an OSC 8 link's visible text when it is not its target. The
  text of several rows is told together only when it is the target from its start; otherwise
  `text` is the pressed line's own, so a row that names another place is never hidden behind
  an honest one above it. `row` is what the pressed row alone shows, for any link on more rows
  than that one (placed by a program or wrapped, a URL in the text too, its other rows off the
  screen too): a row may read as an address of another host while the rows together are the
  target, and whether to warn of that is the app's.
  While Ctrl is held over a link (the pointer moving, or Ctrl pressed or released with the view
  focused), its cells are underlined, text and line in the colour of a URL (`Highlight::Url`),
  and the pointer is a hand: so for any link, with semantic highlighting on or off, and over a
  colour the program gave the text. The link is looked for only
  while Ctrl is held, and again only when the cell or Ctrl changed; a change paints the view
  (it has no paint of its own by row) without taking a new snapshot. Without `on_link` the
  pointer behaves as before. `Session::link_pressed()` is the link under the last press of the
  other button (none after a press of another), for the app's menu.

## The command line

What any completion needs, with no knowledge of commands (specs/completion.md of OneTerm's repository is the app's):

- `Session::command_line()` is a signal of `CommandLine { text, at_prompt, alt_screen, caret }`,
  followed from the first call on: after each burst of output, a focus change and a resize it is
  read again under the lock and set when it differs. `text` is what is typed, from where the
  input starts to the cursor. With OSC 133 (a shell that sent `B` once) the input starts after
  the last prompt cell (`A` to `B`) on the cursor's row, or the first of the rows that wrap into
  it, and `at_prompt` says the pen is in the input zone (`B`, no `C` since). A shell that marks
  nothing: the row up to the cursor after the first prompt sign (`>`, or `$ # ❯ ➜ λ` followed by
  a space or the cursor), and `at_prompt` says one was found; else the row, not at a prompt.
  `alt_screen` is the alternate screen being up (then the text is empty). `caret` is the cursor's
  cell in the view's box (its width a cell), while the view has the focus and shows the bottom.
- `Terminal::on_key_first(|key, mods| bool)` is asked before the program for each key press the
  view would send, Tab and Shift+Tab with them: true takes the key, and nothing is written. Typed
  text is not asked; it goes to the program as before. An overlay of suggestions takes Up, Down,
  Tab, Enter and Escape this way while it is open.

## Find

- `Session::find(&FindQuery { text, case, word, pattern })` looks for `text` in the active screen, its
  history with it, through the engine's matcher (`vt::search`: a copy of the text taken under
  the lock, matched after it; a literal, lower-cased unless `case`, and only whole words with
  `word`; a match never crosses a hard line end, a wrapped line is one). With `pattern` the
  text is a regular expression (`regex-lite`, a logical line at a time, each hit turned into a
  match by `GridText::span`; empty hits are left out, and one that is no pattern finds nothing);
  `case` and `word` mean the same. An empty text ends finding. The current match is the first at or below the top of the view, else the last
  one; `find_next(back)` steps to the next (or, `back`, the one before), wrapping. The view
  scrolls to the current match when it is out of view, so that it stands in the middle (as
  near as the history allows); a match in view does not move it.
- `Session::found()` is a signal of `(current, count)`, the current counted from 1; `(0, 0)`
  when nothing is found or nothing is looked for. At most the engine's `MAX_MATCHES`.
  `find_query()` is what is looked for.
- Cost: matches name rows by id, so scrolling and output that only scrolls keep them right
  with no new search. The text is matched again on a new query, after a resize (a reflow
  renumbers rows), and after output, at most once in 150 ms (a timer started by the first burst
  while one is looked for); never in a paint. A search again keeps the current match where it
  still is, and does not scroll.
- Painting: each match is a quad of the theme's `editor_find_match` over the cells it covers
  (on each row of a match that wraps), the current one `editor_find_current`, above the cells'
  backgrounds and under the selection and the text. A row finds its matches by a binary search.

## Logging

- `Session::start_log(path, append, stamp)` logs the output from then on: the folder is made,
  the file opened after what it holds or over it. The feeder's thread runs the engine's own
  parser over the same bytes and keeps the printable text: a line ends at CR or LF, backspace
  takes a character back, sequences are dropped; each finished line is written as
  `[stamp()] text` and flushed. `stop_log` writes the line not ended and closes the file;
  `logging()` says whether one is open (false again after a write failed).

## Signals an app reads

`title`, `cwd`, `bells` (a count), `progress` (OSC 9;4: none, a part, indeterminate, error,
paused), `status` (OSC 7501) and `status_name` (the id of the record the summary is, the latest
of the strongest: `deploy`), `exited` (the code once the program ended), `grid` (the grid's
size, above), and each notification
(OSC 9, 777, 99) as an event (`on_notification`): a `Notice` holds its id, the sequence it came from (`source`), title, body,
buttons, urgency, expiry, when it wants to show (`occasion`), its sound as named, its icon
names, its icon's data (`Arc<[u8]>`, empty without) and the id it is kept under, and what it
asks (focus, reports of activation and closing). A
program's OSC 99 asks to close one (`on_notice_close(id)`) or which still show
(`on_notice_alive(id)`); the app answers by writing `vt::input::NotificationReport`. What the
app can do is its `Config::notifications`, from which the engine answers `p=?`. `link_note` is what the link says of itself in
a few words, written by whoever made the link (a remote one's latency, `124 ms`); empty for a
local program. An app keeps its own data with a session (`keep`, `kept::<T>()`): a remote
space's connection, for one.

**OSC 7501** (program status, rev 0.3): routed to the session (`OscRoute::Forward`). The body is
`key=value` pairs joined by `:`: `state` (`idle`, `working`, `done`, `blocked`, `error`, `clear`),
`id` (up to 8 `/` segments of 1-32 of `[A-Za-z0-9_.+-]`, 128 bytes), `title` and `msg` (base64
of at most 192 and 2048 bytes of text without controls, checked and not kept). A report that
breaks a rule is dropped whole. Records by id, at most 64 (the oldest goes); `clear` removes an
id and those under it, or all. The summary is the strongest state: blocked, error, working,
done, idle. OSC 133 A (a new prompt) drops working, blocked and idle. `?` is answered with
`OSC 7501 ; ? ST` in the query's terminator.

## Tests

- `tests/session.rs`: on `echo()`, typing shows the text; output paints glyphs at their cells;
  replies are written in order; a resize reaches the engine and the link; the signals follow
  OSC 0, 7, 9, 9;4, BEL and the end of the program.
- `tests/line.rs`: the command line from fed OSC 133 marks and from a prompt's sign, the
  alternate screen, the caret, keys taken first.
- `tests/ligatures.rs`: on, a token is shaped once and its glyphs keep their columns (a cell
  wider than the advance included); off, a glyph a cell; a unit test places hand-made glyphs (a
  ligature over two cells, glyphs of their own clusters).
- `tests/highlight.rs`: words, paths, numbers and URLs take their class's colour, a coloured
  cell keeps its own, a prompt by OSC 133 and by its look, the exit status on the sign, off
  paints as before, and an unchanged screen scans nothing again; unit tests of the scanner.
- `tests/look.rs`: a new look sizes the grid again in the same view; the padding a side, the
  cell's width and the fallback families reach what is drawn; minimum contrast moves a glyph's
  colour until the ratio holds and leaves a 24-bit one alone.
- `tests/input.rs`: keys in normal and application cursor mode, Ctrl and Alt; paste bracketed;
  a drag selects and copy gives its text (the harness's clipboard); the wheel scrolls history,
  and goes to a program that reports the mouse.
- `tests/links.rs`: an OSC 8 link (its visible text when it differs) and a plain URL, one that
  wraps, an OSC 8 link over rows that do not wrap (with an id and without, beside another pane,
  and rows that name another place), Ctrl+click calls the handler and selects nothing nor reaches a program that reports the
  mouse, a click without Ctrl selects as before, the hand and the underline while Ctrl is held,
  the link under a press of the other button.
- `tests/link_ink.rs`: the link under Ctrl in the colour of a URL, text and line, highlighting on
  and off, a glyph a cell and with ligatures, over a program's colours; as it was once let go.
- `tests/find.rs`: matches in history and on screen, case and whole words, the count, next and
  previous wrapping, the view scrolled to a match in history and left alone for one in view,
  output found again after the wait with the current match kept, the quads painted, an empty
  text ending it.
- `tests/images.rs`: a Sixel image is kept at its size and painted at its cell, clipped to the
  grid; it scrolls with its rows, part above the grid; RIS and a history of none release it,
  one released before the view took it never reaches it; `CSI 14 t` gives the cell in device
  pixels; DA1 answers.
- `src/status.rs` unit tests: OSC 7501 parsing, records, the summary, the prompt rule, the query.
- `quadra-shell` `tests/pty.rs`: `cmd /c echo` through the pseudo console, its output and its
  exit; skipped when no console can be made.
