---
name: tab-row-bands
mode: short
status: adopted
recall: done
---
# Exploration: tab-row-bands

## Problem

Question: How does the theme give the whole row of the world tabs and each whole row of pane tabs a background, and does a row get an outline?

Why: The owner asks for it from daily use (#866). In a layout with three panes, the two kinds of row do not stand out from the lines of a game.

If nothing is done: A `bg` on `tab` or `title` gives a chip behind each name, which the owner tried and does not want.

- K1: The subject is the row. There are no chips and no outline around one tab.
- K2: An outline costs no more rows.
- K3: The change uses the pattern of `modal-backdrop`, the function `patch` of `crates/mu-tui/src/theme.rs`, and adds no second one.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The style of a name replaces the background under it today, so the names must add to the row | The band has no holes without a change to the names | tested | `style` in `crates/mu-tui/src/theme.rs` sets `bg` to `Reset` for a field that is not set, and `patch` sets only the fields that are set | none: the code holds it |
| A2 | Rex and Ghostty draw an underline on an empty cell | An underline shows only under the names | tested | A screenshot of the owner from Rex on 2026-12-26 shows the line under the empty cells. `src/renderer/generic.zig` of Ghostty adds the underline to each cell that is not invisible. No other terminal was tried | none: the design holds it |
| A3 | An underline takes the text color of its cell, unless SGR 58 gives it a color | One line has one color with no new field | tested | If the style has no underline color, `generic.zig` takes `fg` | none: the design holds it |
| A4 | A terminal that does not know SGR 58 ignores it | The sequence turns on another attribute there | tested | Termina 0.4.0 writes `58:2::r:g:b` with colons (`src/escape/csi.rs`), so the whole color is one parameter. The sequence can hold other attributes too. The parser of `vt100` 0.18.1 drops it. No real terminal without SGR 58 was tried | none: the design holds it |
| A5 | A new part and a new field make no old configuration file bad | The change needs a migration step | tested | `Theme::from_table` in `crates/mu-config/src/theme.rs` refuses only a part or a field that it does not know, and no name goes away | none: the design holds it |
| A6 | A dark band with its own text colors reads well on a light terminal too | The built-in theme needs two variants | tested | The contrast on `#342c42` is 5.0 for `#a89d8d`, 5.6 for `#61afef`, 7.7 for `#e5c07b` and 5.4 for `#9da5b4`. Both colors of each cell come from the theme, so the terminal has no part in it | none: the design holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | What are the names of the two rows and of their parts? | "World tab row" with `world-tab-row`, and "pane tab row" with `pane-tab-row`. One name in a row is a world tab or a pane tab | operator | no | yes | yes |
| C2 | Does the built-in theme have a band? | Yes, `#342c42` of the brand palette on both rows | operator | no | yes | yes |
| C3 | Which text colors change with it? | `tab` and `title` become `#a89d8d`. The other colors wait for #485 | operator | no | yes | yes |
| C4 | Does the statusline get a part of its own? | No. `statusline` already covers its row, and it gets the same background. The hole behind a notice goes. Segments, blocks and separators wait for #222 | operator | no | yes | yes |
| C5 | Which outline does a row get? | An even, faint underline in `#5c6370` on each pane tab row. None on the world tab row, which has a rule under it. A new field `underline-color` gives the color | operator | no | yes | yes |
| C6 | Which style wins on a row, also in arrange mode? | The row is the lowest layer. Each name, notice, badge and touch point adds to it | operator | no | yes | yes |
| C7 | What does the glossary get? | Entries for the two rows, their tabs and the statusline, with the lines "Not" and "Do not say" | operator | no | yes | yes |
| C8 | Does the glossary get a taxonomy? | One small table of the parts of the screen: each term, its kind and the thing that it is part of. The owner asked about its value | agent | no | yes | yes |
| C9 | What happens to the old terms and the old part names? | They wait for #693: the other entries, "title row" and "top row" in all texts, and the names of the parts `tab` and `title` with a migration step | operator | no | yes | yes |
| C10 | What text color do the empty cells and the sign between the blocks and the tabs of a group have? | `#a89d8d`, set on the two row parts. Without it, the sign has the text color of the terminal, which is black on a light terminal | agent | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | yes | A layer in the configuration directory holds the names of the parts and of the field |
| adds | no | The row takes a base style and the names add to it, as `arrange-row` and `arrange-key` do now |
| hard | no | A later rename of a part or a field is one step in `STEPS` of `crates/mu-server/src/migrate.rs` |
| visible | yes | The owner sees the band, the underline and the new gray |
| breaks | no | A layer that sets its own colors keeps them, and each old name stays |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The parts `world-tab-row` and `pane-tab-row` and the field `underline-color` in a client layer | One step in `STEPS` of `crates/mu-server/src/migrate.rs` writes the new name into the layers | not supported: a part has one place, the table `[theme]` | A copy of a layer holds the same names and works | Each field merges apart, and the later layer wins | A layer that is deleted and written again works, because the names point at no other data |

## Walkthrough

- The owner starts `mu client` with a layout of three panes and no `[theme]` table.
- Row 1 has a plum band from its first column to its last. `[alpha/aria]` is blue and bold on it, and `beta/bryn` is warm gray. A rule lies under the band, as before.
- The first row of each output pane has the same band over the width of the pane, with a faint line at its lower edge. The rule between two panes keeps its own look.
- The scroll bar of a pane starts below the band.
- The statusline has the same band with no line. A notice in it has the band behind it.
- The owner presses Alt+S. The name in the pane tab row is in reverse, and the text of that name has the color of the band.
- The owner presses Alt+L. The badges draw on the bands, and the last row shows the keys of arrange mode with no band.
- The owner writes `[theme.pane-tab-row]` with `underline = false` and runs `mu config reload`. The lines go, and the bands stay.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A6, C2, C5, C6, N1 | none |
| old-data | A5, N1, `crates/mu-config/src/theme.rs` | none |
| evidence | A2, A4, A6, and the messages of the owner for C1 to C7 and C9 | O1 |
| cells | C1 to C10 | none |
| undecided | Walkthrough, C4, C6 | O2 |
| unasked | C5, C7, C8, K1, K2 | none |
| prior-art | No section, because the trigger `adds` is no | none |
| contradiction | C5 against C6, C4 against C9 | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | A4 | Nobody tried a real terminal that does not know SGR 58, so the underline color can do harm there | accepted | The owner knew that only the source of Ghostty was read for this color, and chose the line. The colon form is one parameter, so a parser that does not know it drops only that parameter. A terminal that drops the whole sequence loses the other attributes in it, and the design names that risk | yes |
| O2 | C6 | The last row of arrange mode covers the statusline, so its band goes away while the mode is on | refuted | The claim is wrong. The layout gets one row less in arrange mode (`solved_now` in `crates/mu-tui/src/geometry.rs`), so the statusline moves up one row and keeps its band. `arrange-row` is a row of its own with its own part | yes |

## Not yet specified

None.
