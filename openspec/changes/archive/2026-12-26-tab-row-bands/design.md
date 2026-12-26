# Design

## Context

See `proposal.md` for the reason and the terms, and `explore.md` for the choices C1 to C10 and the facts A1 to A6. These facts shape the design:

- `Model::part` gives a style that sets each color. A field that the theme does not set becomes `Reset`. So a name in this style replaces the background under it.
- `theme::patch` gives a style with only the fields that the theme sets. `modal-backdrop` and the arrange parts use it.
- `draw_statusline` gives its paragraph the style of the row, and a notice in it takes `Model::part`. So a `bg` on `statusline` has a hole behind a notice.
- `draw_scroll_title`, `draw_mark` and the touch points clear their cells first and then draw. So they remove what is under them.
- The workspace builds ratatui with the feature `underline-color`, and a cell of its buffer has an underline color.

## Goals / Non-Goals

**Goals:**

- One rule for each row: the style of the row first, and each thing in the row adds its fields.
- One function that gives the fields of a part to add, in place of the closures that exist.

**Non-Goals:**

- A new way to merge styles. `theme::patch` is the only one.
- A change of `mu-model`, of the API or of the solver of the layout.

## Decisions

### D1: Two parts for the rows

`Part` gets `WorldTabRow` and `PaneTabRow`, right after `TitleScroll`. `Part::ALL` and the output of `mu config show` keep the parts of the rows together. `Theme::builtin` gets the values of the spec, also the new colors of `Tab`, `Title` and `Statusline`.

The row parts set `fg` too. The sign ` | ` and the empty cells have no part of their own. Without the `fg`, the sign has the text color of the terminal on a dark band, which is black on a light terminal.

Alternative: one part for both rows. Then the owner cannot give the world tab row another look, and the underline is on one kind of row only.

### D2: The row is the base, and each thing in it adds its fields

`Model` gets `added(part)`, which is `theme::patch` with the colors of the terminal. It stands beside `Model::part`. The closures `added` in `draw_arrange` and `draw_row` go. `draw_modal` calls it for its three patches, and `entry_styles` for `modal-match`.

Each row draws its paragraph with the style `Model::part` of its row part, as `draw_row` does with `arrange-row`. The spans take `Model::added` of their parts:

- `top_row` and `tab_spans`, with the base `world-tab-row`. The function `top_row` gets the name `world_tab_row`.
- `title_row`, with the base `pane-tab-row`. The function gets the name `pane_tab_row`.
- `draw_statusline`, with the base `statusline`. Only the notice needs a span with a style.
- `draw_scroll_title` clears its cells and then draws the name with the base `pane-tab-row` and the fields of `title-scroll` on it.

`Paragraph` gives its style to its whole area first. So the band covers each cell, and the gaps need no style.

If the row parts and `statusline` set no color, each cell looks as it does today. The base is then `Reset`, which is what `Model::part` of a name gives for each color that is not set.

Alternative: the row adds its fields on top at the end, as `modal-backdrop` does. Then a `bg` of a row hides the `bg` of a name, and the row is not the lowest layer.

### D3: Arrange mode keeps the row under its marks

`PaneView` gets the field `row: Option<Part>`, the part of the first row of the pane. It is `PaneTabRow` for a pane with a title row, `WorldTabRow` for the block `tabs`, `Statusline` for the block `statusline`, and `None` for each other pane.

Arrange mode clears the cells of a frame, a mark and a touch point before it draws them. After the clear, each of these cells that lies in the first row of its pane takes the style of `row` again. Each other cell stays empty. Then the pane part, `arrange-badge` or a touch part, and `arrange-picked` add their fields in the order of today, all through `Model::added`.

So one rule covers each case. A `tabs` or `statusline` pane beside another pane has many rows, and only its first row has the band. Such a pane gets a frame, whose top line draws on the band. The mark in its center and its lower touch points have no background.

`arrange-content` and `arrange-drop` add to the cells already, so they do not change.

Alternative: the style of the row as the base of each mark of the pane. Then the mark in the center of a pane of many rows gets the background of a band that is not there.

### D4: The underline has a color field

`Style` in `mu-config` gets `underline_color: Option<Color>`, and `FIELDS` gets `underline-color` after `underline`. `Style::set` reads it with `Color::parse`, as it reads `fg`. If the field is not set, `theme::style` sets the underline color to `Reset`, and `theme::patch` leaves it out. Both use `theme::color`, so a terminal without 24-bit color gets the closest index.

The field alone turns on no underline, because the modifier decides that. So a layer can set the color on a row and turn the underline on for one name.

`theme::text_style` does not change. A game sets no underline color.

A cell of a picture keeps its underline color, as it keeps its foreground color. In the kitty protocol these two colors hold the ids of the placement and of the image. So `modal-backdrop`, `arrange-content` and `arrange-drop` add their other fields only to such a cell (`add_style` in `crates/mu-tui/src/modal.rs`).

