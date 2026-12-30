# entry-view Specification

## Purpose

Defines the entry view of the terminal client: one modal that lists the entries of the registry, in the help layout and in the palette layout, and runs the entry that the user selects. It covers the rows and their keys, the filter and its ranking, the selection, the argument step, the detail area and the page of an entry.

## Requirements

### Requirement: Help opens the entry view in the help layout
The command `/help-toggle` and the entry `help-toggle` SHALL open the entry view in the help layout, and F1 SHALL run `help-toggle` by default. The title of the view SHALL be `Help`. The help layout SHALL list the entries under the heading of their group, in the order of the groups. Inside a group, the entries SHALL keep the order of the registry. A heading SHALL be a rule that holds the name of its group. The client SHALL add no line to the notices output for help.

#### Scenario: /help opens the help layout
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/help-toggle` and presses Enter
- **THEN** a modal with the title `Help` shows, and a row of it holds `Worlds`
- **AND** a later row of it starts with `world-connect [world]`
- **AND** the editor is empty
- **AND** after Esc, no row of `main` holds `world-connect [world]`

#### Scenario: The groups are in order
- **GIVEN** the client runs on a screen of 120 columns and 200 rows
- **WHEN** the user presses F1
- **THEN** the view has eleven headings
- **AND** from top to bottom they are `Editor`, `Completion`, `History`, `Scroll`, `Search`, `Worlds`, `Blocks`, `Layouts`, `Arrange`, `Modal` and `Client`

### Requirement: Palette opens the entry view in the palette layout
The command `/commands-toggle` and the entry `commands-toggle` SHALL open the entry view in the palette layout. By default, Ctrl+Shift+P SHALL run `commands-toggle` in the panes and in a modal. The title of the view SHALL be `Commands`. The palette layout SHALL list each entry except the modal entries and the arrange entries, in one flat list, in the order of the registry, with no heading.

#### Scenario: Ctrl+Shift+P opens the palette
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** a modal with the title `Commands` shows
- **AND** its first row of entries starts with `editor-send`
- **AND** no row of it holds `Worlds` alone

#### Scenario: The palette lists no modal entry
- **GIVEN** the client runs on a screen of 120 columns and 200 rows
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** no row of the list starts with `modal-`, and the only row that starts with `arrange-` is the row of `arrange-start`
- **AND** after Ctrl+Shift+P closes it and F1 opens the help, a row starts with `modal-run` and a row starts with `arrange-save`

### Requirement: Help and palette close or switch the view
IF the view is open in the layout of `help-toggle` or `commands-toggle`, THEN the entry SHALL close it. IF the view is open in the other layout, THEN the entry SHALL switch the view to its own layout and keep the filter. In the argument step, `help-toggle` SHALL leave the step and switch to the help layout with the filter of the list. In the argument step, `commands-toggle` SHALL close the view. Arrange mode SHALL keep its keys, so both entries SHALL do nothing while it is on.

#### Scenario: F1 closes the help
- **GIVEN** the view is open in the help layout
- **WHEN** the user presses F1
- **THEN** no modal shows

#### Scenario: Switch from the help to the palette
- **GIVEN** the view is open in the help layout, and the filter holds `lay`
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** the title of the modal is `Commands`
- **AND** the filter row holds `lay`

#### Scenario: Ctrl+Shift+P closes the palette
- **GIVEN** the view is open in the palette layout
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** no modal shows

#### Scenario: F1 in the argument step
- **GIVEN** the view is open in the palette layout, the filter holds `conn`, and the user opened the argument step of `world-connect`
- **WHEN** the user presses F1
- **THEN** the title of the modal is `Help`
- **AND** the filter row holds `> conn`

#### Scenario: No help in arrange mode
- **GIVEN** arrange mode is on
- **WHEN** the user presses F1
- **THEN** no modal shows, and arrange mode is still on

### Requirement: A row shows the entry, its keys and its description
In the help layout, each row of an entry SHALL show its name and the text of its argument, then its keys, then its description. The text of the argument SHALL be `<word>` for a required argument and `[word]` for an optional one, with the word of its kind. In the rows of the view, the keys SHALL start in one column, and the descriptions SHALL start in a second column. A row wider than the view SHALL be cut at the right padding.

#### Scenario: The columns line up
- **GIVEN** the client runs on a screen of 160 columns and 60 rows
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** the description of `editor-send` and the description of `world-connect` start in the same column

### Requirement: A row of the palette has no keys
In the palette layout, a row of an entry SHALL show its name and the text of its argument, then its description, with no keys. The descriptions SHALL start in one column.

#### Scenario: The palette has no keys column
- **GIVEN** the client runs with the built-in keys on a screen of 120 columns and 40 rows
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** the row of `editor-send` holds no `enter`

### Requirement: The detail area shows the selected entry
The entry view SHALL have a detail area at its bottom, inside the frame. The area SHALL hold a rule in the style of `modal-frame`, then two rows. The rows SHALL hold the keys of the selected entry in the style of `modal-key`, or `no key` for an entry with no key. Then they SHALL hold ` · ` and the full description of the entry, wrapped.

#### Scenario: The detail of the selected entry
- **GIVEN** the client runs with the built-in keys on a screen of 80 columns and 24 rows
- **WHEN** the user presses Ctrl+Shift+P and types `client-quit`
- **THEN** the detail area starts with `ctrl+c, ctrl+d · leave the client`
- **AND** it ends with `the lines not sent yet`

#### Scenario: An entry with no key
- **GIVEN** the client runs with the built-in keys on a screen of 80 columns and 24 rows
- **WHEN** the user presses Ctrl+Shift+P and types `layout-use`
- **THEN** the detail area starts with `no key · set the layout of this device`

### Requirement: The detail area follows the step and the size
In the argument step, the detail area SHALL show the entry of the step. With no entry selected, its rows SHALL be empty. IF the box has fewer than 2 rows for the list, THEN the view SHALL have no detail area.

#### Scenario: The detail in the argument step
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, and the view is open in the palette layout
- **WHEN** the user selects the row of `layout-use-world` and presses Enter
- **THEN** the detail area starts with `no key · set the layout of the current world`

#### Scenario: No detail in a small box
- **GIVEN** the client runs on a screen of 40 columns and 9 rows
- **WHEN** the user presses F1
- **THEN** the modal holds no rule row under the list

### Requirement: The keys of an entry come from the keymaps in use
The keys of an entry SHALL be every key that binds it in the keymap of its context: the modal context for a modal entry, the arrange context for an arrange entry, and the panes for every other entry. That keymap includes the layers of the player. The keys SHALL show in the row of the help layout and in the detail area, in the key names of the configuration, joined by `, `, in the style of `modal-key`. A key with an argument SHALL show it in parentheses after the key name.

#### Scenario: The keys of an entry
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses F1
- **THEN** the row of `editor-send` holds `enter, ctrl+m`
- **AND** the row of `world-next` holds `alt+right, alt+down`

#### Scenario: The keys of an arrange entry
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses F1
- **THEN** the row of `arrange-save` holds `ctrl+s`

#### Scenario: The keys of a layer
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "world-next"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses F1
- **THEN** the row of `world-next` holds `alt+right`, `alt+down` and `alt+n`

#### Scenario: A removed key does not show
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+right" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses F1
- **THEN** the row of `world-next` holds no `alt+right`

#### Scenario: A key with an argument
- **GIVEN** `clients/global.toml` holds `[keys]` with `"f8" = "world-switch beta/bryn"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` on a screen of 200 columns and presses F1
- **THEN** the row of `world-switch` holds `f8 (beta/bryn)`

#### Scenario: The default keys of a place
- **GIVEN** the client runs with the built-in keys on a screen of 200 columns
- **WHEN** the user presses F1
- **THEN** the row of `world-switch` holds `ctrl+g w 1 (1), ctrl+g w 2 (2)`, and the view shows no row of `world-switch-1`

### Requirement: The filter takes the typed text
The entry view SHALL have a filter row at its top, inside the frame. The row SHALL show `> ` and the text of the filter. With an empty filter, the row SHALL show `type to filter` in the style of `modal-filter`. A printable character with no modifier, or with only Shift, that `[keys.modal]` does not bind SHALL go to the end of the filter. The cursor of the terminal SHALL show at the end of the filter. The editor SHALL keep its text.

#### Scenario: Typed text goes to the filter
- **GIVEN** the editor holds `draft`, and the view is open in the palette layout
- **WHEN** the user types `foc`
- **THEN** the filter row holds `> foc`
- **AND** after Esc the editor holds `draft`
- **AND** the server records no player event

#### Scenario: A bound letter does not filter
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"q" = "modal-close"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses F1 and types `q`
- **THEN** no modal shows

### Requirement: Backspace and a paste edit the filter
A paste SHALL add its first line to the end of the filter. A carriage return SHALL end a line, as a line feed does, and a tab or a control character SHALL NOT reach the filter. `modal-erase` SHALL remove the last character of the filter. With an empty filter, `modal-erase` SHALL do nothing.

#### Scenario: Backspace removes a character
- **GIVEN** the view is open, and the filter holds `foc`
- **WHEN** the user presses Backspace
- **THEN** the filter row holds `> fo`

#### Scenario: Backspace on an empty filter
- **GIVEN** the view is open in the palette layout with an empty filter
- **WHEN** the user presses Down and then Backspace
- **THEN** the filter row holds `type to filter`
- **AND** the row of `editor-send-lines` is selected

#### Scenario: A paste with a carriage return
- **GIVEN** the view is open with an empty filter
- **WHEN** the user pastes `lay`, a tab, `out`, a carriage return and `x`
- **THEN** the filter row holds `> layout`

#### Scenario: A paste goes to the filter
- **GIVEN** the view is open with an empty filter
- **WHEN** the user pastes `layout` and a line break and `x`
- **THEN** the filter row holds `> layout`

### Requirement: The view marks the match
The characters of a row that match the filter SHALL be in the style of `modal-match`. IF no entry matches, THEN the list SHALL show the one row `no match`.

#### Scenario: The matched characters
- **GIVEN** the client runs with the built-in theme, and the view is open in the palette layout
- **WHEN** the user types `client-quit`
- **THEN** the cells of `client-quit` in the first row of entries have the color `#61afef` and bold

