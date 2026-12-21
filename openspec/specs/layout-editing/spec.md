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
`/block-hide <id>` SHALL take the block off the screen, and the other blocks SHALL take its room. It SHALL refuse the last editor of the layout with a notice. If the hidden editor had the input focus, the first editor of the plan SHALL get it. `/block-size <id> <size>` SHALL set the size on the line of the block, and a size of `fill` SHALL remove it. For the block of the first line, it SHALL change nothing, and SHALL show a notice that names the blocks beside it that take a size.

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
`/plan-show` SHALL show each line of the plan with its number and the id of its block. `/plan-insert <number> <sentence>` SHALL put a new line at that number, and the lines from there SHALL move down. `/plan-delete <line>` SHALL remove a line. `/plan-edit <line> <sentence>` SHALL replace a line. A line SHALL be named by its number or by the id of its block. If the new plan is bad, the command SHALL change nothing, and SHALL show the reason with the number of the bad line.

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
- **WHEN** the user picks `notices`, presses `-` and then Enter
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
The entry `pane-next` SHALL show the next block of the stack of `output`, and after the last block the first. It SHALL NOT change a tab. A click on the id of a block in a title row SHALL show that block. A click on the name of a tab in a title row SHALL show that tab.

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
The command `/arrange-start` and the entry `arrange-start`, with the default key Alt+L, SHALL start arrange mode. In arrange mode, each block on the screen SHALL show a mark at its top left corner. The last row of the screen SHALL show the keys of the mode. Typed text SHALL NOT reach the editor, and the editor SHALL keep its text. Events of the worlds SHALL still show.

#### Scenario: The letters
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the tabs show `A`, the output shows `B`, the editor shows `C`, and the statusline shows `D`
- **AND** the last row contains `enter` and `esc`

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
In arrange mode, a drag that starts on a block and ends on another block SHALL move the first block. A release in the outer third of the second block on one side SHALL place it on that side. A release in the middle SHALL stack it. During the drag, the client SHALL mark the part of the second block where the first block lands.

#### Scenario: A drag to the right edge
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices below main`, and arrange mode is on
- **WHEN** the user drags from the pane of `notices` to the right edge of the pane of `main` and releases
- **THEN** the pane of `notices` is right of the pane of `main`

### Requirement: Enter saves and Esc restores
In arrange mode, `arrange-save`, with the default key Enter, SHALL leave the mode and save the layout. If the mode changed nothing, it SHALL leave the mode and save nothing. `arrange-cancel`, with the default key Esc, with no block picked SHALL leave the mode and restore the layout from before the mode. With a block picked, it SHALL only drop the pick.

#### Scenario: Enter with no change
- **GIVEN** the layout `default` is in use, and arrange mode is on
- **WHEN** the user presses Enter
- **THEN** arrange mode is off, and the client asks the server for no save

#### Scenario: Esc restores
- **GIVEN** the layout `default` is in use, arrange mode is on, and the user hid the tabs
- **WHEN** the user presses Esc
- **THEN** the tabs show again, and the server got no save

### Requirement: Each finished change saves the layout
The client SHALL save the layout after each of these: a command that changed it, the release of a drag that resized a pane, and Enter in arrange mode. A command or a drag that leaves the plan as it was SHALL save nothing. If the layout on the screen is a player layout, the save SHALL replace it. If it is built in, the save SHALL write a new layout if its name is free, and SHALL set the choice in use to that layout in the device layer.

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
- **GIVEN** `clients/` holds no layout, and `mu client --device laptop` shows the layout `default`
- **WHEN** the user runs the command `/block-hide tabs`
- **THEN** `clients/layouts/laptop.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** the layout holds `quiet = ["sent"]`
- **AND** `mu config show --device laptop` holds `layout = "laptop"` with the source `clients/devices/laptop.toml`

#### Scenario: A save to a player layout
- **GIVEN** `clients/global.toml` holds `layout = "mine"`, and `clients/layouts/mine.toml` holds the lines `output` and `editor below main`
- **WHEN** the user of `mu client --device laptop` runs the command `/block-place tabs at top`
- **THEN** `clients/layouts/mine.toml` holds three lines, and the last is `tabs at top`
- **AND** no file `clients/devices/laptop.toml` exists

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
- **GIVEN** `clients/devices/laptop.toml` holds `echo = `, and `mu client --device laptop` shows the layout `default`
- **WHEN** the user runs the command `/block-hide tabs`
- **THEN** the screen shows a warning line that contains `clients/devices/laptop.toml`
- **AND** the screen shows the tabs again, and `clients/layouts/laptop.toml` does not exist