Alternative: a table for `underline` with a color in it, as Helix has. Then `underline = true` in a layer of today becomes an old form, and the change needs a migration.

### D5: The client sends the color to each terminal

The client asks no terminal whether it knows the color. The backend of ratatui writes it through Termina as `58:2::<red>:<green>:<blue>` or `58:5:<index>`, with colons. For a parser that does not know 58, the whole color is one parameter, and it drops the parameter. The sequence can hold other attributes and colors of the same cell too. With semicolons, the values after 58 could turn on another attribute, such as blink. That form was found neither in Termina 0.4.0 nor in the backend. Both sources were read.

### D6: No migration

Rule emdksk4pxe and the part "Migrations" of the page contributing/stored-data ask for a migration for each change to the format of stored data. A client layer is stored data. This change adds two names of parts and one name of a field. Each file that loads today still loads and keeps its meaning, so no old form exists that a step could find. So the four items of that page have no content here, and `STEPS` gets no step. The later rename of the old parts in #693 needs one.

### D7: The glossary shows how the terms relate

The page `glossary.md` starts with a table "The parts of the screen" with three columns: the term, its kind, and the thing that it is part of. It holds only terms of the screen that have an entry on the page. Each new or changed entry ends with two lines: "Not", which names the terms that a reader can mix up with it, and "Do not say", which lists the words to avoid.

### What enforces each rule

The tests of the scenarios enforce each requirement. The property test of I1 enforces the order of the styles. The test of the built-in values lists each part, so it finds a part that `Part::ALL` leaves out. Review alone enforces the text of the docs and the lines "Do not say".

### Telemetry, seams and diagrams

The change adds no entry point, no exit point, no seam and no planned part of the architecture. So it needs no span, no metric, no contract test and no diagram.

## Risks / Trade-offs

- [A terminal does not know the underline color and turns on something else] → D5 gives the form that such a terminal drops. A terminal that drops the whole sequence also loses the attributes and the colors in it. Nobody tried a real terminal of that kind. With `underline-color = "default"` on `pane-tab-row`, the client does not send the form.
- [The band has a weak contrast to a terminal with a similar background, such as `#282c34`] → A layer sets another `bg`, and #485 looks at the colors again.
- [Without 24-bit color, the band and the gray become the closest indexes, and their contrast is lower] → The names stay readable, and a name, an index or a 24-bit color in a layer replaces them.
- [The old and the new terms stand side by side until #693] → The proposal and the glossary map each old term to the new one.

## Migration Plan

None, as D6 says. A return to the older build needs a layer with no `world-tab-row`, no `pane-tab-row` and no `underline-color`.

## Requirement map

| Requirement | Decision |
|---|---|
| The tab rows have a style | D1, D2 |
| The built-in styles of the tab rows | D1, D4 |
| A row is under each thing that it shows | D2, D3 |
| An underline can have a color of its own | D4, D5 |
| Each part of the chrome has a style | D1 |
| The built-in theme | D1 |
| The theme table sets each field of a style | D4 |
| The built-in styles of the arrange parts | D1, D3 |

## Reuse

- The style of a row and the fields on it: `draw_row` in `crates/mu-tui/src/view.rs`, with `arrange-row` and `arrange-key`.
- `Model::added`: `patch` in `crates/mu-tui/src/theme.rs`, and `Model::part` in `crates/mu-tui/src/model.rs`.
- The field `underline-color`: `fg` and `bg` of `Style` in `crates/mu-config/src/theme.rs`.
- The field `row` of `PaneView`: the field `part` in `crates/mu-tui/src/arrange_view.rs`. The cells of an element: `clear` in `crates/mu-tui/src/view.rs`.
- The colors: `docs/brand/src/palette.json`.
- The tests of the cells: `cells_of` and `with_theme` in `crates/mu-tui/tests/app.rs`, and `look_of` in `crates/mu-cli/tests/support/process.rs`.

## Invariants

- I1: For any theme, each cell of a world tab row, a pane tab row and a statusline has each field that the part of its name sets, and the field of the row part for each other field. Enforced: `crates/mu-tui/src/view.rs`. Test: `each_cell_of_a_row_starts_from_its_row_part`.
- I2: A theme whose parts set only the colors of the terminal and no attribute draws a plain chrome, with no underline color. Enforced: `crates/mu-tui/src/theme.rs`. Test: `a_plain_theme_draws_plain_chrome`.
- I3: Each theme reads back from the reply that carries it, also with an underline color. Enforced: `crates/mu-config/src/theme.rs`. Test: `a_checked_theme_reads_back_from_its_text`.

## Not covered

- A terminal that shows no underline on an empty cell. The line then shows only under the names. Rex and Ghostty show it.
- A terminal that does not know a color for an underline. The line then has the color of each name.
- The contrast of the bands in a terminal with a palette of its own for the 256 colors, because the client does not know those colors.
- A world tab row in a layout with no rule under it, such as one with `tabs` alone on its side. It gets no line, and a layer can turn one on.