#### Scenario: No match
- **GIVEN** the view is open
- **WHEN** the user types `zzzz`
- **THEN** the list shows the one row `no match`
- **AND** after Enter the modal still shows

### Requirement: The view has a selection
The entry view SHALL select one row of an entry, in the style of `modal-selected`. When the view opens, and when the filter changes, the selection SHALL be on the first row of an entry. A heading, an empty row and the row `no match` SHALL NOT be selected. The view SHALL scroll so the selected row is in view.

#### Scenario: End selects the last entry
- **GIVEN** the view is open on a screen of 80 columns and 24 rows
- **WHEN** the user presses End
- **THEN** the last entry of the list is selected and shows in the view

#### Scenario: Down skips the empty row and the heading
- **GIVEN** the view is open in the help layout, and the last entry of the group `Editor` is selected
- **WHEN** the user presses Down
- **THEN** the first entry of the group `History` is selected

### Requirement: The move entries move the selection
`modal-up` and `modal-down` SHALL move the selection by one row of an entry. `modal-page-up` and `modal-page-down` SHALL move it by the rows in view less one, and by at least one row. `modal-top` and `modal-bottom` SHALL move it to the first and the last row of an entry. A move SHALL stop at the first and the last row of an entry.

#### Scenario: Down moves the selection
- **GIVEN** the view is open in the palette layout, and `editor-send` is selected
- **WHEN** the user presses Down
- **THEN** the row of `editor-send-lines` is selected
- **AND** the editor keeps its text and the history of sends is not walked