#### Scenario: The last good layout comes back
- **GIVEN** the client took the layout `default`, and then a configuration whose layout it cannot read, so `default` stayed
- **WHEN** a save of `/block-hide tabs` fails
- **THEN** the layout in use is `default` with its four lines, and the notice of the bad layout shows one time

#### Scenario: A change after a failed save
- **GIVEN** the layout `default` is in use on the device `laptop`, and a save of `/block-hide tabs` failed
- **WHEN** the user runs the command `/block-hide tabs` again
- **THEN** the client asks the server to save the layout `laptop`, and to set the field `layout` of the device to it

#### Scenario: A refusal after a save that the server took
- **GIVEN** the client shows the player layout `mine`, the server took a save that hid the tabs, and the client has no newer configuration yet
- **WHEN** the next save of the client fails
- **THEN** the layout on the screen is the one of the save that the server took, with no tabs

### Requirement: The layout commands choose and name a layout
`/layout-use <name>` SHALL set the field `layout` of the device layer. `/layout-save <name>` SHALL save the layout on the screen under that name if the name is free, and SHALL set the choice in use to it. `/layout-list` SHALL show the name of each layout. The entry `layout-next` SHALL set the choice in use to the next layout in the order of the names, and after the last the first. An unknown name and the name of a built-in layout in a save SHALL give a notice and change nothing.

#### Scenario: Use a built-in layout
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client --device laptop` shows the layout `bare`
- **WHEN** the user runs the command `/layout-use default`
- **THEN** the bottom row is the statusline
- **AND** `mu config show --device laptop` holds `layout = "default"`

#### Scenario: Save under a name
- **GIVEN** `mu client --device laptop` shows the layout `default`
- **WHEN** the user runs the command `/layout-save evening`
- **THEN** `clients/layouts/evening.toml` holds the lines of `default`

#### Scenario: A save over a built-in name
- **GIVEN** `mu client --device laptop` shows the layout `default`
- **WHEN** the user runs the command `/layout-save default`
- **THEN** the screen shows a warning line that contains `default`
- **AND** no file `clients/layouts/default.toml` exists

### Requirement: The name of a layout saved from a built-in layout
If the field `layout` is the choice in use, the new layout SHALL have the name of the device. If an entry of `[world-layouts]` is the choice in use, the name SHALL have three parts: the device name, then `.`, then the key of the entry. Each `/` of the key SHALL become `.`. If that name is not a good name of a layout file, the client SHALL NOT save. Such a name has more than 64 characters, is the name of a built-in layout, or is `.` or `..`. It SHALL show a notice that names `/layout-save`.

#### Scenario: A save from the built-in layout of one world
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user of `mu client --device laptop` runs the command `/block-hide tabs`
- **THEN** `clients/layouts/laptop.alpha.aria.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** the layout holds `quiet = ["sent"]`
- **AND** `mu config show --device laptop` holds `world-layouts."alpha/aria" = "laptop.alpha.aria"` with the source `clients/devices/laptop.toml`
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
`/layout-use-world <name>` SHALL set the entry of the current world in `[world-layouts]` of the device layer, and the client SHALL draw that layout. `/layout-forget` SHALL remove that entry. `layout-forget` SHALL take no argument. With no current world, and for an unknown name, each command SHALL give a notice and change nothing. If an entry is the choice in use, `/layout-use` SHALL also show a notice that names `/layout-forget`.

#### Scenario: A layout for this world
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `mu client --device laptop` shows the fake worlds `alpha/aria` and `beta/bryn` with the layout `default`, and `alpha/aria` is the current world
- **WHEN** the user runs the command `/layout-use-world bare`
- **THEN** row 1 shows no tab
- **AND** `mu config show --device laptop` holds `world-layouts."alpha/aria" = "bare"` with the source `clients/devices/laptop.toml`

#### Scenario: Remove the layout of this world
- **GIVEN** the client of the scenario "A layout for this world", after the command
- **WHEN** the user runs the command `/layout-forget`
- **THEN** row 1 shows `[alpha/aria]`
- **AND** `mu config show --device laptop` holds no line that starts with `world-layouts`

#### Scenario: No world in focus
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client --device laptop` on a server with no world
- **WHEN** the user runs the command `/layout-use-world bare`
- **THEN** the screen shows a warning line that contains `world`
- **AND** no file `clients/devices/laptop.toml` exists

#### Scenario: An unknown layout for this world
- **GIVEN** `mu client --device laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout-use-world gone`
- **THEN** the screen shows a warning line that contains `gone`
- **AND** no file `clients/devices/laptop.toml` exists

#### Scenario: The old command is unknown
- **GIVEN** `mu client --device laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout-here bare`
- **THEN** the screen shows a warning line that contains `layout-here`
- **AND** no file `clients/devices/laptop.toml` exists

#### Scenario: A use behind an entry
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client --device laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout-use default`
- **THEN** `mu config show --device laptop` holds `layout = "default"` with the source `clients/devices/laptop.toml`
- **AND** the screen shows a warning line that contains `/layout-forget`
- **AND** row 1 shows no tab

