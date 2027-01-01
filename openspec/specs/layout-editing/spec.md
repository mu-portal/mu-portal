# layout-editing Specification

## Purpose

Defines how a player changes the layout inside the terminal client: the commands, the mouse actions and arrange mode, and when the client saves a change to the server.

## Requirements

### Requirement: The block-place command puts a block on the screen
The command `/block-place <sentence>` SHALL take one placement sentence that is not a first line. If the block is on the screen, the command SHALL move it. If not, the command SHALL add it after the last line of the plan. The screen SHALL show the result at once. A bad sentence SHALL change nothing, and SHALL show a notice with the reason.

#### Scenario: Add the notices
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/block-place output as notices right of main, 30%`
- **THEN** the screen shows a divider, and the right pane shows `[notices]`
- **AND** the plan holds `output as notices right of main, 30%` as line 5

#### Scenario: Move the tabs
- **GIVEN** the layout `default` is in use, and the current world is the fake world `alpha/aria`
- **WHEN** the user runs the command `/block-place tabs below main`
- **THEN** the row that shows `[alpha/aria]` is between the output and the editor, with a rule above it and a rule below it

#### Scenario: A bad sentence
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/block-place spawns right of main`
- **THEN** the screen shows a warning line that contains `spawns`
- **AND** the layout does not change

#### Scenario: A sentence names no stream
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/block-place output as comms showing chan-* right of main`
- **THEN** the screen shows a warning line that contains `showing`
- **AND** the layout does not change

#### Scenario: A quiet line is no placement sentence
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/block-place quiet chan-*`
- **THEN** the screen shows a warning line that contains `quiet`
- **AND** the layout does not change

### Requirement: The block commands hide and resize a block
`/block-hide <block>` SHALL take the block off the screen, and the other blocks SHALL take its room. It SHALL refuse the last editor of the layout with a notice. If the hidden editor had the input focus, the first editor of the plan SHALL get it. `/block-size <block> <size>` SHALL set the size on the line of the block, and a size of `fill` SHALL remove each size of that line.

#### Scenario: Hide the tabs
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/block-hide tabs`
- **THEN** row 1 shows the output

#### Scenario: The editor stays
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/block-hide editor`
- **THEN** the screen shows a warning line that contains `editor`
- **AND** the editor still shows

#### Scenario: Hide a second editor
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `editor as scratch right of editor` and `scratch` has the input focus
- **WHEN** the user runs the command `/block-hide scratch` and types `x`
- **THEN** one editor shows, and it holds `x`

#### Scenario: Resize the notices
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, in a terminal of 80 columns
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user runs the command `/block-size notices 50%`
- **THEN** the divider is in column 40

#### Scenario: A size of the first block
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user runs the command `/block-size main 60%`
- **THEN** the layout does not change
- **AND** the screen shows a warning line that contains `notices`

### Requirement: The plan commands show and edit the lines
`/plan-show` SHALL show each line of the plan with its number and the name of its block. `/plan-insert <number> <sentence>` SHALL put a new line at that number, and the lines from there SHALL move down. `/plan-delete <line>` SHALL remove a line. `/plan-edit <line> <sentence>` SHALL replace a line. A line SHALL be named by its number or by the name of its block. If the new plan is bad, the command SHALL change nothing, and SHALL show the reason with the number of the bad line.

#### Scenario: List the plan
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/plan-show`
- **THEN** the screen shows `1. output`, `2. tabs above main`, `3. editor below main`, `4. statusline below editor` and then `quiet = ["sent"]`

#### Scenario: The plan shows the quiet streams and the tables
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, with `quiet = ["sent"]` and `[outputs.main]` `omit = ["pages"]`
- **WHEN** the user runs the command `/plan-show`
- **THEN** the screen shows the two numbered lines, then `quiet = ["sent"]`, `[outputs.main]` and `omit = ["pages"]`

#### Scenario: Insert in the middle
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `statusline below editor`
- **WHEN** the user runs the command `/plan-insert 3 output as notices right of main`
- **THEN** the plan holds `output as notices right of main` as line 3, and `statusline below editor` as line 4
- **AND** the notices are beside the output only, and the editor takes the whole width

#### Scenario: Edit a line by its id
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **WHEN** the user runs the command `/plan-edit notices output as notices left of main, 20%`
- **THEN** the notices are left of the output
- **AND** each other line of the plan is as before

#### Scenario: Delete a line that others need
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/plan-delete 1`
- **THEN** the layout does not change
- **AND** the screen shows a warning line that contains `line 2` and `main`

### Requirement: A change keeps the other lines of the plan
A change from `/block-place`, `/block-hide`, `/block-size`, the mouse or arrange mode asks for one screen. It SHALL change only the line of its block, if that plan gives the screen. A line of a moved block SHALL go to the end of the plan if its new anchor comes later. If no such plan exists, mu SHALL write the whole plan again from the screen, and the client SHALL show a notice that the lines changed. Each of these changes SHALL keep the quiet streams and the tables.

#### Scenario: Arrange mode writes the plan again
- **GIVEN** the layout in use holds the lines `output`, `output as notices right of main`, `tabs above notices` and `editor at bottom`, and arrange mode is on
- **WHEN** the user picks `notices`, presses `-` and then Ctrl+S
- **THEN** the plan holds no `notices`, and the client shows a notice that contains `plan`

#### Scenario: A resize changes one line
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user runs the command `/block-size notices 40%`
- **THEN** line 5 of the plan is `output as notices right of main, 40%`, and lines 1 to 4 are as before

#### Scenario: A hide of an anchor writes the plan again
- **GIVEN** the layout in use holds the lines `output`, `output as notices right of main`, `tabs above notices` and `editor at bottom`
- **WHEN** the user runs the command `/block-hide notices`
- **THEN** the screen shows the tabs, the output and the editor, and no notices
- **AND** the screen shows an info line that contains `plan`

#### Scenario: A rewrite keeps the quiet line
- **GIVEN** the layout in use holds the lines `output`, `output as notices right of main`, `tabs above notices` and `editor at bottom`, with `[outputs.notices]` `show = ["notices", "pages"]` and `quiet = ["sent"]`
- **WHEN** the user runs the command `/block-hide notices`
- **THEN** the screen shows an info line that contains `plan`
- **AND** `/plan-show` shows `quiet = ["sent"]` and `[outputs.notices]`

#### Scenario: A moved block goes before the quiet line
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, with `quiet = ["sent"]`
- **WHEN** the user runs the command `/block-place editor below notices`
- **THEN** the plan holds `editor below notices` as line 3
- **AND** `/quiet-set` prints `quiet = ["sent"]`

### Requirement: A key or a click picks the block of a stack
The entry `pane-next` SHALL show the next block of the stack of `output`, and after the last block the first. It SHALL NOT change a tab. A click on the name of a block in a title row SHALL show that block. A click on the name of a tab in a title row SHALL show that tab.

#### Scenario: A click on a title
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices with main`
- **WHEN** the user clicks `notices` in the title row
- **THEN** the title row shows `main [notices]`

#### Scenario: A click on a tab
- **GIVEN** the current world is the fake world `alpha/aria`, its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi` and `[Weather] Rain`
- **WHEN** the user clicks `chan-weather` in the title row of `comms`
- **THEN** the title row shows `[comms] | all chan-public [chan-weather]`
- **AND** the pane shows `[Weather] Rain` and not `[Public] Bob: hi`

#### Scenario: pane-next leaves the tab
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices with main`, with `[outputs.main]` `show = ["main", "chan-*"]` and `group = "stream"`, and the tab `chan-public` of `main` is in front
- **WHEN** the user runs the entry `pane-next` two times
- **THEN** the title row shows `main [notices]` after the first run, and `[main] notices | all [chan-public]` after the second

### Requirement: A drag of a divider resizes two panes
A press of the left button on a divider, then a drag left or right, SHALL move the divider with the mouse. The two panes SHALL change at each report of the mouse. Neither pane SHALL get smaller than 10 columns. At the release, the size of the placed block beside the divider SHALL be a whole percent of its split. A drag that starts on a divider SHALL select no text.

#### Scenario: A drag to the left
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, in a terminal of 80 columns and 24 rows
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user presses the left button on the divider, drags to column 40 and releases
- **THEN** the divider is in column 40
- **AND** `mu layout plan-show` of the layout in use holds `output as notices right of main, 50%`

#### Scenario: A drag past the smallest pane
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, in a terminal of 80 columns
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user drags the divider to column 78 and releases
- **THEN** the pane of `notices` is 10 columns wide

### Requirement: A drag of a title row resizes two panes
A pane with a title row can be below another pane of the same split. Then a drag of its title row up or down SHALL move the border between the two. Neither pane SHALL get smaller than 2 rows. A press and a release on one name with no move between SHALL be a click.

#### Scenario: A drag down
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices below main, 50%`, in a terminal of 80 columns and 24 rows
- **WHEN** the user drags the title row of `notices` down by 4 rows and releases
- **THEN** the pane of `notices` is 4 rows smaller

### Requirement: A drag inside a pane still selects text
Outside arrange mode, a drag that starts inside a pane of `output`, below its title row, SHALL select text as before.

#### Scenario: A selection beside a divider
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and the fake world `alpha/aria` sent `Welcome, aria.`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user drags over `Welcome` in the pane of `main` and releases
- **THEN** the clipboard write holds `Welcome`
- **AND** the divider did not move

### Requirement: Arrange mode marks each block
The command `/arrange-start` and the entry `arrange-start`, with the default key Alt+L, SHALL start arrange mode. In arrange mode, each block on the screen SHALL show a mark. The last row of the screen SHALL show the keys of the mode. Typed text SHALL NOT reach the editor, and the editor SHALL keep its text. Events of the worlds SHALL still show.

#### Scenario: The letters
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the tabs show the badge `A`, the editor shows the badge `C`, and the statusline shows the badge `D`
- **AND** the output shows the large mark `B`
- **AND** the last row contains `ctrl+s` and `esc`

#### Scenario: Typing in arrange mode
- **GIVEN** the user typed `draft` and then pressed Alt+L
- **WHEN** the user presses `z`, and then Esc
- **THEN** the editor holds `draft`

### Requirement: Arrange mode moves a block with three keys
The key of a pick slot SHALL pick the block of that slot. Then the key of a second slot names the second block. The key of `arrange-above`, `arrange-below`, `arrange-left` or `arrange-right` SHALL then place the first block on that side of the second. In place of that key, the key of `arrange-stack` SHALL stack the first block with the second. The screen SHALL show the result at once. A move that the layout rules refuse SHALL change nothing, and the last row SHALL show the reason.

#### Scenario: The tabs go below the output
- **GIVEN** the layout `default` is in use, the current world is `alpha/aria`, and arrange mode is on
- **WHEN** the user presses `a`, `b` and the Down key
- **THEN** the row that shows `[alpha/aria]` is between the output and the editor

#### Scenario: A refused stack
- **GIVEN** the layout `default` is in use, and arrange mode is on
- **WHEN** the user presses `c`, `b` and `=`
- **THEN** the layout does not change
- **AND** the last row contains `editor`

### Requirement: Arrange mode adds, hides and resizes
With no block picked, the key of `arrange-add` SHALL list the blocks that are not on the screen. Each one shows the key of the next free pick slot, and that key SHALL pick the block. With a block picked, the key of `arrange-grow` SHALL make it 5 percent of its split larger. The key of `arrange-shrink` SHALL make it 5 percent smaller. The key of `arrange-hide` SHALL hide it. The key of `editor-undo` in `[keys.arrange]` SHALL undo the last change of this mode.

#### Scenario: Add the statusline
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, the layout `bare` is in use, and arrange mode is on
- **WHEN** the user presses `+`, the letter of `statusline`, `b` and the Down key
- **THEN** the bottom row above the keys of the mode is the statusline

#### Scenario: Undo
- **GIVEN** the layout `default` is in use, arrange mode is on, and the user hid the tabs with `a` and `-`
- **WHEN** the user presses Ctrl+Z
- **THEN** the tabs show again

#### Scenario: A letter bound to undo still picks
- **GIVEN** `clients/global.toml` holds `[keys]` with `a = "editor-undo"`, the layout `default` is in use, the current world is `alpha/aria`, and arrange mode is on
- **WHEN** the user presses `a`, `b` and the Down key
- **THEN** the row that shows `[alpha/aria]` is between the output and the editor

#### Scenario: Undo on another key
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"u" = "editor-undo"`, and the layout `default` is in use
- **AND** arrange mode is on, and the user hid the tabs with `a` and `-`
- **WHEN** the user presses `u`
- **THEN** the tabs show again

### Requirement: Arrange mode moves a block with a drag
In arrange mode, a drag that starts in a block, off a border that a drag can move, and ends on another block SHALL move the first block. A release in the outer third of the second block on one side SHALL place it on that side. A release in the middle SHALL stack it. During the drag, the client SHALL add the style `arrange-drop` to the part of the second block where the first block lands.

#### Scenario: A drag to the right edge
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices below main`, and arrange mode is on
- **WHEN** the user drags from the pane of `notices` to the right edge of the pane of `main` and releases
- **THEN** the pane of `notices` is right of the pane of `main`

#### Scenario: The part where the block lands
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices below main`, arrange mode is on, and `COLORTERM` is `truecolor`
- **WHEN** the user presses the left button in the pane of `notices`, and moves the mouse to the right edge of the pane of `main` with the button down
- **THEN** each cell of the right third of the pane of `main` is reversed
- **AND** no cell of the left third of the pane of `main` is reversed

### Requirement: Each finished change saves the layout
The client SHALL save the layout after each of these: a command that changed it, the release of a drag that resized a pane, and `arrange-save` in arrange mode. A command or a drag that leaves the plan as it was SHALL save nothing. If the layout on the screen is a player layout, the save SHALL replace it. If it is built in, the save SHALL write a new layout if its name is free, and SHALL set the choice in use to that layout in the settings of the surface that the client runs.

#### Scenario: A command that changes nothing
- **GIVEN** the layout `default` is in use on the device `laptop`
- **WHEN** the user runs the command `/block-place tabs above main`
- **THEN** the client asks the server for no save, and the layout in use is still `default`

#### Scenario: A drag back to its start
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%` as the player layout `mine`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user drags the divider 10 columns to the left and back to its start, and releases
- **THEN** the client asks the server for no save, and the plan holds the same five lines

#### Scenario: A save from a built-in layout
- **GIVEN** `clients/` holds no layout, and `mu client` on the device `laptop` shows the layout `default`
- **WHEN** the user runs the command `/block-hide tabs`
- **THEN** `clients/layouts/laptop.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** the layout holds `quiet = ["sent"]`
- **AND** `mu config show --surface laptop#default` holds `layout = "laptop"` with the source `clients/surfaces/<id of laptop>/<id of default>.toml`