#### Scenario: Down skips a heading
- **GIVEN** the view is open in the help layout, and the last entry of the group `Editor` is selected
- **WHEN** the user presses Down
- **THEN** the first entry of the group `Completion` is selected

#### Scenario: Up at the first entry
- **GIVEN** the view is open, and the first entry is selected
- **WHEN** the user presses Up, PageUp and Home
- **THEN** the first entry is still selected

#### Scenario: The wheel moves the selection
- **GIVEN** the view is open, and the first entry is selected
- **WHEN** the user turns the wheel down one step
- **THEN** the second entry is selected

### Requirement: Enter runs the selected entry
In the help layout, `modal-run` SHALL open the page of the selected entry and SHALL run no entry. In the palette layout, `modal-run` SHALL run the selected entry. IF the entry takes an argument, THEN `modal-run` SHALL open the argument step instead. Every entry SHALL close the view, then run as a key runs it. An entry that acts on the text of the editor SHALL act on the editor. An entry that opens a modal SHALL replace the view.

#### Scenario: Enter in the help runs nothing
- **GIVEN** the editor holds `hi`, the fake world `alpha/aria` is the current world, and the view is open in the help layout
- **WHEN** the user presses Enter
- **THEN** the modal still shows, with the title `editor-send`
- **AND** the server records no player event
- **AND** after Esc twice the editor holds `hi`