#### Scenario: The next layout of a world entry
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, the server holds only the layout file `bare`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client --device laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the entry `layout-next`
- **THEN** `mu config show --device laptop` holds `world-layouts."alpha/aria" = "bare"` and `layout = "default"`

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
While arrange mode is on, each key and each wheel step SHALL go to the arrange context, and not to the keymap of the panes. A key that the context binds SHALL run its entry. A key with modifiers and no binding of its own SHALL run the binding of the same key with no modifier. Every other key SHALL do nothing. The arrange entries SHALL NOT run as commands.

#### Scenario: An entry of the panes does nothing
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, `alpha/aria` is the current world, and arrange mode is on
- **WHEN** the user presses Ctrl+N, then Esc
- **THEN** `alpha/aria` is still the current world

#### Scenario: An arrange entry is no command
- **GIVEN** the client runs with the fake world `alpha/aria`, and arrange mode is off
- **WHEN** the user types `/arrange-save` and presses Enter
- **THEN** the screen shows a warning line
- **AND** the editor holds `/arrange-save`

### Requirement: The default keys of arrange mode
By default, the arrange context SHALL bind only these keys, and no wheel step:

- Enter to `arrange-save`, and Esc to `arrange-cancel`
- the letters `a` to `z` to `arrange-pick-1` to `arrange-pick-26`
- Up, Down, Left and Right to `arrange-above`, `arrange-below`, `arrange-left` and `arrange-right`
- `=` to `arrange-stack`, `>` to `arrange-grow`, and `<` to `arrange-shrink`
- `-` to `arrange-hide`, and `plus` to `arrange-add`
- Ctrl+Z to `editor-undo`, and Ctrl+C and Ctrl+D to `client-quit`

#### Scenario: Ctrl+C quits in arrange mode
- **GIVEN** no text waits for the server, and arrange mode is on
- **WHEN** the user presses Ctrl+C
- **THEN** the client still runs, and arrange mode is still on
- **WHEN** the user presses Ctrl+C again
- **THEN** the client quits

#### Scenario: Ctrl+D quits in arrange mode
- **GIVEN** no text waits for the server, and arrange mode is on
- **WHEN** the user presses Ctrl+D two times
- **THEN** the client quits

#### Scenario: Another key cancels a quit in arrange mode
- **GIVEN** no text waits for the server, arrange mode is on, and the user pressed Ctrl+C
- **WHEN** the user presses Tab, then Ctrl+C
- **THEN** the client still runs
- **WHEN** the user presses Ctrl+Z, then Ctrl+C
- **THEN** the client still runs

#### Scenario: The wheel does nothing in arrange mode
- **GIVEN** the layout `default` is in use, the output scrolled back, and arrange mode is on
- **WHEN** the user turns the wheel down one step
- **THEN** the output shows the same rows

### Requirement: The marks and the last row show the keys of the arrange keymap
The mark of the block in slot N, in the order of the screen, SHALL be the first key bound to `arrange-pick-N`. The mark SHALL be the key name in uppercase, such as `A` or `F2`. A block whose slot has no key SHALL show no mark. The last row SHALL name each key of the mode by its key name.

#### Scenario: A rebound pick key moves the mark
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"f2" = "arrange-pick-2"` and `"b" = "none"`, and the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the output shows `F2`

#### Scenario: The last row follows a rebind
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"s" = "arrange-save"` and `"enter" = "none"`, and the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the last row contains `s save`
- **AND** the last row does not contain `enter`

### Requirement: The output-set command changes the table of an output
`/output-set <id> show <patterns>`, `omit <patterns>` and `worlds <value>` SHALL change one field of the table of `<id>`, show the result at once and save it as `/block-place` does. `/output-set <id>` SHALL print the table. `show` with no pattern SHALL give the default, and `omit` with none SHALL empty the list. A change that the layout rules refuse, or an id with no output on the screen and no table, SHALL change nothing and give a warning.

