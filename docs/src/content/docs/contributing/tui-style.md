---
title: The style of the client
description: The rules for the look of the terminal client. They cover theme parts, leader glyphs, blink, and the proof that each change needs.
sidebar:
  order: 6
---

This page is the only place that states the rules for the look of the terminal client. The decision [The chrome of the client](/decisions/client-chrome/) gives the reason for the chrome. The guide [The client configuration](/guides/client/#the-theme) tells a player how to change the theme.

The chrome is the part of the screen that is not text of a game. It holds the tabs, the rules between panes, the pane tab rows, the statusline, the hints and the notices of the client.

## Styles come from the theme

Each element of the chrome has a part of the theme. A part is a named style in the table `[theme]` of the client layers. A draw function takes the style of its part from the theme. It sets no color and no attribute of its own.

A new element of the chrome gets a new part and a built-in value for that part. The guide of the client configuration gets a line for the part.

## A kind of line shows by its leader and its style

The client adds lines of its own to the outputs: notices and system lines. A leader is the short text in front of such a line. The client shows the kind of a line by its leader and by the style of its part. The client never uses an ASCII mark, such as `-- ` or `>>`, to show a kind of line.

## A time divider is a row and no line

A [time divider](/glossary/#time-divider) stands above a line, and it is no line itself. The core finds the boundary and gives it with the line, so no client compares the times of two lines. The client gives the row no number and no position in the text. So a search, a copy and a selection leave it out, and only the scroll counts it.

- The row has the form of a heading in the help: `── `, the words, a space and then `─` up to the last column of the text.
- The row has the source bar in the status column, because the client writes it.
- The part `time-divider` of the theme sets the style of the row. The part has no leader, because the row starts with `── `.
- The row always takes one row of cells. In a narrow pane, the words get shorter, and they never wrap.

## The status column proves the source

A game can send the text, the leader and the colors of any line of the client. So the leader and the style of a line help the eye, and they do not prove who wrote the line. The proof is the status column: the first column of each output and of the lines of the search view. Only the client fills it.

These rules keep the proof:

- No text of a game reaches the status column, and no style of a game does. A wrapped row, a prompt and a picture start in the second column.
- The column shows one of two glyphs. The source bar `▎` marks a line that the game did not send, and `�` marks a line of a game that lost a hidden character.
- The theme sets the style of the two glyphs with the part `source-bar`. It cannot set the glyphs, and no field hides them. A theme that could change them could also remove the proof.
- A new kind of line that the client adds to an output gets the source bar.

## Only the cursor blinks

By default, the cursor is the only thing on the screen that blinks. No other element blinks or flashes. Only the box of the loading changes on a timer. A notice shows steadily and goes away one time. A theme part has no blink attribute.

Text of a game is the one exception. It blinks only if the user sets the field `game-blink` of a client layer to `true`. The default is `false`, and the core then leaves the blink out of the style of the text.

## Glyphs

A leader glyph is a Unicode character with a wide default presentation. Such a character shows in two columns without a variation selector. The startup probe measures how wide the terminal draws it, and the client cuts each row by that measure.

A glyph never needs a Nerd Font, because a Nerd Font is not on every machine. The theme sets each leader glyph. The theme can set an empty glyph, and the line then shows its text alone.

The two glyphs of the status column are different. They have an ambiguous width, so a terminal can draw them wider than one column. The client counts each of them as one column on every terminal. On a terminal that draws them two columns wide, the text of the row then shows one column further right. The rules between the panes have the same limit there.

## Background

Three kinds of row have a background color in the built-in theme: the [world tab row](/glossary/#world-tab-row), each [pane tab row](/glossary/#pane-tab-row) and the statusline. The background goes over the whole row, from its first column to its last. No name has a background of its own, because the subject is the row.

Each part that shows in such a row has a text color of its own too. So the row reads the same on a dark terminal and on a light one. The contrast between the background and a name, a notice or the text of the statusline is 4.5:1 or more.

The built-in theme sets no background color on the lines of a pane. The client keeps the background of the terminal there, because the text of a game takes its default color from the terminal. Another element that must stand out, such as the alert bar of a warning, uses the attribute `reverse` and not a background color.

## A row is the lowest layer

The style of a row with a background lies under each thing that shows in the row. A name, a notice, a badge or a touch point adds only the fields that its part sets. The other fields of the row stay. The draw function draws the row with the style of its part first, and then adds the fields of each thing with `Model::added`. With `Model::part` in its place, the background gets a hole behind the thing.

This holds in arrange mode too. An element that clears its cells first gives them the style of the row back before it draws.

## Overlays

An overlay is client chrome that the client draws over the solved layout. It is not a block of the layout, so it moves no pane. Only the row of arrange mode that names the streams that no pane shows takes a row from the panes. The client has these kinds of overlay:

- The alert bar, one row over the top row of the pane of the world, which is `main` in a layout with `main`.
- A modal, one box with a frame and a title, such as the entry view.
- The confirm box, which asks before a quit.
- The overlay of arrange mode: a frame, a mark and touch points over each pane, the lists of the picked output, the row of the streams that no pane shows, and the last row of the screen.

The client shows at most one modal at a time. It draws the modal last, over every pane, the alert bar and the statusline. A modal has its own key context. The entry view, the history search and the list of the drafts take their keys from `[keys.modal]`. While one of them is open, no key goes to the keymap of the panes. One key is different: the key that opens the history search moves the selection in it. A key that the modal context does not bind does nothing, except a typed character, which goes to the filter of the entry view or to the search text. A paste goes there too, and the mouse wheel moves the selection. Every other mouse event does nothing. Esc closes the modal before it removes the alert bar.

The content of a modal gives its size, inside a margin of 2 columns and 1 row on each side of the screen. The client centers the entry view. If its lines do not fit, the modal scrolls, and the bottom row of its frame shows the rows in view.

The client has these modals: the entry view, the completion menu, the history search, the search view, the list of the drafts and the box `not shown` of arrange mode. The box sits in the center, as the entry view does. The completion menu sits above the editor with the input focus, with no backdrop. If it does not fit there, it sits below the editor. A resize that leaves it no room closes it. Its keys come from `[keys.completion]`. A typed character goes to the editor, and a paste closes the menu. Each other key that the menu does not bind closes it, and then acts as it does with no menu. The guide [The client configuration](/guides/client/) describes it.

The history search also sits next to the editor, in the same place as the completion menu. It has no backdrop. It is as wide as the screen. Its search row is the last row inside the frame, and the best match is right above it. The count of the different texts in the history gives its height, up to 10 rows, so the box keeps its size while the player types.

The list of the drafts follows the history search in its place, its size, its search row and its style parts. The name of the editor takes `modal-name`, the name of the world takes `modal-argument`, and the age takes `modal-description`. The question of a delete stands before the text of its row and has the style of that text.

The confirm box asks before the client ends. It is not one of the modals, because it also asks on a small screen and during the loading of the journal, and a resize does not close it. It has its own key context, `[keys.confirm]`, and nothing else answers it. The client draws it last, in the middle of the screen, and it takes the style parts of a modal. A row for a text that the quit loses takes `notice-warning`. The last row names the keys, from the keymap. On a small screen and in the box of the loading, one short row asks the same.

Arrange mode is not a modal, but it has its own key context too. While the mode is on and no box is open, each key and each wheel step goes to the keymap of `[keys.arrange]`. While the box `not shown` is open, they go to `[keys.modal]`. No key reaches the editor.

One function computes the overlay of arrange mode from the solved layout: the cells of each frame, mark, touch point, list row and part of the last two rows. The draw code and the mouse code both read its result, so a click acts on the element that the screen shows in that cell. A new element of the overlay goes into that function, and not into the draw code alone.

Each pane of arrange mode takes one of the parts `arrange-pane-1` to `arrange-pane-6`, which gives the color of its frame and of its mark. The other parts add their fields to that style: `arrange-badge` for a mark in the small form, `arrange-picked` for the mark of the picked block, and `arrange-touch` and `arrange-touch-active` for an arrow or a stack point. `arrange-content` adds to each cell of text of a pane, and `arrange-drop` to each cell where the picked block lands. The last row takes `arrange-row`, a key name in it adds `arrange-key`, and its label adds `arrange-badge`. A reason that the layout rules give takes `notice-warning`.

The mode never shows a state by color alone. The picked pane has a heavy frame, and the pane of the second block has a double frame. The badge of each of the two blocks has bars of the same kind beside its mark.

The entry view has two layouts: the help, which is for reading, and the list of commands, which runs an entry. From the top, the view holds a filter row, the list, and a detail area under a rule. The list keeps one selected row, and the view scrolls to keep it in view. The detail area shows the keys and the full description of the selected entry, wrapped to two rows. A screen with too few rows for 2 rows of the list has no detail area. The help has three columns: the name and the argument, the keys, and the description. The list of commands has no keys column, so the descriptions get the room. In the help, the heading of a group is a rule across the list, such as `── Editor ───`. An empty row comes before each heading but the first. A filter shows no heading and no empty row. The size of the view comes from the full help layout, so a filter does not change it.

The style parts of a modal are `modal`, `modal-frame`, `modal-title` and `modal-backdrop`. The entry view adds `modal-heading` for a group and `modal-key` for the keys. It also adds `modal-match` for the matched characters, `modal-selected` for the selected row and `modal-filter` for the hint of an empty filter. The history search uses these three parts too, and its sign `⏎` for a line break takes `modal-filter`. The selected row of the completion menu takes `modal-selected`. The columns of a row have their own parts: `modal-name` for the name, `modal-argument` for the text of the argument and `modal-description` for the description. The name stands out in bold, and the argument and the description are dim. `modal-match` and `modal-selected` add to the style of the cell under them. The `─` cells of a heading rule take `modal-frame`, and its name takes `modal-heading`. With the built-in theme, a modal sets no background color, and the panes under it do not dim.

## The box of the loading

While the client reads the journal at its start, a box shows the progress alone on the screen. It is not a modal, because no layout is under it and it has no key context. It has no theme part of its own. It takes `modal-frame` for its frame and the empty part of its bar, and `modal-title` for its title and the filled part. The count takes `modal`, and the rows under it take `notice-warning`.

The client draws the box again on a timer, so the bar and the count change. The box grows only when the text under the count needs more rows, for example with the cause of a lost server.

## The proof of a change to the look

Each new element of the chrome has a test that reads the text, the color and the attributes of its cells. The tests of `mu-tui` read the cells that the client draws. The tests of the built binary read what the terminal gets, through a terminal emulator in the test.

A snapshot test with `insta` keeps the screen of each new state as text. So the look shows in the diff of the pull request. A change to the look fails the test until a person accepts it with `cargo insta review`.

A screenshot is not proof. It depends on the font, the theme, the size of the window and the terminal, and no check reads it. The documentation can hold a picture, but no review asks for one.

## The bar

These programs set the bar for the look of the client: lazygit, Helix, Zellij and starship. The statusline of Claude Code is the bar for a statusline. A proposal for a new element names the program whose element it follows, and each place where it differs.