#### Scenario: Run an entry from the palette
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, `alpha/aria` is the current world, and the view is open in the palette layout
- **WHEN** the user types `world-next` and presses Enter
- **THEN** no modal shows
- **AND** the top row shows `[beta/bryn]`

#### Scenario: Run an editing entry
- **GIVEN** the editor holds `hi`, and the view is open in the palette layout
- **WHEN** the user types `editor-undo` and presses Enter
- **THEN** no modal shows
- **AND** the editor is empty

#### Scenario: Help from the palette
- **GIVEN** the view is open in the palette layout
- **WHEN** the user types `help-toggle` and presses Enter
- **THEN** a modal with the title `Help` shows

#### Scenario: Quit from the palette
- **GIVEN** no text waits for the server, and the view is open in the palette layout
- **WHEN** the user types `client-quit` and presses Enter
- **THEN** the client quits

### Requirement: The argument step asks for the argument
The argument step SHALL show in the same view. Its title SHALL be the name of the entry. Its filter row SHALL take the text of the argument. Its list SHALL hold the values of the argument now. These are the worlds in the order of the top row, the block names of the layout, or the layout names. A text argument SHALL have no list. The text SHALL filter the values as the filter does. `modal-close` SHALL leave the step and show the list again, with its filter and its selection.

#### Scenario: The title of the step
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, and the view is open in the palette layout
- **WHEN** the user selects the row of `world-connect` and presses Enter
- **THEN** the title of the modal is `world-connect`
- **AND** the list holds `alpha/aria` and `beta/bryn`

#### Scenario: Esc returns to the list
- **GIVEN** the view is open in the palette layout, the filter holds `conn`, and the user opened the argument step of `world-connect`
- **WHEN** the user presses Esc
- **THEN** the title of the modal is `Commands`
- **AND** the filter row holds `> conn`
- **AND** the row of `world-connect` is selected

### Requirement: Enter in the argument step runs the entry
With an empty input, no value SHALL be selected until a move entry selects one. Text in the input SHALL select the first value that matches it. `modal-run` SHALL run the entry with the selected value. With no value selected and text in the input, `modal-run` SHALL run the entry with the text. IF the input is empty and no value is selected, THEN `modal-run` SHALL run an entry with an optional argument with no argument. In that case it SHALL do nothing for an entry with a required argument.

#### Scenario: Pick a world
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, `alpha/aria` is the current world, and the view is open in the palette layout
- **WHEN** the user types `world-switch`, selects the row of `world-switch`, presses Enter, types `bry` and presses Enter
- **THEN** no modal shows
- **AND** the top row shows `[beta/bryn]`

#### Scenario: Text for a text argument
- **GIVEN** the view is open in the palette layout
- **WHEN** the user selects the row of `layout-save`, presses Enter, types `mine` and presses Enter
- **THEN** no modal shows
- **AND** the layout `mine` exists

#### Scenario: An optional argument left empty
- **GIVEN** the fake world `alpha/aria` is the current world and is connected, and the view is open in the palette layout
- **WHEN** the user selects the row of `world-disconnect`, presses Enter, and presses Enter again
- **THEN** no modal shows
- **AND** `alpha/aria` is disconnected

#### Scenario: A required argument left empty
- **GIVEN** the view is open in the palette layout
- **WHEN** the user selects the row of `block-hide`, presses Enter, and presses Enter again
- **THEN** the title of the modal is still `block-hide`
- **AND** no block of the layout is hidden

#### Scenario: Text that matches no value
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, `alpha/aria` is the current world, and the user opened the argument step of `world-switch`
- **WHEN** the user types `zzz` and presses Enter
- **THEN** no modal shows
- **AND** the alert bar shows a warning that holds `zzz`
- **AND** the top row shows `[alpha/aria]`

### Requirement: A move selects a value in the argument step
In the argument step with no value selected, `modal-down`, `modal-page-down` and `modal-top` SHALL select the first value. From there, `modal-up`, `modal-page-up` and `modal-bottom` SHALL select the last value.

