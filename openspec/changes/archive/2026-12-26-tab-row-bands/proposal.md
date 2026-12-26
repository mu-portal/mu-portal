# Proposal

## Why

The row of the worlds and the row at the top of each pane are plain text on the background of the terminal. In a layout with three panes, they do not stand out from the lines of a game. A `bg` on the parts of the names gives a chip behind each name, and no band over the row.

Issue #866 tracks this change, in Phase 2. The change closes no other issue.

## Terms

The two rows had names that a reader could swap. This change uses new terms:

- World tab row: the row that lists the worlds. One name in it is a world tab. The specs call it the top row or the row of world tabs.
- Pane tab row: the first row of an output pane, with the names of its blocks and of its tabs. One name in it is a pane tab. The specs call it the title row.

The requirements and the scenarios that exist keep their names, because the tests take their names from them. Issue #693 replaces the old words everywhere.

## What Changes

- Two new theme parts, `world-tab-row` and `pane-tab-row`, style each cell of a row.
- The names, the notices of the statusline and the marks of arrange mode add their fields to the row under them. Today they replace its background.
- The built-in theme gives the two rows and the statusline a dark background. It draws a faint line at the lower edge of each pane tab row.
- A new field `underline-color` gives the underline of a part a color of its own.
- The glossary gets the new terms and a small taxonomy of the screen.

## Choices that the owner notices

The look:

- The background is `#342c42`, a plum of the brand palette. It covers the world tab row, each pane tab row and the statusline.
- The names of the parts `tab` and `title` change from `#7f848e` to `#a89d8d`, a gray of the brand palette. Its contrast on the band is 5.0:1. The old gray has only 3.5:1 there.
- The focused names stay blue, and the mark of unseen lines stays amber. Issue #485 gives the other parts the colors of the brand.
- The line under a pane tab row is `#5c6370`, the color of the rules, also under a blue name.
- The world tab row has no line, because a rule lies under it in the default layout.
- The empty cells of a tab row and the sign ` | ` have the text color `#a89d8d`. Today, the sign has the text color of the terminal.
- On a light terminal, the bands are dark bars. Their text has a color of its own, so it stays readable there.

What does not change:

- A rule keeps its style, so a rule of columns stands between two pane tab rows.
- The scroll bar starts below the pane tab row. So the band covers the full width of the pane.
- A screen under the minimum and the box of the loading have no band.
- The alert bar covers the first row of the lines, and not a tab row.

Arrange mode:

- The badges and the touch points draw on top of the band.
- The last row of arrange mode keeps its look with no background. The layout gets one row less while the mode is on, so the statusline moves up one row and keeps its band.

The theme:

- `bg = "default"` on a name shows the background of the terminal behind that name.
- `bold = false` on a name takes off the bold of the row for that name.
- `underline = false` on `pane-tab-row` removes the lines.

Not tested: a terminal that does not know a color for an underline. The owner saw a sample of the bands and of an underline in Rex.

## Differences from the convention of the field

- Helix has a part for the whole row of the buffers, `ui.bufferline.background`, and parts for the names in it. This change does the same for its two rows.
- Helix gives an underline a color in the same field as its style. Here the color is a field of its own, because each field of a style has one value and merges apart.

## Not in this change

- A part for the row of the statusline. The part `statusline` covers its row already. Issue #222 holds the styles of its segments.
- The brand colors for the other parts. Issue #485 holds them.
- New names for the parts `tab`, `tab-focus`, `tab-unseen`, `title`, `title-front` and `title-scroll`, and the new terms in the other specs, pages and tests. Issue #693 holds them.
- Another form of the underline, such as a curl.
- An outline around one tab.

## Documentation

The guide `guides/client.md` gets the two parts, the field and the new values. The page `contributing/tui-style.md` and the decision page `decisions/client-chrome.md` say today that the built-in theme sets no background, so both change. The page `glossary.md` gets entries for the world tab row, the world tab, the pane tab row, the pane tab and the statusline, and the taxonomy. The entry "tab" changes with them.

No command and no `mu` verb changes. The command reference, the decision page Command names and the dictionary in code get no new word.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-theme`: the two row parts, the order of the styles on a row, the built-in values and the field `underline-color`.

## Impact

`mu-config` (the parts, the field and the built-in theme), `mu-tui` (the styles and the draw functions), the tests of `mu-cli`, the docs and a change note. The API, `mu-model` and the server do not change. No new dependency. An older client refuses the theme of a newer server and keeps its last theme. The project does not support a client and a server of two versions.