#### Scenario: A save to a player layout
- **GIVEN** `clients/global.toml` holds `layout = "mine"`, and `clients/layouts/mine.toml` holds the lines `output` and `editor below main`
- **WHEN** the user of `mu client` on the device `laptop` runs the command `/block-place tabs at top`
- **THEN** `clients/layouts/mine.toml` holds three lines, and the last is `tabs at top`
- **AND** no file `clients/surfaces/<id of laptop>/<id of default>.toml` exists

#### Scenario: A second client gets the change
- **GIVEN** two clients show the player layout `mine`
- **WHEN** the user of the first client runs the command `/block-hide tabs`
- **THEN** the second client shows no tabs

### Requirement: A new configuration ends an edit of the layout
Arrange mode and a drag of a border SHALL end with no save when the client takes a configuration with a new revision, when a save fails, when the current world changes, and when the screen goes under 40 columns or under 8 rows. After a change of the current world, the layout from before the edit SHALL be back under that world. The client SHALL show a line that names what ended the edit, and after a small screen it SHALL show that line at the first frame that is big enough again.

#### Scenario: A new configuration ends arrange mode
- **GIVEN** the layout `mine` is in use, and arrange mode is on with a block picked
- **WHEN** the client takes a configuration with a new revision that names the layout `other`
- **THEN** arrange mode is off, and after Esc the layout `other` still holds its own lines

#### Scenario: A new configuration ends a drag
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%` as the player layout `mine`, and the user holds a drag of the divider 10 columns to the left
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the client takes a configuration with a new revision, and the user releases the mouse
- **THEN** the client asks the server for no save, and the pane of `notices` shows a line that contains `the drag ended`

#### Scenario: The same configuration keeps arrange mode
- **GIVEN** the layout `mine` is in use, and arrange mode is on
- **WHEN** the client takes a configuration with the revision that it has
- **THEN** arrange mode is still on, and no notice says that it ended

#### Scenario: A failed save ends arrange mode
- **GIVEN** the layout `mine` is in use, and arrange mode is on
- **WHEN** a save of the layout fails
- **THEN** arrange mode is off, and one notice contains `did not take the change` and `arrange mode ended`

#### Scenario: A focus move ends arrange mode
- **GIVEN** the layout `mine` is in use for both worlds, arrange mode is on, and the user hid the tabs in the mode
- **WHEN** the entry `world-next` runs
- **THEN** arrange mode is off, the layout holds the tabs again, and a notice contains `the current world changed`

#### Scenario: A focus move ends a drag
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%` as the player layout `mine`, and the user holds a drag of the divider 10 columns to the left
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user runs the command `/world-switch beta/bryn`, and then moves and releases the mouse
- **THEN** the plan holds the same five lines, the client asks the server for no save, and the pane of `notices` shows a line that contains `the drag ended`

#### Scenario: A small screen ends arrange mode
- **GIVEN** the layout `mine` is in use in a terminal of 80 columns and 24 rows, and arrange mode is on with a block picked
- **WHEN** the terminal becomes 30 columns and 24 rows, and then 80 columns and 24 rows
- **THEN** arrange mode is off, the layout `mine` holds the lines that it held before arrange mode, and a notice contains `the screen was too small`

### Requirement: A resize with no room is refused
A resize of a block SHALL be refused if no percent from 10 to 90 leaves the block and the rest of its split at the smallest size of a pane. The client SHALL say why: in the last row in arrange mode, and as a line of the notices after a drag.

#### Scenario: A larger block in a small split
- **GIVEN** a terminal of 40 columns and 24 rows, the layout `output`, `editor below main`, `output as x right of main`, `output as y below x`, `output as z1 right of y` and `output as z2 right of z1`, and arrange mode with `z1` picked
- **WHEN** the user presses `>`
- **THEN** the layout does not change, and the last row contains `no room`

#### Scenario: A border that cannot move
- **GIVEN** a terminal of 40 columns and 24 rows, and the layout `output`, `editor below main`, `output as x right of main`, `output as y below x`, `output as z1 right of y` and `output as z2 right of z1`
- **WHEN** the user drags the divider left of `z1` 3 columns to the left and releases
- **THEN** the client asks the server for no save, and the screen shows a line that contains `has no room`

### Requirement: A failed save puts the layout of the server back
If the server refuses a save or does not answer, the client SHALL show a notice with the reason. It SHALL put back the layouts that its last configuration gave, with each later save that the server took. It SHALL then ask the server for its configuration again. So the screen shows what the server holds, and the next change saves as a first change does.

#### Scenario: The server refuses
- **GIVEN** `clients/surfaces/<id of laptop>/<id of default>.toml` holds `echo = `, and `mu client` on the device `laptop` shows the layout `default`
- **WHEN** the user runs the command `/block-hide tabs`
- **THEN** the screen shows a warning line that contains `clients/surfaces/<id of laptop>/<id of default>.toml`
- **AND** the screen shows the tabs again, and `clients/layouts/laptop.toml` does not exist

#### Scenario: The last good layout comes back
- **GIVEN** the client took the layout `default`, and then a configuration whose layout it cannot read, so `default` stayed
- **WHEN** a save of `/block-hide tabs` fails
- **THEN** the layout in use is `default` with its four lines, and the notice of the bad layout shows one time

#### Scenario: A change after a failed save
- **GIVEN** the layout `default` is in use on the device `laptop`, and a save of `/block-hide tabs` failed
- **WHEN** the user runs the command `/block-hide tabs` again
- **THEN** the client asks the server to save the layout `laptop`, and to set the field `layout` of its surface to it

#### Scenario: A refusal after a save that the server took
- **GIVEN** the client shows the player layout `mine`, the server took a save that hid the tabs, and the client has no newer configuration yet
- **WHEN** the next save of the client fails
- **THEN** the layout on the screen is the one of the save that the server took, with no tabs

### Requirement: The layout commands choose and name a layout
`/layout-use <name>` SHALL set the field `layout` in the settings of its surface. `/layout-save <name>` SHALL save the layout on the screen under that name if the name is free, and SHALL set the choice in use to it. `/layout-list` SHALL show the name of each layout. The entry `layout-next` SHALL set the choice in use to the next layout in the order of the names, and after the last the first. An unknown name and the name of a built-in layout in a save SHALL give a notice and change nothing.

#### Scenario: Use a built-in layout
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client` on the device `laptop` shows the layout `bare`
- **WHEN** the user runs the command `/layout-use default`
- **THEN** the bottom row is the statusline
- **AND** `mu config show --surface laptop#default` holds `layout = "default"`

#### Scenario: Save under a name
- **GIVEN** `mu client` on the device `laptop` shows the layout `default`
- **WHEN** the user runs the command `/layout-save evening`
- **THEN** `clients/layouts/evening.toml` holds the lines of `default`

#### Scenario: A save over a built-in name
- **GIVEN** `mu client` on the device `laptop` shows the layout `default`
- **WHEN** the user runs the command `/layout-save default`
- **THEN** the screen shows a warning line that contains `default`
- **AND** no file `clients/layouts/default.toml` exists

### Requirement: The name of a layout saved from a built-in layout
If the field `layout` is the choice in use, the new layout SHALL have the base name of the surface. If an entry of `[world-layouts]` is the choice in use, the name SHALL have three parts: the base name, then `.`, then the key of the entry. Each `/` of the key SHALL become `.`. If that name is not a good name of a layout file, the client SHALL NOT save. Such a name has more than 64 characters, is the name of a built-in layout, or is `.` or `..`. It SHALL show a notice that names `/layout-save`.

#### Scenario: A save from the built-in layout of one world
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user of `mu client` on the device `laptop` runs the command `/block-hide tabs`
- **THEN** `clients/layouts/laptop.alpha.aria.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** the layout holds `quiet = ["sent"]`
- **AND** `mu config show --surface laptop#default` holds `world-layouts."alpha/aria" = "laptop.alpha.aria"` with the source `clients/surfaces/<id of laptop>/<id of default>.toml`
- **AND** it holds `layout = "default"` with the source `default`

#### Scenario: The other world keeps its layout
- **GIVEN** the client of the scenario "A save from the built-in layout of one world", after the command
- **WHEN** the user runs the entry `world-next`
- **THEN** row 1 shows the tab `[beta/bryn]`

#### Scenario: A name that is too long
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, and the device name of the client has 60 characters
- **WHEN** the user runs the command `/block-hide tabs`
- **THEN** the screen shows no tabs, and a warning line that contains `/layout-save`
- **AND** the directory `clients/layouts` holds no file

#### Scenario: A device with a built-in name
- **GIVEN** the device name of the client is `default`, and the client shows the layout `default`
- **WHEN** the user runs the command `/block-hide tabs`
- **THEN** the screen shows no tabs, and a warning line that contains `/layout-save`
- **AND** the directory `clients/layouts` holds no file

### Requirement: The layout-use-world and layout-forget commands set the layout of one world
`/layout-use-world <name>` SHALL set the entry of the current world in `[world-layouts]` of the settings of its surface, and the client SHALL draw that layout. `/layout-forget` SHALL remove that entry. `layout-forget` SHALL take no argument. With no current world, and for an unknown name, each command SHALL give a notice and change nothing. If an entry is the choice in use, `/layout-use` SHALL also show a notice that names `/layout-forget`.

#### Scenario: A layout for this world
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `mu client` on the device `laptop` shows the fake worlds `alpha/aria` and `beta/bryn` with the layout `default`, and `alpha/aria` is the current world
- **WHEN** the user runs the command `/layout-use-world bare`
- **THEN** row 1 shows no tab
- **AND** `mu config show --surface laptop#default` holds `world-layouts."alpha/aria" = "bare"` with the source `clients/surfaces/<id of laptop>/<id of default>.toml`

#### Scenario: Remove the layout of this world
- **GIVEN** the client of the scenario "A layout for this world", after the command
- **WHEN** the user runs the command `/layout-forget`
- **THEN** row 1 shows `[alpha/aria]`
- **AND** `mu config show --surface laptop#default` holds no line that starts with `world-layouts`

#### Scenario: No world in focus
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client` on the device `laptop` on a server with no world
- **WHEN** the user runs the command `/layout-use-world bare`
- **THEN** the screen shows a warning line that contains `world`
- **AND** no file `clients/surfaces/<id of laptop>/<id of default>.toml` exists

#### Scenario: An unknown layout for this world
- **GIVEN** `mu client` on the device `laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout-use-world gone`
- **THEN** the screen shows a warning line that contains `gone`
- **AND** no file `clients/surfaces/<id of laptop>/<id of default>.toml` exists

#### Scenario: The old command is unknown
- **GIVEN** `mu client` on the device `laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout-here bare`
- **THEN** the screen shows a warning line that contains `layout-here`
- **AND** no file `clients/surfaces/<id of laptop>/<id of default>.toml` exists

#### Scenario: A use behind an entry
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client` on the device `laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout-use default`
- **THEN** `mu config show --surface laptop#default` holds `layout = "default"` with the source `clients/surfaces/<id of laptop>/<id of default>.toml`
- **AND** the screen shows a warning line that contains `/layout-forget`
- **AND** row 1 shows no tab

#### Scenario: The next layout of a world entry
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, the server holds only the layout file `bare`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client` on the device `laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the entry `layout-next`
- **THEN** `mu config show --surface laptop#default` holds `world-layouts."alpha/aria" = "bare"` and `layout = "default"`

### Requirement: A drag of a rule of rows resizes two panes
WHEN the user presses the left button on a rule between two parts of a split of rows and drags up or down, the rule SHALL follow the mouse, if a drag can move it. The limits and the save SHALL be those of a drag of a title row. A drag that starts on a rule SHALL select no text. A press and a release with no move SHALL change nothing.

#### Scenario: A drag of the rule up
- **GIVEN** the layout in use holds the lines `output`, `output as notices below main, 30%`, `editor below notices` and `tabs above main`, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses the left button on the rule between `main` and `notices`, drags 4 rows up and releases
- **THEN** that rule is 4 rows higher
- **AND** `mu layout plan-show` of the layout in use holds a line `output as notices below main` with a whole percent larger than 30%

#### Scenario: A press on a rule with no move
- **GIVEN** the layout of the scenario "A drag of the rule up"
- **WHEN** the user presses and releases the left button on the rule between `main` and `notices`
- **THEN** the layout does not change, and the client asks the server for no save

#### Scenario: A rule that no drag can move
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses the left button on row 2, drags 3 rows down and releases
- **THEN** the layout does not change, and row 2 is still a rule

### Requirement: The active rule shows the accent
WHILE the mouse is over a rule that a drag can move, the client SHALL draw that rule in the style `rule-active` of the theme. WHILE a drag of a rule or of a title row goes on, the client SHALL draw the rule of that border in `rule-active`. Each other rule SHALL have the style `rule`.

#### Scenario: Hover over a divider
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor`, `output as notices right of main, 30%` and `COLORTERM` is `truecolor`, in a terminal of 80 columns and 24 rows
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user moves the mouse with no button down onto column 56 of row 10
- **THEN** the cells of column 56 between the rules are bold, with the foreground color red 97, green 175 and blue 239
- **AND** the cells of row 2 have the foreground color red 92, green 99 and blue 112

#### Scenario: The mouse moves away
- **GIVEN** the client of the scenario "Hover over a divider"
- **WHEN** the user moves the mouse onto column 10 of row 10
- **THEN** the cells of column 56 between the rules are not bold, with the foreground color red 92, green 99 and blue 112

#### Scenario: Hover over a rule that no drag can move
- **GIVEN** the layout `default` is in use, and `COLORTERM` is `truecolor`
- **WHEN** the user moves the mouse with no button down onto row 2
- **THEN** the cells of row 2 are not bold, with the foreground color red 92, green 99 and blue 112

#### Scenario: The rule of a drag
- **GIVEN** the layout of the scenario "A drag of the rule up", and `COLORTERM` is `truecolor`
- **WHEN** the user presses the left button on the rule between `main` and `notices`, and drags 2 rows up with the button down
- **THEN** the cells of that rule at its new row are bold, with the foreground color red 97, green 175 and blue 239
- **AND** the cells of the row where the rule was are not cells of a rule

### Requirement: Arrange mode has its own key context
While arrange mode is on and no box is open, each key and each wheel step SHALL go to the arrange context, and not to the keymap of the panes. While a box is open in the mode, they SHALL go to the key context of that box. A key that the context binds SHALL run its entry. A key with modifiers and no binding of its own SHALL run the binding of the same key with no modifier. Every other key SHALL do nothing. The arrange entries SHALL NOT run as commands.

#### Scenario: An entry of the panes does nothing
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, `alpha/aria` is the current world, and arrange mode is on
- **WHEN** the user presses Ctrl+N, then Esc
- **THEN** `alpha/aria` is still the current world

#### Scenario: An arrange entry is no command
- **GIVEN** the client runs with the fake world `alpha/aria`, and arrange mode is off
- **WHEN** the user types `/arrange-save` and presses Enter
- **THEN** the screen shows a warning line
- **AND** the editor holds `/arrange-save`

#### Scenario: A letter under the box picks no block
- **GIVEN** `clients/layouts/mine.toml` holds `quiet = ["sent"]` and `place` with the lines `output` and `editor below main`, the layout `mine` is in use, the client got a line of the stream `chan-public` alone, arrange mode is on, and the box `not shown` is open
- **WHEN** the user presses `a` and then Esc
- **THEN** no box shows, arrange mode is on, and no block is picked

### Requirement: The default keys of arrange mode
By default, the arrange context SHALL bind no wheel step, and only these keys to the `arrange-` entries of these names: Ctrl+S `save`, Esc `cancel`, `h` or Left `left`, `j` or Down `below`, `k` or Up `above`, `l` or Right `right`, `,` `rename`, `.` `show`, `;` `omit`, `'` `list-unshown`, `w` `save-as`, `=` `stack`, `>` `grow`, `<` `shrink`, `-` `hide`, `plus` `add`, and the other letters to `pick-`. Ctrl+Z SHALL run `editor-undo`, and Ctrl+C and Ctrl+D `client-quit`.