#### Scenario: Down selects the first value
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, `beta/bryn` is the current world, and the user opened the argument step of `world-switch`
- **WHEN** the user presses Down and Enter
- **THEN** no modal shows
- **AND** the top row shows `[alpha/aria]`

#### Scenario: Up selects the last value
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, `alpha/aria` is the current world, and the user opened the argument step of `world-switch`
- **WHEN** the user presses Up and Enter
- **THEN** no modal shows
- **AND** the top row shows `[beta/bryn]`

### Requirement: The view keeps its size while the filter changes
When the entry view opens, it SHALL take the size of the full help layout, its filter row and its detail area. That size SHALL stay inside the margin of the modal. The view SHALL keep that size while the filter, the layout, the step or the page changes. A resize SHALL compute the size again.

#### Scenario: A filter does not shrink the view
- **GIVEN** the view is open in the palette layout on a screen of 120 columns and 40 rows
- **WHEN** the user types `client-quit`
- **THEN** the frame of the modal has the same columns and rows as before

#### Scenario: The page does not shrink the view
- **GIVEN** the view is open in the help layout on a screen of 120 columns and 40 rows
- **WHEN** the user presses Enter
- **THEN** the frame of the modal has the same columns and rows as before

### Requirement: A heading is a rule across the list
A heading SHALL start with `── `, then the name of its group in the style of `modal-heading`. A space and `─` to the right padding of the list SHALL follow. The `─` cells SHALL be in the style of `modal-frame`. An empty row SHALL separate the last entry of a group from the next heading. With a filter, the list SHALL have no heading and no empty row.

#### Scenario: A heading is a rule with the name of its group
- **GIVEN** the client runs with the built-in theme on a screen of 120 columns and 200 rows
- **WHEN** the user presses F1
- **THEN** the row of the heading `History` starts with `── History ─`, and its last cell inside the padding holds `─`
- **AND** the cells of `History` have the color `#c678dd` and bold, and the `─` cells have the color `#61afef`
- **AND** the row above the heading `History` is empty

#### Scenario: A filter has no rule
- **GIVEN** the client runs on a screen of 120 columns and 40 rows
- **WHEN** the user presses F1 and types `conn`
- **THEN** no row of the list holds `──`

### Requirement: The parts of a row have their styles
In both layouts, the name of an entry SHALL be in the style of `modal-name`. The text of its argument SHALL be in the style of `modal-argument`. Its description SHALL be in the style of `modal-description`, in the row and in the detail area. A value of the argument step SHALL be in the style of `modal-name`.

#### Scenario: The columns of the help have their styles
- **GIVEN** the client runs with the built-in theme on a screen of 160 columns and 100 rows
- **WHEN** the user presses F1
- **THEN** the cells of `world-connect` in its row have the color `#abb2bf` and bold
- **AND** the cells of `[world]` in that row have the color `#5c6370`
- **AND** the cells of `connect a world` in that row have the color `#7f848e`

#### Scenario: The columns of the palette have their styles
- **GIVEN** the client runs with the built-in theme on a screen of 120 columns and 40 rows
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** the cells of `editor-send-lines` in its row have the color `#abb2bf` and bold, and none of them has the attribute `reverse`
- **AND** the cells of `send each line` in that row have the color `#7f848e`

#### Scenario: The description of the detail has its style
- **GIVEN** the client runs with the built-in theme and the built-in keys on a screen of 80 columns and 24 rows
- **WHEN** the user presses Ctrl+Shift+P and types `client-quit`
- **THEN** the cells of `leave the client` in the detail area have the color `#7f848e`

#### Scenario: A value has the style of a name
- **GIVEN** the client runs with the built-in theme, the fake worlds `alpha/aria` and `beta/bryn`, and the view is open in the palette layout
- **WHEN** the user selects the row of `world-connect` and presses Enter
- **THEN** the cells of `alpha/aria` in the list have the color `#abb2bf` and bold

### Requirement: The page of an entry shows its full help
The page SHALL show in the view, with the name of the entry as its title, and with no filter row and no detail area. Its first row SHALL hold the name and the text of the argument. The next rows SHALL hold `group` and the name of the group, then `keys` and the keys of the entry or `no key`. Then an empty row and the full description, wrapped, SHALL follow. The parts SHALL have the styles that they have in a row.

