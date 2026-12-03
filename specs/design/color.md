# Colour

Colour says what a thing is, never how important the designer felt that day. Three kinds of
colour exist and they do not mix: **planes** (where you are), **text** (how loud it is), and
**meaning** (the accent, feedback, hues). Every colour in a view is a token of the theme
(`quadra_design::token`); a literal colour in a view is a bug, but for content that is a colour
(a swatch the user chose, a terminal's cells).

Rules:

1. **A plane is chosen by depth, not by taste.** `canvas` is where the work is (editor,
   terminal, fields); `panel` is beside it; `chrome` is the window's frame; `overlay_bg` floats
   over all three. A view never invents a fourth tone to "set something apart": it uses a
   hairline.
2. **Three text colours, one job each.** `text` is what is read; `text_2` is what explains
   (labels, descriptions, inactive items); `text_3` is what may be missed (placeholders,
   separators, counts). `text_disabled` is for what cannot be used. Nothing else colours text
   but meaning.
3. **The accent marks one thing a view.** What is chosen, focused or on, and the view's one
   primary button, which is the accent, solid. Never a decoration, never a larger fill than
   that button, never two accents side by side but for the chosen state of siblings.
4. **Feedback colours are for states of the world**: `ok`, `warn`, `error`, `info`. A red
   button deletes; red text is an error; nothing else is red.
5. **Hues tell kinds apart and are never alone**: a shape, a letter or a label goes with each.
6. **Contrast**, by the relative luminance of WCAG, on every plane a colour stands on
   (`canvas`, `panel`, `overlay_bg`, `chrome`):
   - **words are 4.5:1 or more**: `text`, `text_2`, `accent_text`, and every colour that
     colours words (feedback, a status, a hue). So they are on what is chosen (`accent_tint`
     over `canvas`, `panel` and `overlay_bg`), and a coloured word on the tint of its own
     colour (a badge, a banner; taken at 16 %). The words of the primary button
     (`text_on_accent`) are 4.5 on the accent, under the pointer and pressed;
   - **`text_3` is 3:1**: it is never the only carrier of a fact;
   - **a mark is 3:1**: a status's shape, a tick, the accent where it marks what is chosen
     or on, and a border that carries a state (focus, error);
   - **nothing is asked** of what is disabled, nor of a field's hairline
     ([decisions.md](decisions.md), "Contrast").

   `crates/quadra-design/tests/contrast.rs` holds the bundled themes to these numbers, and
   lets nothing off.

## Planes and borders

The palette keeps the kit's role names; each role is one token of the One themes.

| Field | Role | One Dark Pro | One Light |
|---|---|---|---|
| `canvas` | editor, terminal, toolbar, active tab, input fields | `#23272E` | `#FAFAFA` |
| `panel` | side panels, surfaces | `#1E2227` | `#EBEBEC` |
| `chrome` | title bar, the window behind empty panes | `#1A1D22` | `#DCDCDD` |
| `overlay_bg` | the plane of every overlay: menus, tooltips, popovers, pickers, dialogs, toasts (the One themes give it the `panel`'s colour; another theme may set it apart) | `#1E2227` | `#EBEBEC` |
| `raised` | filled controls (element background) | `#404754` | `#EBEBEC` |
| `panel_hover`, `raised_hover` | ghost and filled hover | `#ABB2BF14` | `#DFDFE0` |
| `press` | pressed, keyboard-highlighted rows, the track of a slider and of a progress bar | `#ABB2BF29` | `#CACACA` |
| `line` | dividers, hairlines, the grid of tables | `#31363F` | `#DFDFE0` |
| `line_strong` | outlines of controls, overlays and cards; tab and pane seams | `#3E4452` | `#C9C9CA` |
| `border_focused` | focus border: the accent | `#74ADE8` | `#506EE0` |
| `scrim` | behind modal dialogs: none | transparent | transparent |
| `status_bg` | the status bar (default `chrome`) | `#1A1D22` | `chrome` |
| `tab_bg` | tab bar and inactive tabs (default `panel`) | `#1E2227` | `panel` |
| `scroll_thumb` | scroll thumbs (default `text` at 30 %) | `#4E566680` | `text` 30 % |
| `input_bg` | text fields, steppers and dropdown triggers (default `canvas`) | `canvas` | `canvas` |

Roles a theme may split off; unset, each follows the role in brackets: `selection`
(selected text, in fields and in selectable text: the accent at 30 % in both themes;
`accent_tint`), `tab_fg` and `tab_active_fg` (tab labels; the
active one is also any tab under the pointer; `text_2`, `text`), `table_head_bg`,
`table_head_fg` (`panel`, `text_2`), `table_row_border` (`line_strong`), `list_even`
(striped rows; none), `scroll_thumb_hover` (`scroll_thumb`), `text_on_status` (on
feedback fills; `text_on_accent`), `error_hover` (`error` 15 % toward `canvas`), `cyan`
(the syntax type color).

## Text

| Field | Role | One Dark Pro | One Light |
|---|---|---|---|
| `text` | primary text and icons | `#DCE0E5` | `#242529` |
| `text_2` | muted: inactive tabs, secondary labels, shortcuts | `#A9AFBC` | `#58585A` |
| `text_3` | placeholder, hints, breadcrumb separators | `#878A98` | `#7B7D83` |
| `text_disabled` | disabled labels and icons, a step past `text_3` | `#636B78` | `#A2A3A7` |
| `accent_text` | selected or toggled labels, links, matches (in light darker than the accent: words, not a fill) | `#74ADE8` | `#274BD8` |

Icons take a text color (`text`, `text_2` for decoration, `accent_text` when toggled).

## Accent and feedback

- `accent` (`#74ADE8` / `#506EE0`) is the editor cursor, a switch that is on, a checked
  box, the marks of what is chosen, the progress fill, the dirty dot and the fill of the
  primary button (under the pointer `accent_hover`, pressed `accent_press`: lighter and
  darker in the dark theme, darker and darker still in the light one, where the words are
  white; its words `text_on_accent`, 4.5 to 1 and more on all three). `accent_tint`
  (`#74ADE829` / `#506EE029`, the accent at 16 %) fills what
  is chosen (a row of a list, of a tree, of a navigation; a segment; a day), a button that
  is on, and the primary button while it is off. A theme file that gives an accent and no
  tint gets its own accent at 16 %, not the tint of the theme it starts from.
- Feedback colors with a tint each for banners and tinted buttons. Each is readable as words
  (4.5:1 and more) on every plane of its theme. `info` has a colour of its own, the theme's
  cyan: what informs is not drawn as what is chosen (rule 3), and a badge or a banner of it
  is tinted with its own colour, as the others are. A theme file that gives no `info` has
  that of the theme it starts from, as it has its `ok`, `warn` and `error`:

  | Field | One Dark Pro | tint | One Light | tint |
  |---|---|---|---|---|
  | `ok` | `#A1C181` | `#A1C1811A` | `#416538` | `#DFEADB` |
  | `warn` | `#D19A66` | `#D19A6626` | `#6C5A11` | `#6C5A1126` |
  | `error` | `#E78C93` | `#E78C9326` | `#A62F26` | `#A62F2626` |
  | `info` | `#56B6C2` | its colour at 10 % | `#096282` | its colour at 10 % |

- **Workload status** (the feedback and syntax hues, moved in lightness where rule 6 asks):

  | Status | Shape | Color |
  |---|---|---|
  | `running` | filled square | ok |
  | `pending` | hollow square | warn |
  | `failed` | filled triangle | error |
  | `succeeded` | check | cyan (syntax type) |
  | `terminating` | dash | violet (syntax keyword) |
  | `unknown` | filled diamond | grey, a step past `text_3`: its word is read |
  | `none` | nothing, its room kept | |

- **Hues** (principle 9): kinds, each with a shape, letter or label beside it. They are the
  hues of code moved in lightness until they are read as words wherever rule 6 asks: the
  light ones darker, the dark theme's red and purple a step lighter. A badge takes one as its
  tone (`Tone::Hue(token::HUE_BLUE)`), an icon and a row of a tree as their colour
  (`icon(..).color(..)`, `TreeNode::color`, which colours the row's icon too).

  | Field | One Dark Pro | One Light | Used for |
  |---|---|---|---|
  | `hue_red` | `#E78C93` | `#A62F26` | deleted, errors |
  | `hue_orange` | `#D19A66` | `#815108` | warnings |
  | `hue_yellow` | `#E5C07B` | `#755700` | modified |
  | `hue_green` | `#98C379` | `#2E672C` | new, added |
  | `hue_cyan` | `#56B6C2` | `#096282` | types, kinds of objects |
  | `hue_blue` | `#61AFEF` | `#2654BD` | functions, information |
  | `hue_purple` | `#CF8CE2` | `#992397` | keywords, modules |

## Code and terminal

Theme tokens, light and dark: syntax (keyword, control, string, number, constant, type,
function, variable, property, operator, punctuation, comment, tag, attribute, regexp,
escape, invalid), editor (cursor, active line `#2F343EBF` / `#EBEBECBF`, line number
`#4E5A5F` / `#B4B4BB`, active line number `#D0D4DA` / `#44454B`, selection = accent at 24 %,
inactive selection at half that, find matches, bracket match, indent guide, whitespace,
diff tints) and the terminal's 16 ANSI colors.

## Themes

`dark()` is One Dark Pro and `light()` is One Light; they share every token name. Both are
theme files bundled in the kit (`crates/quadra-design/themes/*.json`), and any theme loads the same way:
`theme_from_json(text)` (specs/13). A theme file is an object:

```json
{
	"name": "Night",
	"mode": "dark",
	"palette": { "canvas": "#16181D", "accent": "#7AA2F7" },
	"syntax": { "keyword": "#BB9AF7" },
	"editor": { "selection": "#7AA2F740" },
	"terminal": { "background": "#16181D", "ansi": ["#15161E", "..."] },
	"series": ["#7AA2F7", "..."]
}
```

- `mode` is `dark`, `light` or `high_contrast`; the theme starts from `light()` when it is
  `light`, else from `dark()`, so a file lists only the colors that differ.
- The keys are the field names of the tables above (`palette`), of `Syntax`, `EditorColors`
  and `TerminalColors` (`ansi` takes 16 colors), and `series` the chart colors.
- Colors are `#RRGGBB` or `#RRGGBBAA`. An unknown key, a bad color or a wrong count is an
  error that names its path (`palette.canvass`, `terminal.ansi[3]`).
- `Theme.to_json()` writes a theme with every color, a starting point for a new one.
- Colors a theme leaves unset (alpha 0) get `finish()`'s defaults.

`high_contrast(colors)` follows the OS high-contrast setting: the colours the user chose for
it (planes, text and borders, the highlight for focus and what is chosen; specs/13). Apps may override sizes and faces with struct update syntax.
