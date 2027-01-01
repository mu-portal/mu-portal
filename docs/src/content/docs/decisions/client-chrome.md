---
title: The chrome of the client
description: One built-in layout, rules of one cell between panes, a theme in the client layers, and a test of the style of each element of the chrome.
sidebar:
  order: 25
---

## Decision

The chrome is the part of the screen that is not text of a game. It holds the tabs, the rules between panes, the pane tab rows, the statusline and the hint with no world. The [status column](/decisions/output-pane/) of each output and of the search view is a part of it too. Four rules decide how the client draws it.

1. There is one built-in layout, `default`. It has the tabs on the first row and the output of the current world below them. The pose editor comes next, and the statusline is on the last row. Each other layout is a layout file.
2. A rule of one cell lies at each boundary between two panes. A row of `─` lies between two parts of a split of rows. A column of `│` lies between two parts of a split of columns. Where rules meet, the client draws the joined box character, such as `┬` or `┼`. The counts of an editor cover the cells of a rule that they take, also a joined character. The client draws no frame on the outer edge of the screen. One rule is the exception: an editor that is bound to an output has a rule below it also at the bottom edge, because that rule holds the name of its target.
3. The style of each part of the chrome comes from the table `[theme]` of the client layers. One built-in theme gives the parts 24-bit colors. It sets a background on the [world tab row](/glossary/#world-tab-row), on each [pane tab row](/glossary/#pane-tab-row) and on the statusline, and on nothing else. A layer changes only the fields that it names. The part `source-bar` is the style of the status column. A layer cannot change the two glyphs of that column, because they prove who wrote a line. The guide [The client configuration](/guides/client/#the-theme) lists the parts and the values.
4. Each change to the look of the client has a test that reads the style of the cells of each new element. The page [The style of the client](/contributing/tui-style/#the-proof-of-a-change-to-the-look) gives the rule.

## Reason

Before this decision, the screen had no chrome. The tabs, the output, the editor and the statusline were plain text with no style. Panes on top of each other had no line between them, so a player did not see where a pane ended or what to drag. Every test passed, because the tests read the text and the coordinates of the screen. No test said that the screen looked barren.

Several built-in layouts gave a player choices that the layout files already give. One built-in layout that shows every block is a better start. A player who wants another screen writes a layout file or uses arrange mode.

tmux, Zellij, Helix and lazygit draw a line of box characters between panes. A rule of one cell shows the boundary and is the handle of a drag. An outer frame costs two rows and two columns and shows no boundary, so the client draws none.

A theme in the client layers uses the merge that every other client field uses. So a device can change one color, and `mu config show` names the layer that set each field. The lines of a pane keep the background of the terminal, so the built-in theme works on a dark terminal and on a light one.

The two kinds of tab row and the statusline are not text of a game, but as plain text they looked like it. With several panes on the screen, the start of each pane was hard to see. A background over the whole row shows it and costs no row. Each part in such a row sets its text color too, so the row reads the same on a light terminal. A background behind each name alone draws the eye to the names and not to the row. Each pane tab row also has a faint line at its lower edge, because no rule lies under it. The world tab row has a rule under it in the built-in layout, so it has no such line.

Tests read the color and the attributes of each cell, so a change to the look fails a test. A screenshot depends on the font, the theme and the terminal, and no check reads it. ratatui proves its widgets with tests of the cells too, and keeps its images for its documentation.

## Consequences

- The default layout costs four more rows than a screen with no rules and no statusline. In a terminal of 24 rows, the output gets 18 rows.
- A rule of rows is a drag handle, as a divider and a pane tab row are. The rule under the mouse shows in the style `rule-active`, so the client asks the terminal for a report of each move of the mouse.
- A terminal that does not set `COLORTERM` to `truecolor` or `24bit` gets the closest color of the 256-color table for each 24-bit color.
- 256 colors are the least that the client supports. The built-in theme and the colors of the panes in arrange mode rely on that table. The client has no theme for a terminal with 16 colors or with none.
- The lines of a game keep their own colors, unless a [line rule](/guides/configuration/#colors-for-a-name-or-a-line) of the player changes them. The theme styles the chrome. In a line of a game, it adds a style only to a [link](/guides/client/#links), and to the cells behind a modal or in arrange mode.
- Named themes, theme files and a light variant of the built-in theme are not part of this decision.
- The page [The style of the client](/contributing/tui-style/) holds the rules for the look of each new element of the chrome.