#### Scenario: The page of an entry with keys
- **GIVEN** the client runs with the built-in keys on a screen of 120 columns and 40 rows
- **AND** the view is open in the help layout
- **WHEN** the user types `client-quit` and presses Enter
- **THEN** the title of the modal is `client-quit`
- **AND** a row starts with `group` and holds `Client`, and a row starts with `keys` and holds `ctrl+c`
- **AND** the page holds the full description of `client-quit`

#### Scenario: The page of an entry with an argument and no key
- **GIVEN** the client runs with the built-in keys on a screen of 120 columns and 40 rows
- **AND** the view is open in the help layout
- **WHEN** the user types `players-refresh` and presses Enter
- **THEN** the first row of the page starts with `players-refresh [world]`
- **AND** a row starts with `keys` and holds `no key`

#### Scenario: The parts of the page have their styles
- **GIVEN** the client runs with the built-in theme and the built-in keys on a screen of 120 columns and 40 rows
- **AND** the view is open in the help layout
- **WHEN** the user types `client-quit` and presses Enter
- **THEN** the cells of `client-quit` in the first row of the page have the color `#abb2bf` and bold
- **AND** the cells of `ctrl+c` have the color `#e5c07b`
- **AND** the cells of `leave the client` have the color `#7f848e`

#### Scenario: A description longer than the detail area
- **GIVEN** the client runs on a screen of 40 columns and 40 rows, and the view is open in the help layout
- **AND** the detail area of `plan-insert` cannot hold its description
- **WHEN** the user types `plan-insert` and presses Enter
- **THEN** the page holds each word of the description of `plan-insert`

### Requirement: The labels and the hint of the page
The words `group` and `keys` SHALL be in the style of `modal-filter`, and their values SHALL start in one column. The last row of the page SHALL hold the keys of `modal-close` in the style of `modal-key`, or `no key`, then ` · back`.

#### Scenario: The labels of the page
- **GIVEN** the client runs with the built-in theme on a screen of 120 columns and 40 rows
- **AND** the view is open in the help layout
- **WHEN** the user types `client-quit` and presses Enter
- **THEN** the value `Client` of `group` and the value `ctrl+c` of `keys` start in the same column
- **AND** the cells of `group` and of `keys` have the color `#5c6370`

#### Scenario: The hint of the page
- **GIVEN** the client runs with the built-in keys on a screen of 120 columns and 40 rows
- **AND** the view is open in the help layout
- **WHEN** the user presses Enter
- **THEN** the last row inside the frame holds `esc · back`

#### Scenario: A layer changes the key of the hint
- **GIVEN** `clients/global.toml` binds `ctrl+q` to `modal-close` in `[keys.modal]`, and the view is open in the help layout
- **WHEN** the user presses Enter
- **THEN** the last row inside the frame holds `ctrl+q`

### Requirement: The page leaves to the list
On the page, `modal-close` SHALL leave the page and show the list again, with its filter and its selection. The move entries, `modal-run`, `modal-erase`, typed text and a paste SHALL change nothing on the page.

#### Scenario: Esc returns to the help
- **GIVEN** the view is open in the help layout, the filter holds `conn`, and the user opened the page of `world-connect`
- **WHEN** the user presses Esc
- **THEN** the title of the modal is `Help`
- **AND** the filter row holds `> conn`
- **AND** the row of `world-connect` is selected

#### Scenario: Enter on no match
- **GIVEN** the view is open in the help layout, and the filter holds `zzzz`
- **WHEN** the user presses Enter
- **THEN** the title of the modal is `Help`, and the list shows `no match`

#### Scenario: Keys do nothing on the page
- **GIVEN** the view is open in the help layout, the filter holds `conn`, and the user opened the page of `world-connect`
- **WHEN** the user presses Down, PageDown, End, Enter and Backspace, turns the wheel, pastes `x` and types `x`
- **THEN** the title of the modal is `world-connect`
- **AND** after Esc the filter row holds `> conn`

### Requirement: Help and commands on the page
On the page, `help-toggle` SHALL close the view, and `commands-toggle` SHALL switch the view to the palette layout with the filter of the list.

#### Scenario: F1 on the page closes the view
- **GIVEN** the view is open in the help layout, and the user opened the page of `world-connect`
- **WHEN** the user presses F1
- **THEN** no modal shows