#### Scenario: Name the streams of a new pane
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/block-place output as comms right of main` and `/output-set comms show chan-*, pages`
- **THEN** `/output-set comms` shows `show = ["chan-*", "pages"]`
- **AND** the layout of the device holds that table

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
- **GIVEN** `mu client --device laptop` shows the player layout `mine` with the lines `output`, `tabs above main` and `editor below main`, and then the user writes only `output` and `editor below main` to the file and runs no reload
- **WHEN** the user of the client runs the command `/block-place output as side right of main`
- **THEN** the screen shows a warning that contains `the layout mine changed on the server first`
- **AND** the screen shows no tabs and no pane `side`, and the file holds the two lines of the user

#### Scenario: The change again
- **GIVEN** the client of the scenario "A hand edit came first", after the screen shows no tabs
- **WHEN** the user runs the same command again
- **THEN** the file holds the two lines of the user and the line `output as side right of main`

#### Scenario: The layout is gone
- **GIVEN** `mu client --device laptop` shows the player layout `mine`, and then the user deletes its file and runs no reload
- **WHEN** the user of the client runs the command `/block-hide tabs`
- **THEN** the screen shows a warning that contains `mine`, and the layout `default`
- **AND** the file does not exist

### Requirement: A new layout with a taken name waits for a confirmation
IF a save makes a new layout, and a layout with that name exists on the server, THEN the server SHALL keep that layout and the choice of the device. The client SHALL put its layouts back, and SHALL show the warning `a layout named <name> exists. Do the same again to replace it, or use /layout-save <name>`. This SHALL hold for a change of a built-in layout, and for `/layout-save` with a name that is not the one of the layout on the screen.

#### Scenario: A change of a built-in layout
- **GIVEN** `clients/layouts/laptop.toml` holds the lines `output` and `editor below main`, and `mu client --device laptop` shows the layout `default`
- **WHEN** the user runs the command `/block-hide tabs`
- **THEN** the screen shows the tabs, and a warning that contains `a layout named laptop exists`
- **AND** `clients/layouts/laptop.toml` still holds its two lines, and no file `clients/devices/laptop.toml` exists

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
- **WHEN** the user presses Enter
- **THEN** arrange mode is off, the layout `default` holds its own lines, and the warning names `laptop`

### Requirement: The same save again replaces the layout
WHEN the next save after that warning has the same name, the same content and the same choice, the client SHALL replace the layout that exists. IF another save or another choice of a layout comes between the two, THEN the next save SHALL wait for a confirmation again. IF the layout that exists changed after the warning, THEN the server SHALL keep it, and the warning SHALL come again.

#### Scenario: The same change again
- **GIVEN** the client warned that the layout `laptop` exists, after the command `/block-hide tabs` on the layout `default`
- **WHEN** the user runs the command `/block-hide tabs` again
- **THEN** `clients/layouts/laptop.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** `mu config show --device laptop` holds `layout = "laptop"`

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
The value of `/output-set <id> worlds` SHALL be a list of patterns, split by spaces or commas, `all` for the list `["*"]`, or `current`, which removes the field. With no value, the command SHALL change nothing and give a warning that names `worlds`.

#### Scenario: A list of worlds
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/block-place output as comms right of main` and `/output-set comms worlds alpha/*, beta/bryn`
- **THEN** `/output-set comms` shows `worlds = ["alpha/*", "beta/bryn"]`
- **AND** the layout of the device holds that table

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
`/output-set <id> group <value>` SHALL change the field `group` of the table of `<id>`, show the result at once and save it as `/block-place` does. The value SHALL be `stream`, `player` or `none`, and `none` SHALL remove the field. IF the value is missing or another text, THEN the command SHALL change nothing and give a warning that contains `group`.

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

### Requirement: The entry tab-next shows the next tab
The entry `tab-next` SHALL show the next tab of the first pane on the screen whose block in front has a `group`, in the order of the lines of the plan, and after the last tab the tab `all`. WHILE no pane on the screen has a block in front with a `group`, `tab-next` SHALL change nothing and give a warning that contains `no tabs`.

#### Scenario: Step through the tabs
- **GIVEN** the current world is the fake world `alpha/aria`, its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi` and `[Weather] Rain`
- **WHEN** the user runs `/tab-next` three times
- **THEN** the title row of `comms` shows `[comms] | all [chan-public] chan-weather`, then `[comms] | all chan-public [chan-weather]`, then `[comms] | [all] chan-public chan-weather`

#### Scenario: Two panes with a group
- **GIVEN** the current world is the fake world `alpha/aria`, and its layout holds the lines `output`, `editor below main`, `output as comms right of main` and `output as pages below comms`, with `[outputs.comms]` `show = ["chan-*"]` and `group = "stream"`, and `[outputs.pages]` `show = ["pages"]` and `group = "player"`, and the game sent `[Public] Bob: hi` and `Bob pages: hi`
- **WHEN** the user runs `/tab-next`
- **THEN** the title row of `comms` shows `[comms] | all [chan-public]`, and the title row of `pages` shows `[pages] | [all] Bob`

#### Scenario: No pane with a group
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/tab-next`
- **THEN** the screen shows a warning line that contains `no tabs`