#### Scenario: Ctrl+C quits in arrange mode
- **GIVEN** no text waits for the server, and arrange mode is on
- **WHEN** the user presses Ctrl+C
- **THEN** the client still runs, arrange mode is still on, and a box with the title `leave the client?` shows
- **WHEN** the user presses Enter
- **THEN** the client exits with status 0

#### Scenario: Ctrl+D quits in arrange mode
- **GIVEN** no text waits for the server, and arrange mode is on
- **WHEN** the user presses Ctrl+D and then Enter
- **THEN** the client exits with status 0

#### Scenario: Another key cancels a quit in arrange mode
- **GIVEN** no text waits for the server, arrange mode is on, and the user pressed Ctrl+C
- **WHEN** the user presses Tab, Ctrl+Z and Ctrl+C
- **THEN** the client still runs, and the box with the title `leave the client?` still shows
- **WHEN** the user presses Esc
- **THEN** no box shows, the client still runs, and arrange mode is still on

#### Scenario: The wheel does nothing in arrange mode
- **GIVEN** the layout `default` is in use, the output scrolled back, and arrange mode is on
- **WHEN** the user turns the wheel down one step
- **THEN** the output shows the same rows

#### Scenario: The key j places below
- **GIVEN** the layout `default` is in use, the current world is `alpha/aria`, and arrange mode is on
- **WHEN** the user presses `a`, `b` and `j`
- **THEN** the row that shows `[alpha/aria]` is between the output and the editor

#### Scenario: An arrow key still moves
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `c` and the Left key
- **THEN** the layout on the screen holds a line that starts with `output as notices left of main`

#### Scenario: The letter w
- **GIVEN** arrange mode is on with no block picked
- **WHEN** the user presses `w`
- **THEN** the text line of `arrange-save-as` opens

#### Scenario: The semicolon opens the omit line
- **GIVEN** the layout `default` is in use, arrange mode is on, and `main` is picked
- **WHEN** the user presses `;`
- **THEN** the last row starts with ` OMIT main`

### Requirement: The marks and the last row show the keys of the arrange keymap
The mark of the block in slot N, in the order of the screen, SHALL be the first key bound to `arrange-pick-N`. The mark SHALL be the key name in uppercase, such as `A` or `F2`. A block whose slot has no key and no wheel step SHALL show no mark. The last row SHALL name each key of the mode by its key name, and the key `plus` as `+`.

#### Scenario: A rebound pick key moves the mark
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"f2" = "arrange-pick-1"` and `"a" = "none"`, and the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the tabs show the badge `F2`

#### Scenario: The last row follows a rebind
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"s" = "arrange-save"` and `"ctrl+s" = "none"`, and the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the last row contains `s save`
- **AND** the last row does not contain `ctrl+s`

#### Scenario: The plus key
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the last row contains `+ add`, and it does not contain `plus`

### Requirement: The output-set command changes the table of an output
`/output-set <block> show <patterns>`, `omit <patterns>` and `worlds <value>` SHALL change one field of the table of `<block>`, show the result at once and save it as `/block-place` does. `/output-set <block>` SHALL print the table. `show` with no pattern SHALL give the default, and `omit` with none SHALL empty the list. A change that the layout rules refuse, or a name with no output on the screen and no table, SHALL change nothing and give a warning.

#### Scenario: Name the streams of a new pane
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/block-place output as comms right of main` and `/output-set comms show chan-*, pages`
- **THEN** `/output-set comms` shows `show = ["chan-*", "pages"]`
- **AND** the layout of the surface holds that table

#### Scenario: Back to the default
- **GIVEN** the table `comms` has `show = ["chan-*"]` and `omit = ["chan-ooc"]`, and `comms` is on the screen
- **WHEN** the user runs `/output-set comms show` and `/output-set comms omit`
- **THEN** the layout holds no table `comms`

#### Scenario: An id with no output
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/output-set comm show chan-*`
- **THEN** the screen shows a warning line that contains `comm`
- **AND** the layout does not change

#### Scenario: A mistyped id from the command line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and a server serves that directory
- **WHEN** the user runs `mu layout output-set mine comm --show 'chan-*'`
- **THEN** the exit status is 1, and stderr contains `comm`
- **AND** the file holds no table

#### Scenario: A refused change
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/output-set main omit notices`
- **THEN** the screen shows a warning line that contains `notices`
- **AND** the layout does not change

#### Scenario: A bad pattern
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/output-set main omit !pages`
- **THEN** the screen shows a warning line that contains `!pages`
- **AND** the layout does not change

#### Scenario: A list of worlds for main
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/output-set main worlds all`
- **THEN** the screen shows a warning line that contains `worlds`
- **AND** the layout does not change

#### Scenario: A bad world pattern
- **GIVEN** the layout `default` is in use, and `comms` is on the screen
- **WHEN** the user runs `/output-set comms worlds alpha`
- **THEN** the screen shows a warning line that contains `alpha`
- **AND** the layout does not change

### Requirement: The quiet-set command changes the quiet streams
`/quiet-set <patterns>` SHALL set the quiet streams of the layout on the screen and save them as `/block-place` does. `/quiet-set` SHALL print them, and `/quiet-set -` SHALL empty the list.

#### Scenario: Set the quiet streams
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/quiet-set sent chan-*`
- **THEN** `/quiet-set` prints `quiet = ["sent", "chan-*"]`

#### Scenario: No quiet stream
- **GIVEN** the layout `default` is in use, and the current world is the fake world `alpha/aria`
- **WHEN** the user runs `/quiet-set -`, types `hello` and presses Enter
- **THEN** the pane of `main` shows one warning line that contains `sent` and `alpha/aria`

### Requirement: A change of an older layout is not saved
IF the server holds another version of a player layout than the one that a save started from, THEN the client SHALL show the warning `the layout <name> changed on the server first, so this change is not saved`. The screen SHALL then show the layout of the server. The client SHALL NOT make the change again by itself.

#### Scenario: A hand edit came first
- **GIVEN** `mu client` on the device `laptop` shows the player layout `mine` with the lines `output`, `tabs above main` and `editor below main`, and then the user writes only `output` and `editor below main` to the file and runs no reload
- **WHEN** the user of the client runs the command `/block-place output as side right of main`
- **THEN** the screen shows a warning that contains `the layout mine changed on the server first`
- **AND** the screen shows no tabs and no pane `side`, and the file holds the two lines of the user

#### Scenario: The change again
- **GIVEN** the client of the scenario "A hand edit came first", after the screen shows no tabs
- **WHEN** the user runs the same command again
- **THEN** the file holds the two lines of the user and the line `output as side right of main`

#### Scenario: The layout is gone
- **GIVEN** `mu client` on the device `laptop` shows the player layout `mine`, and then the user deletes its file and runs no reload
- **WHEN** the user of the client runs the command `/block-hide tabs`
- **THEN** the screen shows a warning that contains `mine`, and the layout `default`
- **AND** the file does not exist

### Requirement: A new layout with a taken name waits for a confirmation
IF a save makes a new layout, and a layout with that name exists on the server, THEN the server SHALL keep that layout and the choice of the surface. The client SHALL put its layouts back, and SHALL show the warning `a layout named <name> exists. Do the same again to replace it, or use /layout-save <name>`. This SHALL hold for a change of a built-in layout, and for `/layout-save` with a name that is not the one of the layout on the screen.

#### Scenario: A change of a built-in layout
- **GIVEN** `clients/layouts/laptop.toml` holds the lines `output` and `editor below main`, and `mu client` on the device `laptop` shows the layout `default`
- **WHEN** the user runs the command `/block-hide tabs`
- **THEN** the screen shows the tabs, and a warning that contains `a layout named laptop exists`
- **AND** `clients/layouts/laptop.toml` still holds its two lines, and no file `clients/surfaces/<id of laptop>/<id of default>.toml` exists

#### Scenario: A save under a taken name
- **GIVEN** the server has the layout file `evening`, and the client shows the layout `default`
- **WHEN** the user runs the command `/layout-save evening`
- **THEN** a warning contains `a layout named evening exists`, and the file is as before
- **AND** the layout of the screen is still `default`

#### Scenario: A save under the name on the screen
- **GIVEN** the client shows the player layout `evening`
- **WHEN** the user runs the command `/layout-save evening`
- **THEN** the server takes the save, and no warning comes

#### Scenario: The end of arrange mode
- **GIVEN** the server has the layout file `laptop`, the client of the device `laptop` shows `default`, and arrange mode is on with a moved block
- **WHEN** the user presses Ctrl+S
- **THEN** arrange mode is off, the layout `default` holds its own lines, and the warning names `laptop`

### Requirement: The same save again replaces the layout
WHEN the next save after that warning has the same name, the same content and the same choice, the client SHALL replace the layout that exists. IF another save or another choice of a layout comes between the two, THEN the next save SHALL wait for a confirmation again. IF the layout that exists changed after the warning, THEN the server SHALL keep it, and the warning SHALL come again.

#### Scenario: The same change again
- **GIVEN** the client warned that the layout `laptop` exists, after the command `/block-hide tabs` on the layout `default`
- **WHEN** the user runs the command `/block-hide tabs` again
- **THEN** `clients/layouts/laptop.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** `mu config show --surface laptop#default` holds `layout = "laptop"`

#### Scenario: The same name with another content
- **GIVEN** the client warned that the layout `laptop` exists, after the command `/block-hide tabs` on the layout `default`
- **WHEN** the user runs the command `/block-hide statusline`
- **THEN** the layout `laptop` is as before, and the warning comes again

#### Scenario: A choice in between
- **GIVEN** the client warned that the layout `laptop` exists, after the command `/block-hide tabs` on the layout `default`
- **WHEN** the user runs the command `/layout-use default` and then the command `/block-hide tabs` again
- **THEN** the layout `laptop` is as before, and the warning comes again

#### Scenario: The layout changed after the warning
- **GIVEN** the client warned that the layout `laptop` exists, and then another device saved another content of `laptop`
- **WHEN** the user makes the same change again
- **THEN** the layout `laptop` has the content of the other device, and the warning comes again
- **AND** the same change a third time replaces it

### Requirement: A choice that fails changes nothing on the screen
IF the server does not take a choice of a layout, THEN the client SHALL show a warning with the reason and SHALL ask the server for its configuration again. It SHALL leave the layout on the screen, and SHALL still send each save and each choice that waits.

#### Scenario: A refused choice with a save behind it
- **GIVEN** the client shows the player layout `mine`, the command `/layout-use evenig` runs, and a save of `mine` waits
- **WHEN** the server refuses the choice
- **THEN** a warning holds the reason, and the layout on the screen holds the change that waits
- **AND** the client sends the save

### Requirement: The saves of one client go in their order
The client SHALL send its saves and its choices of a layout to the server one after the other, in the order in which the user made them. Each save of a player layout SHALL name the version that the last save of that layout gave. IF the server does not take a save, THEN the client SHALL drop each save that waits, and SHALL still send each choice that waits. One warning SHALL come for the save and the dropped ones.

#### Scenario: Two quick changes
- **GIVEN** the client shows the player layout `mine`
- **WHEN** the user runs two commands that change `mine` before the server answers the first save
- **THEN** the client sends the second save after that answer, with the version of that answer
- **AND** `clients/layouts/mine.toml` holds both changes

#### Scenario: Two quick changes of a built-in layout
- **GIVEN** the client of the device `laptop` shows the layout `default`, and no layout `laptop` exists
- **WHEN** the user runs two commands that change the layout before the server answers the first save
- **THEN** the first save names no version, and the second one names the version of the first answer
- **AND** no warning comes

#### Scenario: A choice after a change
- **GIVEN** the client shows the player layout `mine`
- **WHEN** the user changes the layout and runs `/layout-use default` before the server answers the save
- **THEN** the client sends the choice after that answer

#### Scenario: A refusal with a save and a choice behind it
- **GIVEN** a save runs, and one more save and one choice of the layout `bare` wait
- **WHEN** the server does not take the save that runs
- **THEN** the client sends the choice and does not send the save that waited
- **AND** one warning comes

#### Scenario: A change in another world
- **GIVEN** `alpha/aria` and `beta/bryn` each have an entry that names the layout `mine`
- **WHEN** the user changes the layout in `alpha/aria`, makes `beta/bryn` the current world and changes the layout there before the server answers
- **THEN** the second save holds both changes

### Requirement: The output-set command takes a list of worlds
The value of `/output-set <block> worlds` SHALL be a list of patterns, split by spaces or commas, `all` for the list `["*"]`, or `current`, which removes the field. With no value, the command SHALL change nothing and give a warning that names `worlds`.