#### Scenario: Ctrl+Shift+P on the page
- **GIVEN** the view is open in the help layout, the filter holds `conn`, and the user opened the page of `world-connect`
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** the title of the modal is `Commands`
- **AND** the filter row holds `> conn`

### Requirement: The keys of an entry show its key sequences
The keys of an entry SHALL include each key sequence that binds it, after its single keys. A sequence SHALL show its steps by their key names, joined by one space. Its word `leader` SHALL show as the first key of the panes that runs `leader-start`: a single key first, then a wheel step. IF no key runs `leader-start`, THEN the word SHALL show as `leader`.

#### Scenario: A default sequence
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses F1
- **THEN** the row of `world-next` holds `alt+right, alt+down, ctrl+g w n`

#### Scenario: A sequence follows the leader key
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o" = "leader-start"` and `"ctrl+g" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses F1
- **THEN** the row of `layout-next` holds `ctrl+o l n`

#### Scenario: A sequence with no leader key
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+g" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses F1
- **THEN** the row of `layout-next` holds `leader l n`

### Requirement: A name that is nearer to the filter ranks first
Among the entries whose name matches the filter, a name equal to the filter SHALL rank first, then each name that starts with it, then each other name. Among the other names, a word of the filter at the start of a word of the name SHALL rank before a word in its middle. The entries of which only the name with the description matches SHALL have the same order of ranks among them.

#### Scenario: A name that starts with the filter
- **GIVEN** the view is open in the palette layout
- **WHEN** the user types `sear`
- **THEN** the row of `search-open` is above the row of `history-search`

#### Scenario: An equal name
- **GIVEN** the view is open in the palette layout
- **WHEN** the user types `layout-use`
- **THEN** the first row of entries starts with `layout-use` and a space, and the row of `layout-use-world` is below it

### Requirement: The keys column of the help has a largest width
In the help layout, the keys column SHALL be as wide as the widest keys text of the rows, and at most 32 cells. A keys text wider than the column SHALL be cut to the column, with `…` as its last cell. The detail area SHALL NOT cut the keys text of the selected entry to the column. It SHALL show the text as far as its two rows hold it.

#### Scenario: A description shows beside the nine keys of a place
- **GIVEN** the client runs with the built-in keys on a screen of 120 columns and 200 rows
- **WHEN** the user presses F1
- **THEN** the row of `world-connect` holds `connect a world`

#### Scenario: A long keys text is cut
- **GIVEN** the client runs with the built-in keys on a screen of 200 columns and 200 rows
- **WHEN** the user presses F1
- **THEN** the row of `world-switch` holds `ctrl+g w 1 (1), ctrl+g w 2 (2),…`, and no `ctrl+g w 9 (9)`

#### Scenario: The detail area holds each key
- **GIVEN** the client runs with the built-in keys on a screen of 200 columns and 60 rows
- **WHEN** the user presses F1 and types `world-switch`
- **THEN** the detail area holds `ctrl+g w 9 (9)`

### Requirement: The filter shows the matches in one ranked list
IF the filter holds text, THEN each layout SHALL show one flat list of the entries that match it, with no heading. An entry SHALL match when the filter matches its name, or its name with its description after it, by the rule of the capability `text-match`. The list SHALL be in the order of the rank: the entries whose name matches, and then the others. The match SHALL ignore case, unless the filter holds an uppercase letter. Rows with the same rank SHALL keep the order of the registry.

#### Scenario: A filter in the help
- **GIVEN** the view is open in the help layout
- **WHEN** the user types `discon`
- **THEN** the first row of entries starts with `world-disconnect`
- **AND** no row of the view holds `Worlds` alone

#### Scenario: An uppercase letter makes the match read case
- **GIVEN** the view is open in the palette layout with an empty filter, and the registry holds the entry `editor-undo`
- **WHEN** the user types `UNDO`, then presses Backspace four times and types `editor-undo`
- **THEN** after `UNDO` the list shows the one row `no match`
- **AND** after `editor-undo` the first row of entries starts with `editor-undo`

#### Scenario: Two words of a name
- **GIVEN** the view is open in the palette layout
- **WHEN** the user types `wor nex`
- **THEN** the first row of entries starts with `world-next`

#### Scenario: No loose match
- **GIVEN** the view is open in the palette layout
- **WHEN** the user types `wdcnt`
- **THEN** the list shows the one row `no match`