#### Scenario: A list of worlds
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/block-place output as comms right of main` and `/output-set comms worlds alpha/*, beta/bryn`
- **THEN** `/output-set comms` shows `worlds = ["alpha/*", "beta/bryn"]`
- **AND** the layout of the surface holds that table

#### Scenario: Every world by a word
- **GIVEN** the layout `default` is in use, and `comms` is on the screen
- **WHEN** the user runs `/output-set comms worlds all`
- **THEN** `/output-set comms` shows `worlds = ["*"]`

#### Scenario: Back to the current world
- **GIVEN** the table `comms` has `show = ["chan-*"]` and `worlds = ["*"]`, and `comms` is on the screen
- **WHEN** the user runs `/output-set comms worlds current`
- **THEN** `/output-set comms` shows `show = ["chan-*"]` and no `worlds`

#### Scenario: Worlds with no value
- **GIVEN** the layout `default` is in use, and `comms` is on the screen
- **WHEN** the user runs `/output-set comms worlds`
- **THEN** the screen shows a warning line that contains `worlds`
- **AND** the layout does not change

### Requirement: The output-set command sets the group
`/output-set <block> group <value>` SHALL change the field `group` of the table of `<block>`, show the result at once and save it as `/block-place` does. The value SHALL be `stream`, `player` or `none`, and `none` SHALL remove the field. IF the value is missing or another text, THEN the command SHALL change nothing and give a warning that contains `group`.

#### Scenario: Set and remove a group
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/output-set main group player`, and then `/output-set main`
- **THEN** the screen shows `group = "player"`, and the title row of `main` shows `[main] | [all]`
- **AND** after `/output-set main group none`, the layout holds no table `main`

#### Scenario: A bad group
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/output-set main group world` or `/output-set main group`
- **THEN** the screen shows a warning line that contains `group`
- **AND** the layout does not change

### Requirement: The entry pane-tab-next shows the next tab
WHEN the user runs `pane-tab-next` with no name, the client SHALL show the next tab of the pane that has the scroll keys, if its block in front has a `group`. In each other case it SHALL take the first pane whose block in front has a `group`, in the order of the lines of the plan. After the last tab SHALL come the tab `all`. WHILE no pane of the layout in use has a block in front with a `group`, the entry SHALL change nothing and give a warning that contains `no tabs`.

#### Scenario: Step through the tabs
- **GIVEN** the current world is the fake world `alpha/aria`, its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi` and `[Weather] Rain`
- **WHEN** the user runs `/pane-tab-next` three times
- **THEN** the title row of `comms` shows `[comms] | all [chan-public] chan-weather`, then `[comms] | all chan-public [chan-weather]`, then `[comms] | [all] chan-public chan-weather`

#### Scenario: Two panes with a group
- **GIVEN** the current world is the fake world `alpha/aria`, and its layout holds the lines `output`, `editor below main`, `output as comms right of main` and `output as pages below comms`, with `[outputs.comms]` `show = ["chan-*"]` and `group = "stream"`, and `[outputs.pages]` `show = ["pages"]` and `group = "player"`, and the game sent `[Public] Bob: hi` and `Bob pages: hi`
- **WHEN** the user runs `/pane-tab-next`
- **THEN** the title row of `comms` shows `[comms] | all [chan-public]`, and the title row of `pages` shows `[pages] | [all] Bob`

#### Scenario: No pane with a group
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/pane-tab-next`
- **THEN** the screen shows a warning line that contains `no tabs`

#### Scenario: The pane with the scroll keys
- **GIVEN** the current world is the fake world `alpha/aria` with the layout "chat and dm": the lines `output`, `editor below main`, `output as chat right of main` and `output as dm below chat`, with `[outputs.chat]` `show = ["chan-*"]` and `group = "stream"`, and `[outputs.dm]` `show = ["pages"]` and `group = "player"`, and the game sent `[Public] Bob: hi`, `[Weather] Rain`, `Bob pages: hi` and `Carol pages: yo`
- **WHEN** the user presses Alt+S two times and runs `/pane-tab-next`
- **THEN** the title row of `dm` shows `[dm] | all [Bob] Carol`, and the title row of `chat` shows `[chat] | [all] chan-public chan-weather`

#### Scenario: The pane with the scroll keys has no tabs
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys", and `main` has the scroll keys
- **WHEN** the user runs `/pane-tab-next`
- **THEN** the title row of `chat` shows `[chat] | all [chan-public] chan-weather`, and the title row of `dm` shows `[dm] | [all] Bob Carol`

### Requirement: The default marks skip the movement letters
By default, the arrange context SHALL bind the 21 letters from `a` to `z` without `h`, `j`, `k`, `l` and `w`, in the order of the alphabet, to `arrange-pick-1` to `arrange-pick-21`. The entries `arrange-pick-22` to `arrange-pick-26` SHALL have no default key.

#### Scenario: A movement letter is no mark
- **GIVEN** the layout `default` is in use, and arrange mode is on
- **WHEN** the user presses `h`
- **THEN** no block is picked, and the last row starts with ` ARRANGE`

#### Scenario: The mark of the eighth block
- **GIVEN** the layout in use holds the lines `output`, `output as b right of main`, `output as c right of b`, `output as d right of c`, `output as e right of d`, `output as f right of e`, `output as g right of f` and `editor at bottom`
- **WHEN** the user presses Alt+L, and then `i`
- **THEN** the editor shows the badge `I`
- **AND** the last row starts with ` I editor`

#### Scenario: The two sides of w
- **GIVEN** a client with the built-in keys
- **WHEN** a reader takes the keys of `arrange-pick-18` and `arrange-pick-19`
- **THEN** they are `v` and `x`

### Requirement: A wheel step names a mark or a part that has no key
IF `arrange-pick-N` has no key and has a wheel step, THEN the mark of slot N SHALL be the name of its first wheel step in uppercase. IF an entry of a part of the last row has no key and has a wheel step, THEN the part SHALL show the name of that step. A part whose entries have neither SHALL be left out.

#### Scenario: A pick slot bound to a wheel step
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"wheel-up" = "arrange-pick-1"` and `"a" = "none"`, and the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the tabs show the badge `WHEEL-UP`
- **AND** the last row does not contain `no key`

#### Scenario: A part bound to a wheel step
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"wheel-down" = "arrange-save"` and `"ctrl+s" = "none"`, and the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the last row contains `wheel-down save`

### Requirement: The last row names a pick slot with no key
IF a block of the screen has a pick slot with no key and no wheel step, THEN the last row with no pick SHALL hold the part `arrange-pick-N no key` for the lowest such slot, after the part `mark pick`. The pane of that block SHALL still show its frame, and a click SHALL still pick the block.

#### Scenario: A slot with no key
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"b" = "none"`, and the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the output shows its frame, and no mark
- **AND** the last row contains `arrange-pick-2 no key`
- **WHEN** the user clicks in the pane of the output
- **THEN** the last row starts with ` main`, and it contains `esc drop`

### Requirement: A movement key moves a picked block past its neighbor
WHEN one block of the screen is picked, no second block is named, and the user presses the key of `arrange-left`, `arrange-below`, `arrange-above` or `arrange-right`, the client SHALL place the pick on that side of its neighbor on that side. The neighbor SHALL be the pane that touches the pane of the pick on that side along the most cells, or of two such panes the one with the lower pick slot. IF that side has no neighbor, THEN the layout SHALL stay, and the last row SHALL show the reason.

#### Scenario: Past the neighbor on the left
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `c` and `h`
- **THEN** the layout on the screen holds a line that starts with `output as notices left of main`
- **AND** no block is picked

#### Scenario: The neighbor with the longer edge
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `a` and `j`
- **THEN** the layout on the screen holds the line `tabs below main`

#### Scenario: Two neighbors with the same edge
- **GIVEN** the layout in use holds the lines `output`, `output as side right of main` and `editor at bottom`, in a terminal of 81 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `c` and `k`
- **THEN** the layout on the screen holds the line `editor above main`

#### Scenario: No neighbor on that side
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `c` and `l`
- **THEN** the layout does not change
- **AND** the last row contains `notices`

### Requirement: A new block needs a second block
IF the pick is a new block and no second block is named, THEN the key of `arrange-left`, `arrange-below`, `arrange-above` or `arrange-right` SHALL change nothing, and the last row SHALL show the reason.

#### Scenario: A new block has no neighbor
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, the layout `bare` is in use, and arrange mode is on
- **WHEN** the user presses `+`, the mark of `statusline` and `j`
- **THEN** the layout does not change
- **AND** the last row contains `statusline`

### Requirement: Arrange mode frames each pane
WHILE arrange mode is on, the client SHALL draw a frame over the outer cells of each pane that has at least 3 rows and 5 columns below its title row. A pane with less room SHALL show no frame. The frame SHALL have the style of the part of the pane. It SHALL be heavy for the pane of the picked block, double for the pane of the second block, and light for each other pane. No pane SHALL move or change its size.

#### Scenario: The frame of the output
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses Alt+L
- **THEN** row 3 holds `┌` in column 1 and `┐` in column 80, and row 19 holds `└` in column 1 and `┘` in column 80
- **AND** row 1 and row 21 hold no character of a frame
- **AND** row 2 and row 20 are still rules

#### Scenario: The frame of the picked pane
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `b`
- **THEN** row 3 holds `┏` in column 1, and row 19 holds `┛` in column 80

#### Scenario: The frame of the second block
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `a` and `b`
- **THEN** row 3 holds the title rows of `main` and of `notices`, and no character of a frame
- **AND** row 4 holds `╔` in column 1 and `╗` in column 55
- **AND** row 4 holds `┌` in column 57

#### Scenario: The frame below a title row
- **GIVEN** the layout in use holds the lines `output`, `output as notices with main` and `editor below main`, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses Alt+L
- **THEN** row 1 holds the names of the stack, and no character of a frame
- **AND** row 2 holds `┌` in column 1

#### Scenario: A pane of three rows has a frame
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 10 rows
- **WHEN** the user presses Alt+L
- **THEN** row 3 holds `┌` in column 1, and row 5 holds `└` in column 1

#### Scenario: A pane of two rows has no frame
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 9 rows
- **WHEN** the user presses Alt+L
- **THEN** no row holds a character of a frame
- **AND** row 3 holds ` B ` in the columns 39 to 41

#### Scenario: The frame goes away
- **GIVEN** the layout `default` is in use, and arrange mode is on
- **WHEN** the user presses Esc
- **THEN** no row holds a character of a frame

### Requirement: Arrange mode dims the text of the panes
WHILE arrange mode is on, the client SHALL add the style `arrange-content` to each cell of text of each pane. The cells of a frame, of a mark and of a touch point SHALL NOT have that style.

#### Scenario: A line of a world
- **GIVEN** the layout `default` is in use, and the fake world `alpha/aria` sent the lines `one`, `Welcome, aria.` and `three`, and `COLORTERM` is `truecolor`
- **WHEN** the user presses Alt+L
- **THEN** the cells of `aria` in the second line are dim
- **AND** the cell of column 1 in row 3, which holds `┌`, is not dim
- **WHEN** the user presses Esc
- **THEN** the cells of `aria` are not dim

### Requirement: The mark of a pane shows in its center
In arrange mode, each pane SHALL show the mark of its block in front in the center of its area below a title row. IF the pane has a frame, at least 6 rows, 8 columns for each character of the mark and 4 more, and a mark of printable ASCII characters only, THEN the mark SHALL be large: each character 8 columns wide and 4 rows high. Else it SHALL be a badge: the mark with one cell on each side, in one row. An odd free cell SHALL go to the right or below. Widths SHALL count display columns.

#### Scenario: A badge in a pane of one row
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows, and `COLORTERM` is `truecolor`
- **WHEN** the user presses Alt+L
- **THEN** row 1 holds ` A ` in the columns 39 to 41
- **AND** those three cells are bold and reversed, with the foreground color red 97, green 175 and blue 239
- **AND** the cells of column 38 and of column 42 in row 1 are not reversed

#### Scenario: A large mark
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows, and `COLORTERM` is `truecolor`
- **WHEN** the user presses Alt+L
- **THEN** the cells of the rows 9 to 12 in the columns 37 to 44 hold only spaces and the characters `▀`, `▄` and `█`, and at least one of the three
- **AND** each of those cells has the foreground color red 229, green 192 and blue 123
- **AND** no other cell inside the frame of the output holds one of the three characters

#### Scenario: A large mark in six rows
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 13 rows
- **WHEN** the user presses Alt+L
- **THEN** the cells of the rows 4 to 7 in the columns 37 to 44 hold only spaces and the characters `▀`, `▄` and `█`, and at least one of the three

#### Scenario: A badge one row short
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 12 rows
- **WHEN** the user presses Alt+L
- **THEN** row 3 holds `┌` in column 1, and row 5 holds ` B ` in the columns 39 to 41
- **AND** no cell of the screen holds `▀`, `▄` or `█`

#### Scenario: A large mark in twelve columns
- **GIVEN** the layout in use holds the lines `output`, `output as side right of main, 12` and `editor at bottom`, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses Alt+L
- **THEN** one cell or more of the pane of `side` holds `▀`, `▄` or `█`

#### Scenario: A badge one column short
- **GIVEN** the layout in use holds the lines `output`, `output as side right of main, 11` and `editor at bottom`, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses Alt+L
- **THEN** the pane of `side` shows a frame and the badge `B`
- **AND** no cell of the pane of `side` holds `▀`, `▄` or `█`

#### Scenario: A badge in a small frame
- **GIVEN** the layout in use holds the lines `output`, `output as b right of main`, `output as c below b`, `output as d below c`, `output as e below d`, `output as f below e` and `editor at bottom`
- **WHEN** the user presses Alt+L
- **THEN** the pane of `b` shows a frame and the badge `B`
- **AND** no cell of the pane of `b` holds `▀`, `▄` or `█`

#### Scenario: A mark of two characters
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"f2" = "arrange-pick-2"` and `"b" = "none"`, and the layout `default` is in use, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses Alt+L
- **THEN** the cells of the rows 9 to 12 hold a block character in the columns 33 to 40, and one in the columns 41 to 48
- **AND** no cell of those rows outside the columns 33 to 48 holds `▀`, `▄` or `█`

#### Scenario: A mark that is not ASCII
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"é" = "arrange-pick-2"` and `"b" = "none"`, and the layout `default` is in use, in a terminal of 80 columns and 24 rows, and `COLORTERM` is `truecolor`
- **WHEN** the user presses Alt+L
- **THEN** row 11 holds ` É ` in the columns 39 to 41, and those three cells are reversed
- **AND** the cell of column 42 in row 11 is not reversed

#### Scenario: The badge of the picked block
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `a`
- **THEN** row 1 holds `┃A┃` in the columns 39 to 41
- **WHEN** the user presses `c`
- **THEN** row 21 holds `║C║` in the columns 39 to 41

### Requirement: A stack shows the mark of each block in its title row
WHILE arrange mode is on, the title row of a stack SHALL show the mark of each block before the name of that block, with one cell between them. The large mark or the badge of the pane SHALL be the mark of the block in front.

#### Scenario: Two blocks of a stack
- **GIVEN** the layout in use holds the lines `output`, `output as notices with main` and `editor below main`, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses Alt+L
- **THEN** row 1 contains `A [main]` and `B notices`
- **AND** the pane of the stack shows the large mark `A`, and no other large mark

#### Scenario: Marks of more than one character
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"f2" = "arrange-pick-1"`, `"ctrl+a" = "arrange-pick-2"`, `"a" = "none"` and `"b" = "none"`
- **AND** the layout in use holds the lines `output`, `output as notices with main` and `editor below main`, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses Alt+L
- **THEN** row 1 contains `F2 [main]` and `CTRL+A notices`

### Requirement: Each pane of arrange mode has a color
In arrange mode, each pane SHALL have one of the parts `arrange-pane-1` to `arrange-pane-6`. The client SHALL count the panes in the order of the pick slots of their first blocks, and a pane SHALL take the part of its turn: 1 to 6, then 1 again. IF a pane that touches it and comes before it has that part, THEN it SHALL take the next part in turn that no such pane has, and with none free it SHALL keep the part of its turn. Two panes with at most one cell between them in a row or a column touch.

#### Scenario: Five panes
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and `COLORTERM` is `truecolor`
- **WHEN** the user presses Alt+L
- **THEN** the badge of the tabs has the foreground color red 97, green 175 and blue 239
- **AND** the frame of `main` has the foreground color red 229, green 192 and blue 123
- **AND** the frame of `notices` has the foreground color red 198, green 120 and blue 221
- **AND** the badge of the editor has the foreground color red 152, green 195 and blue 121
- **AND** the badge of the statusline has the foreground color red 86, green 182 and blue 194

#### Scenario: The seventh pane touches the first
- **GIVEN** the layout in use holds the lines `output`, `output as b right of main`, `output as c below b`, `output as d below c`, `output as e below d`, `output as f below e` and `editor at bottom`, and `COLORTERM` is `truecolor`
- **WHEN** the user presses Alt+L
- **THEN** the frame of `main` has the foreground color red 97, green 175 and blue 239
- **AND** the badge of the editor has the foreground color red 229, green 192 and blue 123

#### Scenario: The seventh pane touches each color
- **GIVEN** the layout in use holds the lines `output`, `output as b right of main`, `output as c right of b`, `output as d right of c`, `output as e right of d`, `output as f right of e` and `editor at bottom`, and `COLORTERM` is `truecolor`
- **WHEN** the user presses Alt+L
- **THEN** the badge of the editor has the foreground color red 97, green 175 and blue 239
- **AND** the frame of `f` has the foreground color red 224, green 108 and blue 117

### Requirement: A click in arrange mode picks a block
WHEN the user presses and releases the left button in one pane in arrange mode, off a touch point, the client SHALL pick the block in front of that pane. A click on the mark or the name of a block in a title row SHALL pick that block. IF a block is picked and the click is in its pane, THEN the pick SHALL end. IF a block is picked and the click is in another pane, THEN the block of that pane SHALL be the pick, and the client SHALL name no second block.

#### Scenario: A click picks
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user clicks in the pane of `notices`
- **THEN** the last row starts with ` C notices`
- **AND** the frame of `notices` is heavy

#### Scenario: A click on the picked pane
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, arrange mode is on, and the user clicked in the pane of `notices`
- **WHEN** the user clicks in the pane of `notices` again, off its touch points
- **THEN** no block is picked, and arrange mode is still on

#### Scenario: A click on another pane
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, arrange mode is on, and the user pressed `c`
- **WHEN** the user clicks in the pane of `main`, off its touch points
- **THEN** the last row starts with ` B main`
- **AND** the frame of `notices` is light

#### Scenario: A click on a name of a stack
- **GIVEN** the layout in use holds the lines `output`, `output as notices with main` and `editor below main`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user clicks on `notices` in row 1
- **THEN** the last row starts with ` B notices`

#### Scenario: A click on a name below a rule
- **GIVEN** the layout in use holds the lines `output`, `output as low below main`, `output as notices with low` and `editor at bottom`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses and releases the left button on `notices` in the title row of the lower pane, with no move
- **THEN** the last row starts with ` C notices`
- **AND** no pane changes its size

### Requirement: A picked block shows arrows on each pane
WHILE a block is picked, the client SHALL show arrows with no move of the mouse. A pane with a frame SHALL show `▲`, `▼`, `◀` and `▶` in the middle of the top, the bottom, the left and the right side of its frame. A pane with no frame and at least 18 columns SHALL show them in its first row: `◀` in its cell 2, `▲` in its cell 5, `▼` in the fifth cell from its end, and `▶` in the second cell from its end. The pane of the pick SHALL show an arrow only on a side with a neighbor.

#### Scenario: No arrow before a pick
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses Alt+L
- **THEN** no cell of the screen above the last row holds `▲`, `▼`, `◀`, `▶` or `◆`

#### Scenario: The arrows of a pane with a frame
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `c`
- **THEN** row 4 holds `▲` in column 28, row 19 holds `▼` in column 28, and row 11 holds `◀` in column 1 and `▶` in column 55

#### Scenario: The arrows of a pane of one row
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `c`
- **THEN** row 1 holds `◀` in column 2, `▲` in column 5, `▼` in column 76 and `▶` in column 79

#### Scenario: The arrows of the picked pane
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `c`
- **THEN** row 11 holds `◀` in column 57, row 4 holds `▲` in column 68, and row 19 holds `▼` in column 68
- **AND** row 11 holds `┃` in column 80

### Requirement: A picked block shows a stack point on each other pane
WHILE a block is picked, each pane but the pane of the pick SHALL show the stack point `◆` two cells after the last cell of its mark, in the last row of the mark. IF that cell is on the frame, outside the pane or on an arrow, THEN the pane SHALL show no stack point.

#### Scenario: The stack points
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `c`
- **THEN** row 13 holds `◆` in column 33, and row 1 holds `◆` in column 43
- **AND** no cell of the pane of `notices` holds `◆`

#### Scenario: A pane with no room for the point
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"ctrl+b" = "arrange-pick-2"` and `"b" = "none"`
- **AND** the layout in use holds the lines `output`, `output as side right of main, 10` and `editor at bottom`, and arrange mode is on
- **WHEN** the user presses `a`
- **THEN** the pane of `side` shows the badge `CTRL+B`, and no cell of it holds `◆`

### Requirement: A click on a touch point moves the picked block
WHEN the user clicks an arrow or a stack point, or a cell beside it in its row inside its pane and beside no other point, the client SHALL change the layout. An arrow of the pane of the pick SHALL move the pick past its neighbor on that side. An arrow of another pane SHALL place the pick on that side of the block in front of that pane. A stack point SHALL stack the pick with that block. IF the layout rules refuse the change, THEN the layout SHALL stay, and the last row SHALL show the reason.

#### Scenario: An arrow of another pane
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user clicks in the pane of the tabs, and then clicks the `▼` of the pane of `main`
- **THEN** the layout on the screen holds the line `tabs below main`
- **AND** no block is picked

#### Scenario: A click on an arrow of the picked pane
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user clicks in the pane of `notices`, and then clicks the `◀` of the pane of `notices`
- **THEN** the layout on the screen holds a line that starts with `output as notices left of main`

#### Scenario: A stack point
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices below main`, and arrange mode is on
- **WHEN** the user clicks in the pane of `notices`, and then clicks the `◆` of the pane of `main`
- **THEN** the layout on the screen holds the line `output as notices with main`

#### Scenario: The cell beside a point
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, arrange mode is on, and the user pressed `a`
- **WHEN** the user clicks column 29 of row 19
- **THEN** the layout on the screen holds the line `tabs below main`

#### Scenario: A cell beside two points
- **GIVEN** the layout in use holds the lines `output`, `output as side right of main, 10` and `editor at bottom`, in a terminal of 80 columns and 24 rows, arrange mode is on, and the user pressed `a`
- **WHEN** the user clicks the one cell between the `◆` and the `▶` of the pane of `side`
- **THEN** the layout does not change
- **AND** the last row starts with ` B side`

#### Scenario: A stack point that the rules refuse
- **GIVEN** the layout `default` is in use, and arrange mode is on
- **WHEN** the user clicks in the pane of the editor, and then clicks the `◆` of the pane of the output
- **THEN** the layout does not change
- **AND** the last row contains `editor`

### Requirement: The touch point under the mouse lights
WHILE the mouse is over a touch point, or over a cell beside it in its row inside its pane, the client SHALL add the style `arrange-touch-active` to that point and the style `arrange-drop` to the part where the pick lands. Each other point SHALL have the style `arrange-touch`. For an arrow, that part SHALL be the outer third on that side of the pane where the pick lands. For a stack point, it SHALL be the whole pane of the point.

#### Scenario: The mouse on an arrow
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, arrange mode is on, and the user pressed `a`, and `COLORTERM` is `truecolor`
- **WHEN** the user moves the mouse with no button down onto column 28 of row 19
- **THEN** the cell of `▼` in row 19 is reversed, and the cell of `▲` in row 4 is not reversed
- **AND** each cell of the rows 15 to 19 in the columns 2 to 54 is reversed
- **AND** no cell of row 9 is reversed

#### Scenario: The mouse moves away
- **GIVEN** the client of the scenario "The mouse on an arrow"
- **WHEN** the user moves the mouse onto column 10 of row 10
- **THEN** the cell of `▼` in row 19 is not reversed
- **AND** no cell of row 17 is reversed

#### Scenario: The mouse on an arrow of the picked pane
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, arrange mode is on, and the user pressed `c`, and `COLORTERM` is `truecolor`
- **WHEN** the user moves the mouse with no button down onto column 57 of row 11
- **THEN** the cell of column 10 in row 10 is reversed
- **AND** the cell of column 30 in row 10 is not reversed

### Requirement: The start of arrange mode ends a drag of a border
WHEN arrange mode starts while a drag of a border is on, the client SHALL first end the drag as a release ends it: the size on the screen SHALL stay, and the client SHALL save it. The mode SHALL start from that layout. A later report of the mouse SHALL NOT go on with the drag.

#### Scenario: The mode starts during a drag
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and the user pressed the left button on the divider and dragged to column 51
- **WHEN** the user presses Alt+L with the button down
- **THEN** arrange mode is on, and the divider is in column 51
- **AND** the client asks the server for one save, and its plan holds a line `output as notices right of main` with a whole percent larger than 30%

#### Scenario: The old layout does not come back
- **GIVEN** the client of the scenario "The mode starts during a drag", with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user presses `a` and `-`, releases the button, and presses Ctrl+S and then Ctrl+N
- **THEN** the tabs do not show, and the divider is in column 51

#### Scenario: A late release saves nothing
- **GIVEN** the client of the scenario "The mode starts during a drag"
- **WHEN** the user presses `a`, `-` and Ctrl+S with the button down, and then moves the mouse by one column and releases
- **THEN** the client asked the server for one save after Ctrl+S, and for none after the release
- **AND** the tabs do not show

#### Scenario: Esc after such a start
- **GIVEN** the client of the scenario "The mode starts during a drag"
- **WHEN** the user presses Esc
- **THEN** arrange mode is off, and the divider is in column 51

### Requirement: The last row of arrange mode names the state and its keys
WHILE arrange mode is on, the last row SHALL hold a label, then parts of keys and a word, joined by ` · `. With no pick: `ARRANGE` and the layout name; `mark pick`, add, save as, save, cancel. With a picked block of the screen: its mark and name; move, `mark onto`, name, shows and omits (outputs only), hide, size, drop. With a second block: both blocks; side, stack, drop.

#### Scenario: The row with no pick
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the last row is ` ARRANGE default  mark pick · + add · w save as · ctrl+s save · esc cancel`

#### Scenario: The row of a pick
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `c`
- **THEN** the last row is ` C notices  h/j/k/l move · , name · . shows · ; omits · - hide · esc drop`

#### Scenario: The row of a second block
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `d` and `b`
- **THEN** the last row is ` D editor → B main  h/j/k/l side · = stack · esc drop`

#### Scenario: A removed movement letter
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"h" = "none"`, the layout `default` is in use, and arrange mode is on
- **WHEN** the user presses `a`
- **THEN** the last row contains `left/j/k/l move`

### Requirement: The last row shows the undo, the list of blocks and a refused change
WHILE the undo list of the mode holds a step and no block is picked, the last row SHALL hold the part of `editor-undo` before the part of save. WHILE the list of `arrange-add` shows, the row SHALL hold the label `ADD`, one part for each block of the list with its mark and its name, and the part of cancel. With a new block picked, the parts SHALL be `mark onto` and drop. After a refused change, the row SHALL show only the reason, in the style `notice-warning`, until the next key or click.

#### Scenario: The undo part
- **GIVEN** the layout `default` is in use, arrange mode is on, the terminal has 100 columns, and the user hid the tabs with `a` and `-`
- **WHEN** the client draws the screen
- **THEN** the last row is ` ARRANGE default  mark pick · + add · ctrl+z undo · w save as · ctrl+s save · esc cancel`
- **WHEN** the user presses Ctrl+Z
- **THEN** the last row does not contain `undo`

#### Scenario: The list of blocks
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, the layout `bare` is in use, and arrange mode is on
- **WHEN** the user presses `+`
- **THEN** the last row is ` ADD  C tabs · D output · E editor · F statusline · esc cancel`

#### Scenario: A new block
- **GIVEN** the client of the scenario "The list of blocks"
- **WHEN** the user presses `f`
- **THEN** the last row is ` F statusline  mark onto · esc drop`

#### Scenario: A block of the list with no key
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"c" = "none"`, and the client of the scenario "The list of blocks" otherwise
- **WHEN** the user presses `+`
- **THEN** the last row contains ` tabs · D output`

#### Scenario: The reason of a refused change
- **GIVEN** the layout `default` is in use, arrange mode is on, and `COLORTERM` is `truecolor`
- **WHEN** the user presses `c`, `b` and `=`
- **THEN** the last row contains `editor`, and it does not contain `ARRANGE`
- **AND** the cells of the reason have the foreground color red 229, green 192 and blue 123
- **WHEN** the user presses Esc
- **THEN** the last row does not contain the reason

### Requirement: The last row of arrange mode fits the screen
IF the last row is wider than the screen, THEN the client SHALL drop whole parts until the row fits, and SHALL keep the parts of save and cancel. With no pick, it SHALL drop the undo part, then the name of the layout. With a pick, it SHALL drop `mark onto` first. After that it SHALL drop the last part first. With the default keys, each form of the row SHALL fit a screen of 80 columns.

#### Scenario: A narrow screen with no pick
- **GIVEN** the layout `default` is in use, in a terminal of 40 columns and 24 rows
- **WHEN** the user presses Alt+L
- **THEN** the last row is ` ARRANGE  ctrl+s save · esc cancel`

#### Scenario: A narrow screen with a pick
- **GIVEN** the layout `default` is in use, in a terminal of 40 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `a`
- **THEN** the last row is ` A tabs  h/j/k/l move · esc drop`

#### Scenario: The row at its own width
- **GIVEN** the layout `default` is in use, in a terminal of 74 columns and 24 rows
- **WHEN** the user presses Alt+L
- **THEN** the last row is ` ARRANGE default  mark pick · + add · w save as · ctrl+s save · esc cancel`

#### Scenario: One column under the width of the row
- **GIVEN** the layout `default` is in use, in a terminal of 73 columns and 24 rows
- **WHEN** the user presses Alt+L
- **THEN** the last row is ` ARRANGE  mark pick · + add · w save as · ctrl+s save · esc cancel`

#### Scenario: The undo part goes first
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows, arrange mode is on, and the user hid the tabs with `a` and `-`
- **WHEN** the client draws the screen
- **THEN** the last row is ` ARRANGE default  mark pick · + add · w save as · ctrl+s save · esc cancel`

#### Scenario: A pick at 80 columns
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns, and arrange mode is on
- **WHEN** the user picks the output
- **THEN** the last row holds `, name`, `. shows`, `; omits` and `- hide`, and not `mark onto` and not `</> size`

### Requirement: A click on the last row runs its entry
WHEN the user clicks a part of the last row of arrange mode that names one entry, the client SHALL run that entry. In a part that names more than one entry, a click on a key name SHALL run the entry of that key. A click on a block of the list of `arrange-add` SHALL pick that block. A click on another cell of the row SHALL do nothing.

#### Scenario: A click on save
- **GIVEN** the layout `default` is in use, arrange mode is on, and the user hid the tabs with `a` and `-`
- **WHEN** the user clicks on `save` in the last row
- **THEN** arrange mode is off, and the client asks the server for one save

#### Scenario: A click on cancel
- **GIVEN** the layout `default` is in use, arrange mode is on, and the user hid the tabs with `a` and `-`
- **WHEN** the user clicks on `esc` in the last row
- **THEN** arrange mode is off, the tabs show again, and the server got no save

#### Scenario: A click on undo
- **GIVEN** the layout `default` is in use, arrange mode is on, and the user hid the tabs with `a` and `-`
- **WHEN** the user clicks on `undo` in the last row
- **THEN** the tabs show again, and arrange mode is still on

#### Scenario: Add with the mouse alone
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, the layout `bare` is in use, and arrange mode is on
- **WHEN** the user clicks on `add` in the last row, then on `statusline` in the last row, and then on the `▼` of the pane of the editor
- **THEN** the layout on the screen holds the line `statusline below editor`

#### Scenario: A click on one key of a part
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, arrange mode is on, and the user pressed `c`
- **WHEN** the user clicks on `<` in the last row
- **THEN** the layout on the screen holds the line `output as notices right of main, 25%`
- **AND** the last row still starts with ` C notices`

#### Scenario: A click on a word with no entry
- **GIVEN** the layout `default` is in use, and arrange mode is on
- **WHEN** the user clicks on `pick` in the last row
- **THEN** arrange mode is still on, no block is picked, and the layout does not change

### Requirement: The block-rename command renames a block
WHEN the user runs `/block-rename <block> <name>` for a block on the screen, the client SHALL give the block that name on its line and in each anchor that names it, move its table to the name, keep the order of the lines, and save the layout. It SHALL change no stream, no line rule and no other layout.

#### Scenario: The anchors follow
- **GIVEN** the layout in use holds the lines `output`, `output as side right of main` and `editor below side`
- **WHEN** the user runs `/block-rename side comms`
- **THEN** the plan holds `output as comms right of main` as line 2 and `editor below comms` as line 3

#### Scenario: The table goes with the name
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as main-2 right of main`, with `[outputs.main-2]` `omit = ["pages"]`
- **WHEN** the user runs `/block-rename main-2 channels`
- **THEN** `/plan-show` shows `[outputs.channels]` with `omit = ["pages"]`, and no `[outputs.main-2]`

#### Scenario: An editor
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`
- **WHEN** the user runs `/block-rename scratch notes`
- **THEN** the plan holds `editor as notes right of editor` as line 3

#### Scenario: A hidden block
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/block-rename side comms`
- **THEN** the screen shows a warning line that contains `side`, and the client asks the server for no save

### Requirement: A rename keeps what a pane shows
WHEN an output with no `show` is renamed, the client SHALL leave `show` unset if the old name is `main-` and a number. Here the number is 2 or more. Otherwise it SHALL write `show` with the streams that the old name gave, before it looks for a leftover table.

#### Scenario: A name that mu gave
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as main-2 right of main`
- **WHEN** the user runs `/block-rename main-2 pages`
- **THEN** `/plan-show` shows no `show` for `pages`
- **AND** a page of the current world shows in the pane of `pages`

#### Scenario: A name that the player chose
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`
- **WHEN** the user runs `/block-rename notices alerts`
- **THEN** `/plan-show` shows `[outputs.alerts]` with `show = ["notices"]`

#### Scenario: The output main
- **GIVEN** the layout in use holds the lines `output` and `editor below main`
- **WHEN** the user runs `/block-rename main game`
- **THEN** the plan holds `output as game` as line 1 and `editor below game` as line 2
- **AND** `/plan-show` shows `show = ["main", "notices"]` for `game`

### Requirement: A rename onto a leftover table says which table stays
A table of the new name that no line places is a leftover. WHEN a block with no table takes that name, the block SHALL take the leftover. WHEN a block with its own table takes that name, its table SHALL replace the leftover. In both cases the client SHALL show a notice with the name.

#### Scenario: A block with no table
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as main-2 right of main`, and a table `[outputs.channels]` with `show = ["chan-*"]`
- **WHEN** the user runs `/block-rename main-2 channels`
- **THEN** `/plan-show` shows `show = ["chan-*"]` for `channels`
- **AND** the screen shows a line that contains `channels`

#### Scenario: A block with a table
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as main-2 right of main`, with `[outputs.main-2]` `show = ["pages"]` and a leftover `[outputs.channels]` with `show = ["chan-*"]`
- **WHEN** the user runs `/block-rename main-2 channels`
- **THEN** `/plan-show` shows `show = ["pages"]` for `channels`
- **AND** the screen shows a line that contains `channels`

#### Scenario: A chosen name onto a leftover
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, and a leftover `[outputs.alerts]` with `show = ["chan-*"]`
- **WHEN** the user runs `/block-rename notices alerts`
- **THEN** `/plan-show` shows `show = ["notices"]` for `alerts`
- **AND** the screen shows a line that contains `alerts`

#### Scenario: The output main onto a leftover
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, and a leftover `[outputs.game]` with `show = ["chan-*"]`
- **WHEN** the user runs `/block-rename main game`
- **THEN** `/plan-show` shows `show = ["main", "notices"]` for `game`

### Requirement: A bad or taken name renames nothing
IF the new name is not a good block name, or another block on the screen has it, or the layout rules refuse the result, THEN the rename SHALL change nothing and SHALL show the reason. A new name that is the old name, also in another case, SHALL change nothing with no notice.

#### Scenario: A taken name
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as main-2 right of main`
- **WHEN** the user runs `/block-rename main-2 main`
- **THEN** the screen shows a warning line that contains `main`, and the plan does not change

#### Scenario: A word of the sentences
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as main-2 right of main`
- **WHEN** the user runs `/block-rename main-2 with`
- **THEN** the screen shows a warning line that contains `with`, and the plan does not change

#### Scenario: A main with worlds
- **GIVEN** the layout in use holds the lines `output as all` and `editor below all`, with `[outputs.all]` `show = ["main", "notices"]` and `worlds = ["*"]`
- **WHEN** the user runs `/block-rename all main`
- **THEN** the screen shows a warning line that contains `worlds`, and the plan does not change

#### Scenario: The same name
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as main-2 right of main`
- **WHEN** the user runs `/block-rename main-2 MAIN-2`
- **THEN** the client asks the server for no save

#### Scenario: The same name that the player chose
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, with no table
- **WHEN** the user runs `/block-rename notices NOTICES`, and then `/block-rename main MAIN`
- **THEN** the client asks the server for no save, and `/plan-show` shows no table

### Requirement: Arrange mode renames the picked block
In arrange mode, with a block of the screen picked, `arrange-rename`, with the default key `,`, SHALL open a text line in the last row for its new name. An accepted name SHALL rename the block on the screen as `/block-rename` does, as one step of the undo list, with no save. The block SHALL stay picked.

#### Scenario: Name a pane
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as main-2 right of main`, and arrange mode is on with `main-2` picked
- **WHEN** the user presses `,`, types `channels` and presses Enter
- **THEN** the title row shows `[channels]`, arrange mode is on with `channels` picked, and the client asked for no save

#### Scenario: Undo
- **GIVEN** the client of the scenario "Name a pane"
- **WHEN** the user presses Ctrl+Z
- **THEN** the title row shows `[main-2]`

#### Scenario: A taken name keeps the line
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as main-2 right of main`, and arrange mode is on with `main-2` picked
- **WHEN** the user presses `,`, types `main` and presses Enter
- **THEN** the last row holds `main` and the reason, and the text line is still open

### Requirement: Arrange mode sets what a pane shows
In arrange mode, with an output picked, `arrange-show`, with the default key `.`, SHALL open a text line that starts with the patterns of its `show`. An accepted text SHALL set `show` as `/output-set <block> show` does, as one step of the undo list. With another block picked, the last row SHALL say that the block shows no streams.

#### Scenario: Point a pane at the channels
- **GIVEN** the layout `default` is in use, and arrange mode is on
- **WHEN** the user adds an output right of `main`, names it `channels`, presses `.`, types `chan-*`, presses Enter and then Ctrl+S
- **THEN** the saved layout holds `[outputs.channels]` with `show = ["chan-*"]`

#### Scenario: An empty text
- **GIVEN** an output `side` with `show = ["pages"]` is picked in arrange mode
- **WHEN** the user presses `.`, deletes the text and presses Enter
- **THEN** the layout holds no `show` for `side`

#### Scenario: An editor
- **GIVEN** the editor is picked in arrange mode
- **WHEN** the user presses `.`
- **THEN** the last row contains `shows no streams`, and no text line opens

### Requirement: The show line lists the streams that the client saw
The text lines of `arrange-show` and `arrange-omit` SHALL list the names of the streams of the lines that the client got, at most 64, those seen last, with no internal stream. `completion-accept` SHALL complete the last pattern of the text from that list.

#### Scenario: Complete a stream
- **GIVEN** the game sent `[Public] Bob: hi`, and the line of `arrange-show` is open and empty
- **WHEN** the user types `chan-p` and presses Tab
- **THEN** the text is `chan-public`

#### Scenario: No internal stream
- **GIVEN** the client got the reply of a list of players that mu asked for
- **WHEN** the line of `arrange-show` opens
- **THEN** the last row holds no `__player_names`

#### Scenario: The oldest goes
- **GIVEN** the client got lines of 65 streams, one after the other
- **WHEN** it lists the streams
- **THEN** the list holds 64 names, and not the first one

#### Scenario: Complete a stream on the omit line
- **GIVEN** the client got a line of the stream `chan-public`, and the empty text line of `arrange-omit` is open
- **WHEN** the user types `chan-p` and presses Tab
- **THEN** the text is `chan-public`

### Requirement: The text line of arrange mode takes the text keys
WHILE a text line of arrange mode is open, each key that types a character SHALL add it to the line, also if the arrange context binds it, and the editor entries of `[keys]` SHALL edit it. `editor-send`, with the default key Enter, SHALL accept it. A key of `arrange-save` that types no character SHALL accept it and then save. Such a key of `arrange-cancel` SHALL close only the line. No key SHALL reach an editor.

#### Scenario: Letters are text
- **GIVEN** the line of `arrange-rename` is open on `side`, and it is empty
- **WHEN** the user types `ab-w`
- **THEN** the line holds `ab-w`, and no block moved or hid

#### Scenario: Esc closes the line
- **GIVEN** the line of `arrange-rename` is open
- **WHEN** the user presses Esc
- **THEN** no text line shows, arrange mode is on, and the name did not change

#### Scenario: Save from the line
- **GIVEN** the line of `arrange-rename` is open on `main-2` with the text `channels`
- **WHEN** the user presses Ctrl+S
- **THEN** arrange mode is off, and the client asked for one save that holds `channels`

#### Scenario: A refused text with the save key
- **GIVEN** the line of `arrange-rename` is open with the text `with`
- **WHEN** the user presses Ctrl+S
- **THEN** arrange mode is on, the line is open, and the client asked for no save

#### Scenario: A bound letter is text
- **GIVEN** `[keys.arrange]` holds `"s" = "arrange-save"` and `"q" = "arrange-cancel"`, and the line of `arrange-rename` is open and empty
- **WHEN** the user types `sq`
- **THEN** the line holds `sq`, and arrange mode is on

#### Scenario: Enter bound to save
- **GIVEN** `[keys.arrange]` holds `"enter" = "arrange-save"`, and the line of `arrange-rename` is open with `side`
- **WHEN** the user presses Enter
- **THEN** the block has the name `side`, arrange mode is off, and the client asked for one save

### Requirement: A placed new block stays picked
WHEN arrange mode places a block that was not on the screen, that block SHALL stay picked. WHILE a new block is picked and not yet placed, `arrange-rename`, `arrange-show` and `arrange-omit` SHALL open no line, and the last row SHALL say to place the block first.

#### Scenario: Add and name
- **GIVEN** the layout `default` is in use, and arrange mode is on
- **WHEN** the user presses `+`, the letter of `output`, `b` and `l`
- **THEN** the last row names `main-2` as the picked block

#### Scenario: Name before the place
- **GIVEN** a new output is picked from the list of `+`
- **WHEN** the user presses `,`
- **THEN** no text line opens, and the last row contains `place`

### Requirement: The last row names the layout
The last row of arrange mode SHALL show the name of the layout on the screen after `ARRANGE`. On a screen too narrow for the row, the client SHALL drop the undo part first and the name second.

#### Scenario: The built-in layout
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the last row starts with `ARRANGE default`

#### Scenario: A narrow screen
- **GIVEN** a layout with a name of 64 characters is in use, in a terminal of 40 columns
- **WHEN** the user presses Alt+L
- **THEN** the last row holds `ctrl+s` and `esc`

### Requirement: Arrange mode saves the layout under a new name
In arrange mode, `arrange-save-as`, with the default key `w`, SHALL open a text line for a layout name. An accepted name SHALL save the layout on the screen as `/layout-save <name>` does and end the mode. IF the name is bad or built in, or another layout of the server has it, THEN the line SHALL stay open with the reason.

#### Scenario: Save as
- **GIVEN** the layout `default` is in use on the device `laptop`, arrange mode is on, and the user hid the tabs
- **WHEN** the user presses `w`, types `evening` and presses Enter
- **THEN** arrange mode is off, and `clients/layouts/evening.toml` holds three lines

#### Scenario: A built-in name
- **GIVEN** arrange mode is on
- **WHEN** the user presses `w`, types `default` and presses Enter
- **THEN** the last row contains `default`, and the line is still open

#### Scenario: A taken name
- **GIVEN** the server holds the player layout `evening`, and arrange mode is on
- **WHEN** the user presses `w`, types `evening` and presses Enter
- **THEN** the last row contains `exists`, the line is still open, and the client saves nothing

### Requirement: The save key saves and Esc restores
In arrange mode, `arrange-save`, with the default key Ctrl+S, SHALL leave the mode and save the layout. If the mode changed nothing, it SHALL leave the mode and save nothing. `arrange-cancel`, with the default key Esc, with no block picked SHALL leave the mode and restore the layout from before the mode. With a block picked, it SHALL only drop the pick. IF Enter has no binding in the arrange context, THEN it SHALL change nothing, and the last row SHALL name the key of `arrange-save`.

#### Scenario: A save with no change
- **GIVEN** the layout `default` is in use, and arrange mode is on
- **WHEN** the user presses Ctrl+S
- **THEN** arrange mode is off, and the client asks the server for no save

#### Scenario: Esc restores
- **GIVEN** the layout `default` is in use, arrange mode is on, and the user hid the tabs
- **WHEN** the user presses Esc
- **THEN** the tabs show again, and the server got no save

#### Scenario: Enter does not save
- **GIVEN** the layout `default` is in use, arrange mode is on, and the user hid the tabs
- **WHEN** the user presses Enter
- **THEN** arrange mode is still on, the last row contains `ctrl+s`, and the client asked for no save

### Requirement: A border can move in arrange mode
WHEN the user drags a rule, a divider or a title row that a drag can move in arrange mode, the border SHALL follow the mouse with the limits of a drag outside the mode. The release SHALL save nothing, and the whole drag SHALL be one step of the undo list of the mode. WHILE the mouse is over such a border or drags it, the client SHALL draw it in the style `rule-active`. IF the mode ends during the drag, THEN the drag SHALL end too, and a later report of the mouse SHALL change nothing.

#### Scenario: A drag of a divider in the mode
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses the left button on the divider, drags to column 40 and releases
- **THEN** the divider is in column 40
- **AND** arrange mode is still on, and the client asked the server for no save

#### Scenario: A save keeps the new size
- **GIVEN** the client of the scenario "A drag of a divider in the mode"
- **WHEN** the user presses Ctrl+S
- **THEN** the client asks the server for one save, and its plan holds `output as notices right of main, 50%`

#### Scenario: Undo takes the drag back
- **GIVEN** the client of the scenario "A drag of a divider in the mode"
- **WHEN** the user presses Ctrl+Z
- **THEN** the divider is in column 56
- **WHEN** the user presses Ctrl+Z again
- **THEN** the layout does not change

#### Scenario: Esc restores the size
- **GIVEN** the client of the scenario "A drag of a divider in the mode"
- **WHEN** the user presses Esc
- **THEN** arrange mode is off, the divider is in column 56, and the server got no save

#### Scenario: The rule under the mouse in the mode
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, arrange mode is on, and `COLORTERM` is `truecolor`
- **WHEN** the user moves the mouse with no button down onto column 56 of row 10
- **THEN** the cells of column 56 between the rules are bold, with the foreground color red 97, green 175 and blue 239

#### Scenario: A save during a drag
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, arrange mode is on, and the user pressed the left button on the divider and dragged to column 40
- **WHEN** the user presses Ctrl+S with the button down
- **THEN** arrange mode is off, and the client asks the server for one save
- **WHEN** the user moves the mouse to column 30 and releases the button
- **THEN** the divider is in column 40, and the client asks the server for no save

#### Scenario: Esc during a drag
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, arrange mode is on, and the user pressed the left button on the divider and dragged to column 40
- **WHEN** the user presses Esc with the button down
- **THEN** arrange mode is off, and the divider is in column 56
- **WHEN** the user moves the mouse to column 30 and releases the button
- **THEN** the divider is in column 56, and the server got no save

### Requirement: The width of an editor has the controls of each other pane
WHERE a line places an editor left or right of its anchor, or at the left or the right edge, a drag of the rule beside it, the keys of `arrange-grow` and `arrange-shrink`, `/block-size` and `mu layout block-size` SHALL set its width, by the rules and the limits for an output there. A change of the width SHALL keep the `max` of the line, and a change of the `max` SHALL keep the width. No drag and no key SHALL write a count of rows or a percent of the rows on the line of an editor.

#### Scenario: A smaller editor in arrange mode
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, 40%, max 3`, and arrange mode is on
- **WHEN** the user presses `c` and `<`
- **THEN** the plan holds `editor as scratch right of editor, 35%, max 3`

#### Scenario: A larger editor with no width yet
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `c` and `>`
- **THEN** the plan holds `editor as scratch right of editor, 53%`

#### Scenario: An editor below its anchor in arrange mode
- **GIVEN** the layout `default` is in use, and arrange mode is on
- **WHEN** the user presses `c` and `>`
- **THEN** the layout does not change, and the last row contains `takes no size`

#### Scenario: A drag of the rule between two editors
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses the left button on the rule in column 41 of row 24, drags to column 51 and releases
- **THEN** the pane of `scratch` takes columns 52 to 80
- **AND** the plan holds `editor as scratch right of editor, 37%`

#### Scenario: A drag past the smallest editor
- **GIVEN** the layout of the scenario "A drag of the rule between two editors"
- **WHEN** the user drags the rule to column 78 and releases
- **THEN** the pane of `scratch` is 10 columns wide

#### Scenario: The rule above an editor does not move
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses the left button on row 21, drags 3 rows up and releases
- **THEN** the layout does not change, and row 21 is still a rule

#### Scenario: A width by a command keeps the max
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, max 3`
- **WHEN** the user runs the command `/block-size scratch 37%`
- **THEN** the plan holds `editor as scratch right of editor, 37%, max 3`

#### Scenario: A max by a command keeps the width
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, 37%`
- **WHEN** the user runs the command `/block-size scratch max 5`
- **THEN** the plan holds `editor as scratch right of editor, 37%, max 5`

#### Scenario: A fill clears both sizes
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, 37%, max 3`
- **WHEN** the user runs the command `/block-size scratch fill`
- **THEN** the plan holds `editor as scratch right of editor`

#### Scenario: A width on an editor below its anchor
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/block-size editor 40%`
- **THEN** the layout does not change
- **AND** the screen shows a warning line that contains `40%` and `max`

#### Scenario: A width from the shell
- **GIVEN** a server serves `clients/layouts/mine.toml` with the lines `output`, `editor below main` and `editor as scratch right of editor, max 3`
- **WHEN** the user runs `mu layout block-size mine scratch 37%`
- **THEN** the file holds the line `editor as scratch right of editor, 37%, max 3`

#### Scenario: A plan that mu writes again keeps the width
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as log right of editor` and `editor as scratch right of log, 30%, max 3`
- **WHEN** the user runs the command `/block-hide log`
- **THEN** mu writes the plan again, and one line ends with `, 30%, max 3`

### Requirement: The block of the first line takes no size
IF `/block-size` or `mu layout block-size` gives the block of the first line a percent, a count, or a `fill` that has nothing to remove, THEN the layout SHALL stay as it is, and mu SHALL show a notice that names that block. The notice SHALL also name the blocks that can take a size and whose line has that block as an anchor, if there are any. If some of those have a size, it SHALL name only those.

#### Scenario: A fill of the first block
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main, 30%`
- **WHEN** the user runs the command `/block-size main fill`
- **THEN** the layout does not change
- **AND** the screen shows a warning line that contains `main` and `notices`

#### Scenario: A first block with no block beside it that takes a size
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/block-size main fill`
- **THEN** the layout does not change
- **AND** the screen shows a warning line that contains `main` and `has no size`, and not `tabs`

#### Scenario: A first block beside a block with no size
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`
- **WHEN** the user runs the command `/block-size main fill`
- **THEN** the screen shows a warning line that contains `main` and `notices`

#### Scenario: A first block between a block with a size and one with none
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as log right of main, 30%` and `output as notices left of main`
- **WHEN** the user runs the command `/block-size main fill`
- **THEN** the screen shows a warning line that contains `main` and `log`, and not `notices`

#### Scenario: A fill of a first editor with a max
- **GIVEN** the layout in use holds the lines `editor, max 3` and `output above editor`
- **WHEN** the user runs the command `/block-size editor fill`
- **THEN** the plan holds `editor` as line 1

#### Scenario: A fill of the first block from the shell
- **GIVEN** a server serves `clients/layouts/mine.toml` with the lines `output`, `editor below main` and `output as notices right of main, 30%`
- **WHEN** the user runs `mu layout block-size mine main fill`
- **THEN** the exit status is not 0, stderr holds one line that contains `main` and `notices`, and the file does not change

### Requirement: The entry pane-tab-prev shows the tab before
WHEN the user runs `pane-tab-prev` with no name, the client SHALL take the pane that `pane-tab-next` takes with no name. It SHALL show the tab before the tab in front, and before the tab `all` the last tab. WHILE no pane of the layout in use has a block in front with a `group`, the entry SHALL change nothing and give a warning that contains `no tabs` and `/pane-tab-prev`.

#### Scenario: Step back through the tabs
- **GIVEN** the current world is the fake world `alpha/aria`, its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi` and `[Weather] Rain`
- **WHEN** the user runs `/pane-tab-prev` three times
- **THEN** the title row of `comms` shows `[comms] | all chan-public [chan-weather]`, then `[comms] | all [chan-public] chan-weather`, then `[comms] | [all] chan-public chan-weather`

#### Scenario: A step back in the pane with the scroll keys
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys"
- **WHEN** the user presses Alt+S two times and runs `/pane-tab-prev`
- **THEN** the title row of `dm` shows `[dm] | all Bob [Carol]`, and the title row of `chat` shows `[chat] | [all] chan-public chan-weather`

#### Scenario: A step back with only the tab all
- **GIVEN** the current world is the fake world `alpha/aria`, its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent no line of a channel
- **WHEN** the user runs `/pane-tab-prev`
- **THEN** the title row of `comms` shows `[comms] | [all]`

#### Scenario: A step back with no pane with a group
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/pane-tab-prev`
- **THEN** the screen shows a warning line that contains `no tabs` and `/pane-tab-prev`

### Requirement: A tab step takes the name of a pane
WHEN the user runs `pane-tab-next` or `pane-tab-prev` with the name of the block in front of a pane, and that block has a `group`, the client SHALL step the tabs of that pane and of no other one. The step SHALL NOT change which pane has the scroll keys.

#### Scenario: A step of the second pane
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys", and `main` has the scroll keys
- **WHEN** the user runs `/pane-tab-next dm`
- **THEN** the title row of `dm` shows `[dm] | all [Bob] Carol`, and the title row of `chat` shows `[chat] | [all] chan-public chan-weather`

#### Scenario: A step back of the second pane
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys", and `main` has the scroll keys
- **WHEN** the user runs `/pane-tab-prev dm`
- **THEN** the title row of `dm` shows `[dm] | all Bob [Carol]`

#### Scenario: Another pane has the scroll keys
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys", and `dm` has the scroll keys
- **WHEN** the user runs `/pane-tab-next chat`
- **THEN** the title row of `chat` shows `[chat] | all [chan-public] chan-weather`, the title row of `dm` shows `[dm] | [all] Bob Carol`, and the name `[dm]` still shows in reverse

#### Scenario: A pair of keys for each pane
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys", and `clients/global.toml` holds `[keys]` with `"alt+n" = "pane-tab-next dm"` and `"alt+p" = "pane-tab-prev dm"`
- **WHEN** the user presses Alt+N, then Alt+P two times
- **THEN** the title row of `dm` shows `[dm] | all [Bob] Carol`, then `[dm] | [all] Bob Carol`, then `[dm] | all Bob [Carol]`

#### Scenario: The name in capital letters
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys"
- **WHEN** the user runs `/pane-tab-next DM`
- **THEN** the title row of `dm` shows `[dm] | all [Bob] Carol`

### Requirement: A tab step with a name that has no tabs in front gives a warning
IF the user runs `pane-tab-next` or `pane-tab-prev` with a name, and no pane of the layout in use has a block in front with that name and a `group`, THEN the entry SHALL change nothing and give a warning. The warning SHALL hold the name, the entry, and one of the three reasons: no block has the name, the block is behind another one, or the block has no tabs.

#### Scenario: No block has the name
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys"
- **WHEN** the user runs `/pane-tab-next notes`
- **THEN** the alert bar shows `no block on the screen is named notes, so /pane-tab-next changed nothing`, and no tab changes

#### Scenario: The block is behind another one
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as chat right of main` and `output as dm with chat`, `chat` and `dm` each have a `group`, and `chat` is in front of the stack
- **WHEN** the user runs `/pane-tab-next dm`
- **THEN** the alert bar shows `dm is behind another block, so /pane-tab-next changed nothing`, and `chat` stays in front with the tab `all`

#### Scenario: The block has no group
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys"
- **WHEN** the user runs `/pane-tab-prev main`
- **THEN** the alert bar shows `main has no tabs, so /pane-tab-prev changed nothing`, and no tab changes

#### Scenario: A text that is no name of a block
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys"
- **WHEN** the user runs `/pane-tab-next 2`
- **THEN** the alert bar shows `no block on the screen is named 2, so /pane-tab-next changed nothing`, and no tab changes

### Requirement: The single keys of the tab step
By default, Alt+period SHALL run `pane-tab-next` with no name, and Alt+comma SHALL run `pane-tab-prev` with no name. A client layer SHALL change these keys as it changes each other key.

#### Scenario: Forward and back with the default keys
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys", and `main` has the scroll keys
- **WHEN** the user presses Alt+period two times, and then Alt+comma one time
- **THEN** the title row of `chat` shows `[chat] | all [chan-public] chan-weather`, then `[chat] | all chan-public [chan-weather]`, then `[chat] | all [chan-public] chan-weather`
- **AND** the editor is empty

#### Scenario: A layer turns a default key off
- **GIVEN** the layout and the lines of the scenario "The pane with the scroll keys", and `clients/global.toml` holds `[keys]` with `"alt+period" = "none"`
- **WHEN** the user presses Alt+period, and then Alt+comma
- **THEN** the title row of `chat` shows `[chat] | [all] chan-public chan-weather`, and then `[chat] | all chan-public [chan-weather]`

### Requirement: Before the warning, a choice counts and a save does not
The server refuses a first save whose name is taken, and the client then warns. A choice that the user makes after the first save and before its warning shows SHALL count as one between the first save and the next one, so the next save SHALL wait for a confirmation again. A save that the user makes in that time is dropped and SHALL NOT count.

#### Scenario: A choice before the warning shows
- **GIVEN** `clients/layouts/laptop.toml` holds the lines `output` and `editor below main`, and `mu client` on the device `laptop` shows the layout `default`
- **AND** the user ran the command `/block-hide tabs`, then ran `/layout-use default` before the server answered, and then got the warning `a layout named laptop exists. Do the same again to replace it, or use /layout-save <name>`
- **WHEN** the user runs the command `/block-hide tabs` again
- **THEN** the same warning comes again
- **AND** `clients/layouts/laptop.toml` still holds its two lines

#### Scenario: A save before the warning shows
- **GIVEN** `clients/layouts/laptop.toml` holds the lines `output` and `editor below main`, and `mu client` on the device `laptop` shows the layout `default`
- **AND** the user ran the command `/block-hide tabs`, then ran `/block-hide statusline` before the server answered, and then got the warning `a layout named laptop exists. Do the same again to replace it, or use /layout-save <name>`
- **WHEN** the user runs the command `/block-hide tabs` again
- **THEN** `clients/layouts/laptop.toml` holds the lines `output`, `editor below main` and `statusline below editor`

### Requirement: Arrange mode sets what a pane leaves out
In arrange mode, with an output picked, `arrange-omit` SHALL open a text line with the label `OMIT` and the name of the block, which starts with the patterns of its `omit`. An accepted text SHALL set `omit` as `/output-set <block> omit` does, as one step of the undo list, and an empty text SHALL empty the list. A refused text SHALL keep the line open with the reason. With another block picked, the last row SHALL say that the block shows no streams.

#### Scenario: Leave pages out of main
- **GIVEN** the layout `default` is in use, the current world is the fake world `alpha/aria`, and arrange mode is on with `main` picked
- **WHEN** the user presses `;`, types `pages`, presses Enter and then Ctrl+S
- **THEN** the saved layout holds `[outputs.main]` with `omit = ["pages"]`

#### Scenario: An empty text leaves out nothing
- **GIVEN** an output `side` with `omit = ["pages"]` is picked in arrange mode
- **WHEN** the user presses `;`, deletes the text and presses Enter
- **THEN** the layout holds no `omit` for `side`

#### Scenario: Undo the omit
- **GIVEN** arrange mode is on, and the user added `pages` to the `omit` of `main`, which had none, with the line of `arrange-omit`
- **WHEN** the user presses Ctrl+Z
- **THEN** the layout on the screen holds no `omit` for `main`

#### Scenario: A bad pattern
- **GIVEN** the text line of `arrange-omit` of `main` is open in arrange mode
- **WHEN** the user types `!pages` and presses Enter
- **THEN** the line stays open, the last row holds a reason that contains `!pages`, and the layout does not change

#### Scenario: The notices stay
- **GIVEN** the layout `default` is in use, and the text line of `arrange-omit` of `main` is open in arrange mode
- **WHEN** the user types `notices` and presses Enter
- **THEN** the line stays open, the last row holds a reason that contains `notices`, and the layout does not change

#### Scenario: An editor leaves out nothing
- **GIVEN** the editor is picked in arrange mode
- **WHEN** the user presses `;`
- **THEN** the last row contains `shows no streams`, and no text line opens

### Requirement: The picked output shows its stream lists
WHILE an output is picked in arrange mode, its pane SHALL hold below the mark the row `shows <patterns>` and, IF its `omit` has a pattern, the row `omits <patterns>`. With no `show`, the patterns SHALL be its default streams. A row wider than the pane SHALL end with `…`. A pane with no room for the rows below the mark SHALL show neither. These cells SHALL NOT have the style `arrange-content`.

#### Scenario: Both lists of main
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, with `[outputs.main]` `omit = ["pages"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user picks `main`
- **THEN** the pane of `main` shows below its mark a row `shows main notices` and then a row `omits pages`

#### Scenario: Nothing left out
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user picks `main`
- **THEN** the pane of `main` shows a row `shows main notices`, and no row that starts with `omits`

#### Scenario: No pick
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses Alt+L
- **THEN** no pane shows a row that contains `shows main`

#### Scenario: A list wider than the pane
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as side right of main, 20`, with `[outputs.side]` `show = ["chan-public", "chan-newbie"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user picks `side`
- **THEN** the pane of `side` shows a row that starts with `shows chan-public` and ends with `…`

#### Scenario: A pane with no room
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as side below main, 2`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user picks `side`
- **THEN** the pane of `side` shows no row that contains `shows side`

### Requirement: Arrange mode names the streams that no pane shows
WHILE arrange mode is on and a stream is unshown, the row above the last row SHALL hold `No pane shows:`, the names in the order of the alphabet joined by `, `, then ` · ` and the key of `arrange-list-unshown` with `list`. The panes SHALL get one row less. Names with no room SHALL be counted as `+N`. If the label and the count do not fit beside the key, the row SHALL leave out ` · `, the key and `list`. With no unshown stream, no such row SHALL show.

#### Scenario: A long key name
- **GIVEN** `clients/global.toml` binds `ctrl+alt+shift+backspace` to `arrange-list-unshown` and `'` to `none` in `[keys.arrange]`, the layout `default` is in use, the terminal has 40 columns and 24 rows, and the client got a line of the stream `chan-public` alone
- **WHEN** the user presses Alt+L
- **THEN** the row above the last row is ` No pane shows: chan-public`

#### Scenario: A channel with no pane
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`, and the layout `default` is in use, the current world is the fake world `alpha/aria`, arrange mode is off, and the user sent `[Public] one`
- **WHEN** the user presses Alt+L
- **THEN** the row above the last row is ` No pane shows: chan-public · ' list`

#### Scenario: Every stream shows
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows, and the client got no line of another stream than `main`, `notices` and `sent`
- **WHEN** the user presses Alt+L
- **THEN** the screen holds no row that contains `No pane shows`

#### Scenario: The row goes away
- **GIVEN** `global.toml` has the rule `page` with `pattern = '^You say, "page'` and `stream = ["pages", "main"]`, the layout `default` is in use, the current world is the fake world `alpha/aria`, the user sent `page hi`, arrange mode is on with `main` picked, and the row above the last row contains `pages` after the user added `pages` to the `omit` of `main`
- **WHEN** the user presses Ctrl+Z
- **THEN** the screen holds no row that contains `No pane shows`

#### Scenario: More names than fit
- **GIVEN** `clients/layouts/mine.toml` holds `quiet = ["sent"]` and `place` with the lines `output` and `editor below main`, the layout `mine` is in use, the client got one line in each of the streams `chan-a`, `chan-b` and `chan-c` alone, and the terminal has 40 columns and 24 rows
- **WHEN** the user presses Alt+L
- **THEN** the row above the last row is ` No pane shows: chan-a +2 · ' list`

#### Scenario: A key of the player
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"'" = "none"` and `"f8" = "arrange-list-unshown"`, and the client got a line of the stream `chan-public` alone, which no pane of the layout shows
- **WHEN** the user presses Alt+L
- **THEN** the row above the last row ends with ` · f8 list`

### Requirement: A stream is unshown if no pane shows its line
A stream SHALL be unshown if the warning of a stream with no output would name it for a line that the client got for the current world, under the layout on the screen. A pattern of an `omit` with no `*` and no `?`, of an output that takes the current world, SHALL count as a line of that one stream, if no line of that world that the client got is in it. A quiet stream SHALL NOT be unshown. The client SHALL keep for this the last 256 pairs of a world and a set of streams.

#### Scenario: A page that main shows
- **GIVEN** `global.toml` has the rule `page` with `pattern = '^You say, "page'` and `stream = ["pages", "main"]`, the layout `default` is in use, the current world is the fake world `alpha/aria`, and the user sent `page hi`
- **WHEN** the user presses Alt+L
- **THEN** the screen holds no row that contains `No pane shows`

#### Scenario: A page that main omits
- **GIVEN** `global.toml` has the rule `page` with `pattern = '^You say, "page'` and `stream = ["pages", "main"]`, the layout `default` is in use, the current world is the fake world `alpha/aria`, the user sent `page hi`, and arrange mode is on with `main` picked
- **WHEN** the user presses `;`, types `pages` and presses Enter
- **THEN** the row above the last row contains `No pane shows: pages`

#### Scenario: A page that main shows and a side pane omits
- **GIVEN** `global.toml` has the rule `page` with `pattern = '^You say, "page'` and `stream = ["pages", "main"]`, the layout in use holds the lines `output`, `editor below main` and `output as side right of main`, with `[outputs.side]` `show = ["*"]` and `omit = ["pages"]` and `quiet = ["sent"]`, the current world is the fake world `alpha/aria`, and the user sent `page hi`
- **WHEN** the user presses Alt+L
- **THEN** the screen holds no row that contains `No pane shows`

#### Scenario: A pane of another world
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as side right of main`, with `[outputs.side]` `worlds = ["beta/*"]` and `omit = ["pages"]` and `quiet = ["sent"]`, the fake worlds `alpha/aria` and `beta/bob` exist, the client got no line in the stream `pages`, and `alpha/aria` is the current world
- **WHEN** the user presses Alt+L
- **THEN** the screen holds no row that contains `No pane shows`

#### Scenario: A page that another pane shows
- **GIVEN** `global.toml` has the rule `page` with `pattern = '^You say, "page'` and `stream = ["pages", "main"]`, the layout in use holds the lines `output`, `editor below main` and `output as pages right of main`, with `[outputs.main]` `omit = ["pages"]` and `quiet = ["sent"]`, the current world is the fake world `alpha/aria`, and the user sent `page hi`
- **WHEN** the user presses Alt+L
- **THEN** the screen holds no row that contains `No pane shows`

#### Scenario: A name that no line had yet
- **GIVEN** the layout `default` is in use, the client got no line of the stream `pages`, and arrange mode is on with `main` picked
- **WHEN** the user presses `;`, types `pages` and presses Enter
- **THEN** the row above the last row contains `No pane shows: pages`

#### Scenario: A quiet stream
- **GIVEN** `clients/layouts/mine.toml` holds `quiet = ["sent", "chan-public"]` and `place` with the lines `output` and `editor below main`, the layout `mine` is in use, and the client got a line of the stream `chan-public` alone
- **WHEN** the user presses Alt+L
- **THEN** the screen holds no row that contains `No pane shows`

#### Scenario: A stream of another world
- **GIVEN** the layout `default` is in use, the fake worlds `alpha/aria` and `beta/bob` exist, the client got a line of `beta/bob` in the stream `chan-public` alone and no such line of `alpha/aria`, and `alpha/aria` is the current world
- **WHEN** the user presses Alt+L
- **THEN** the screen holds no row that contains `No pane shows`

#### Scenario: The oldest set goes
- **GIVEN** `clients/layouts/mine.toml` holds `quiet = ["sent"]` and `place` with the lines `output` and `editor below main`, the layout `mine` is in use, and the client got one line of `alpha/aria` in the stream `chan-old` alone, and then lines of 256 other sets of streams that each hold `main`
- **WHEN** the user presses Alt+L with `alpha/aria` as the current world
- **THEN** the screen holds no row that contains `chan-old`

### Requirement: A box lists the unshown streams
In arrange mode, `arrange-list-unshown`, or a click on the row of the unshown streams, SHALL open a box with the title `not shown`. It SHALL hold one line for each unshown stream: the name, then `<block> omits it` for the first output of the plan that takes the current world and whose `omit` matches it, or else `no pane shows it`. The box SHALL change nothing. With no unshown stream, the last row SHALL say `each stream shows in a pane`, and no box SHALL open.

#### Scenario: The box names the reason
- **GIVEN** `global.toml` has the rule `page` with `pattern = '^You say, "page'` and `stream = ["pages", "main"]`, `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`, `clients/layouts/mine.toml` holds `quiet = ["sent"]`, `place` with the lines `output` and `editor below main`, and `[outputs.main]` with `omit = ["pages"]`, the layout `mine` is in use, the current world is the fake world `alpha/aria`, the user sent `page hi` and `[Public] one`, and arrange mode is on
- **WHEN** the user presses `'`
- **THEN** a box with the title `not shown` holds a line with `chan-public` and `no pane shows it`, and a line with `pages` and `main omits it`

#### Scenario: A click on the row
- **GIVEN** arrange mode is on, and the row above the last row contains `No pane shows: chan-public`
- **WHEN** the user clicks that row
- **THEN** a box with the title `not shown` shows

#### Scenario: Esc closes the box only
- **GIVEN** arrange mode is on, and the box `not shown` is open
- **WHEN** the user presses Esc
- **THEN** no box shows, arrange mode is on, and the layout on the screen is the same

#### Scenario: Nothing to list
- **GIVEN** the layout `default` is in use, the client got no line of another stream than `main`, `notices` and `sent`, and arrange mode is on
- **WHEN** the user presses `'`
- **THEN** the last row is ` each stream shows in a pane`, and no box shows

#### Scenario: The mode ends under the box
- **GIVEN** arrange mode is on, and the box `not shown` is open
- **WHEN** the client takes a configuration with a new revision
- **THEN** no box shows, and arrange mode is off

### Requirement: The box cuts a long name
In the box `not shown`, a name that leaves no room for its reason SHALL be cut with `…`.

#### Scenario: A long name
- **GIVEN** `clients/layouts/mine.toml` holds `quiet = ["sent"]` and `place` with the lines `output` and `editor below main`, the layout `mine` is in use, the client got a line of the stream `chan-a-very-long-name-of-a-channel` alone, the terminal has 40 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `'`
- **THEN** the box holds a line with `…` followed by two spaces and `no pane shows it`

### Requirement: The base name of a surface
The base name of a surface SHALL be the name of its device for the surface `default`, and `<device>-<surface>` for each other surface. A layout that a client or `mu layout` makes from a built-in layout SHALL take its name from the base name.

#### Scenario: A save from a built-in layout in another surface
- **GIVEN** `clients/` holds no layout, and `mu client --surface chat` on the device `laptop` shows the layout `default`
- **WHEN** the user runs the command `/block-hide tabs`
- **THEN** `clients/layouts/laptop-chat.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** `mu config show --surface laptop#chat` holds `layout = "laptop-chat"`, and no file `clients/layouts/laptop.toml` exists

### Requirement: layout-forget leaves an entry of the device
IF the settings of the surface hold no entry of the current world, and the settings of its device hold one, THEN `/layout-forget` SHALL change nothing. Its notice SHALL name `mu layout forget --world <world>`, with the name of the current world.

#### Scenario: An entry of the device
- **GIVEN** `clients/devices/<id of laptop>.toml` holds `[world-layouts]` with `"alpha/aria" = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client` on the device `laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout-forget`
- **THEN** the screen shows a warning line that contains `mu layout forget --world alpha/aria`
- **AND** `clients/devices/<id of laptop>.toml` still holds the entry, and row 1 shows no tab

### Requirement: The editor-set command sets the target of an editor
`/editor-set <editor> to <output>` SHALL bind the editor to the output, and `to none` SHALL remove the binding, show the result at once and save it as `/block-place` does. IF the editor is not on the screen, or the output is not on the screen with `group = "player"`, THEN the command SHALL change nothing and give a warning that names it.

#### Scenario: Bind an editor
- **GIVEN** the layout in use holds the lines `output`, `output as pages right of main` and `editor as reply below pages`, and `[outputs.pages]` sets `group = "player"`
- **WHEN** the user runs `/editor-set reply to pages`
- **THEN** the saved layout holds `[editors.reply]` with `to = "pages"`

#### Scenario: An output with no group of pages
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, and `main` has no `group`
- **WHEN** the user runs `/editor-set editor to main`
- **THEN** the layout does not change, and a warning line names `main`

### Requirement: A rename keeps a binding
WHEN an output is renamed, the client SHALL change each `to` of the layout that names it. WHEN an editor is renamed, the client SHALL move its table to the new name.

#### Scenario: Rename the output of a binding
- **GIVEN** the layout in use binds the editor `reply` to the output `pages`
- **WHEN** the user runs `/block-rename pages talk`
- **THEN** the saved layout holds `[editors.reply]` with `to = "talk"`

#### Scenario: Rename a bound editor
- **GIVEN** the layout in use binds the editor `reply` to the output `pages`
- **WHEN** the user runs `/block-rename reply answer`
- **THEN** the saved layout holds `[editors.answer]` with `to = "pages"` and no `[editors.reply]`
