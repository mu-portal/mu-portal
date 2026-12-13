# Spec Delta

## ADDED Requirements

### Requirement: The output command changes the table of an output
`/output <id> show <patterns>`, `omit <patterns>` and `worlds all` or `worlds focus` SHALL change one field of the table of `<id>`, show the result at once and save it as `/place` does. `/output <id>` SHALL print the table. `show` with no pattern SHALL give the default, and `omit` with none SHALL empty the list. A change that the layout rules refuse, or an id with no output on the screen and no table, SHALL change nothing and give a warning.

#### Scenario: Name the streams of a new pane
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/place output as comms right of main` and `/output comms show chan-*, pages`
- **THEN** `/output comms` shows `show = ["chan-*", "pages"]`
- **AND** the layout of the device holds that table

#### Scenario: Back to the default
- **GIVEN** the table `comms` has `show = ["chan-*"]` and `omit = ["chan-ooc"]`, and `comms` is on the screen
- **WHEN** the user runs `/output comms show` and `/output comms omit`
- **THEN** the layout holds no table `comms`

#### Scenario: An id with no output
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/output comm show chan-*`
- **THEN** the screen shows a warning line that contains `comm`
- **AND** the layout does not change

#### Scenario: A mistyped id from the command line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and a server serves that directory
- **WHEN** the user runs `mu layout output mine comm --show 'chan-*'`
- **THEN** the exit status is 1, and stderr contains `comm`
- **AND** the file holds no table

#### Scenario: A refused change
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/output main omit notices`
- **THEN** the screen shows a warning line that contains `notices`
- **AND** the layout does not change

#### Scenario: A bad pattern
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/output main omit !pages`
- **THEN** the screen shows a warning line that contains `!pages`
- **AND** the layout does not change

### Requirement: The quiet command changes the quiet streams
`/quiet <patterns>` SHALL set the quiet streams of the layout on the screen and save them as `/place` does. `/quiet` SHALL print them, and `/quiet -` SHALL empty the list.

#### Scenario: Set the quiet streams
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs `/quiet sent chan-*`
- **THEN** `/quiet` prints `quiet = ["sent", "chan-*"]`

#### Scenario: No quiet stream
- **GIVEN** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs `/quiet -`, types `hello` and presses Enter
- **THEN** the pane of `main` shows one warning line that contains `sent` and `alpha/aria`

## MODIFIED Requirements

### Requirement: The place command puts a block on the screen
The command `/place <sentence>` SHALL take one placement sentence that is not a first line. If the block is on the screen, the command SHALL move it. If not, the command SHALL add it after the last line of the plan. The screen SHALL show the result at once. A bad sentence SHALL change nothing, and SHALL show a notice with the reason.

#### Scenario: Add the notices
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/place output as notices right of main, 30%`
- **THEN** the screen shows a divider, and the right pane shows `[notices]`
- **AND** the plan holds `output as notices right of main, 30%` as line 5

#### Scenario: Move the tabs
- **GIVEN** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/place tabs below main`
- **THEN** the row that shows `[alpha/aria]` is between the output and the editor, with a rule above it and a rule below it

#### Scenario: A bad sentence
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/place spawns right of main`
- **THEN** the screen shows a warning line that contains `spawns`
- **AND** the layout does not change

#### Scenario: A sentence names no stream
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/place output as comms showing chan-* right of main`
- **THEN** the screen shows a warning line that contains `showing`
- **AND** the layout does not change

#### Scenario: A quiet line is no placement sentence
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/place quiet chan-*`
- **THEN** the screen shows a warning line that contains `quiet`
- **AND** the layout does not change

### Requirement: The pane commands hide and resize a block
`/pane hide <id>` SHALL take the block off the screen, and the other blocks SHALL take its room. It SHALL refuse the last editor of the layout with a notice. If the hidden editor had the input focus, the first editor of the plan SHALL get it. `/pane size <id> <size>` SHALL set the size on the line of the block, and a size of `fill` SHALL remove it. For the block of the first line, it SHALL change nothing, and SHALL show a notice that names the blocks beside it that take a size.

#### Scenario: Hide the tabs
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/pane hide tabs`
- **THEN** row 1 shows the output

#### Scenario: The editor stays
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/pane hide editor`
- **THEN** the screen shows a warning line that contains `editor`
- **AND** the editor still shows

#### Scenario: Hide a second editor
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `editor as scratch right of editor` and `scratch` has the input focus
- **WHEN** the user runs the command `/pane hide scratch` and types `x`
- **THEN** one editor shows, and it holds `x`

#### Scenario: Resize the notices
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, in a terminal of 80 columns
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user runs the command `/pane size notices 50%`
- **THEN** the divider is in column 40

#### Scenario: A size of the first block
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user runs the command `/pane size main 60%`
- **THEN** the layout does not change
- **AND** the screen shows a warning line that contains `notices`

### Requirement: The plan commands list and edit the lines
`/layout plan` SHALL show each line of the plan with its number and the id of its block. `/layout insert <number> <sentence>` SHALL put a new line at that number, and the lines from there SHALL move down. `/layout delete <line>` SHALL remove a line. `/layout edit <line> <sentence>` SHALL replace a line. A line SHALL be named by its number or by the id of its block. If the new plan is bad, the command SHALL change nothing, and SHALL show the reason with the number of the bad line.

#### Scenario: List the plan
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/layout plan`
- **THEN** the screen shows `1. output`, `2. tabs above main`, `3. editor below main`, `4. statusline below editor` and then `quiet = ["sent"]`

#### Scenario: The plan shows the quiet streams and the tables
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, with `quiet = ["sent"]` and `[outputs.main]` `omit = ["pages"]`
- **WHEN** the user runs the command `/layout plan`
- **THEN** the screen shows the two numbered lines, then `quiet = ["sent"]`, `[outputs.main]` and `omit = ["pages"]`

#### Scenario: Insert in the middle
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `statusline below editor`
- **WHEN** the user runs the command `/layout insert 3 output as notices right of main`
- **THEN** the plan holds `output as notices right of main` as line 3, and `statusline below editor` as line 4
- **AND** the notices are beside the output only, and the editor takes the whole width

#### Scenario: Edit a line by its id
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **WHEN** the user runs the command `/layout edit notices output as notices left of main, 20%`
- **THEN** the notices are left of the output
- **AND** each other line of the plan is as before

#### Scenario: Delete a line that others need
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/layout delete 1`
- **THEN** the layout does not change
- **AND** the screen shows a warning line that contains `line 2` and `main`

### Requirement: A change keeps the other lines of the plan
A change from `/place`, `/pane`, the mouse or arrange mode asks for one screen. It SHALL change only the line of its block, if that plan gives the screen. A line of a moved block SHALL go to the end of the plan if its new anchor comes later. If no such plan exists, mu SHALL write the whole plan again from the screen, and the client SHALL show a notice that the lines changed. Each of these changes SHALL keep the quiet streams and the tables.

#### Scenario: Arrange mode writes the plan again
- **GIVEN** the layout in use holds the lines `output`, `output as notices right of main`, `tabs above notices` and `editor at bottom`, and arrange mode is on
- **WHEN** the user picks `notices`, presses `-` and then Enter
- **THEN** the plan holds no `notices`, and the client shows a notice that contains `plan`

#### Scenario: A resize changes one line
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user runs the command `/pane size notices 40%`
- **THEN** line 5 of the plan is `output as notices right of main, 40%`, and lines 1 to 4 are as before

#### Scenario: A hide of an anchor writes the plan again
- **GIVEN** the layout in use holds the lines `output`, `output as notices right of main`, `tabs above notices` and `editor at bottom`
- **WHEN** the user runs the command `/pane hide notices`
- **THEN** the screen shows the tabs, the output and the editor, and no notices
- **AND** the screen shows an info line that contains `plan`

#### Scenario: A rewrite keeps the quiet line
- **GIVEN** the layout in use holds the lines `output`, `output as notices right of main`, `tabs above notices` and `editor at bottom`, with `[outputs.notices]` `show = ["notices", "pages"]` and `quiet = ["sent"]`
- **WHEN** the user runs the command `/pane hide notices`
- **THEN** the screen shows an info line that contains `plan`
- **AND** `/layout plan` shows `quiet = ["sent"]` and `[outputs.notices]`

#### Scenario: A moved block goes before the quiet line
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, with `quiet = ["sent"]`
- **WHEN** the user runs the command `/place editor below notices`
- **THEN** the plan holds `editor below notices` as line 3
- **AND** `/quiet` prints `quiet = ["sent"]`

### Requirement: A drag of a divider resizes two panes
A press of the left button on a divider, then a drag left or right, SHALL move the divider with the mouse. The two panes SHALL change at each report of the mouse. Neither pane SHALL get smaller than 10 columns. At the release, the size of the placed block beside the divider SHALL be a whole percent of its split. A drag that starts on a divider SHALL select no text.

#### Scenario: A drag to the left
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, in a terminal of 80 columns and 24 rows
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user presses the left button on the divider, drags to column 40 and releases
- **THEN** the divider is in column 40
- **AND** `mu layout show` of the layout in use holds `output as notices right of main, 50%`

#### Scenario: A drag past the smallest pane
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, in a terminal of 80 columns
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user drags the divider to column 78 and releases
- **THEN** the pane of `notices` is 10 columns wide

### Requirement: A drag inside a pane still selects text
Outside arrange mode, a drag that starts inside a pane of `output`, below its title row, SHALL select text as before.

#### Scenario: A selection beside a divider
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and the fake world `alpha/aria` sent `Welcome, aria.`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user drags over `Welcome` in the pane of `main` and releases
- **THEN** the clipboard write holds `Welcome`
- **AND** the divider did not move

### Requirement: Each finished change saves the layout
The client SHALL save the layout after each of these: a command that changed it, the release of a drag that resized a pane, and Enter in arrange mode. A command or a drag that leaves the plan as it was SHALL save nothing. If the layout on the screen is a player layout, the save SHALL replace it. If it is built in, the save SHALL write a new layout, and SHALL set the choice in use to that layout in the device layer.

#### Scenario: A command that changes nothing
- **GIVEN** the layout `default` is in use on the device `laptop`
- **WHEN** the user runs the command `/place tabs above main`
- **THEN** the client asks the server for no save, and the layout in use is still `default`

#### Scenario: A drag back to its start
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%` as the player layout `mine`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user drags the divider 10 columns to the left and back to its start, and releases
- **THEN** the client asks the server for no save, and the plan holds the same five lines

#### Scenario: A save from a built-in layout
- **GIVEN** `clients/` holds no layout, and `mu client --device laptop` shows the layout `default`
- **WHEN** the user runs the command `/pane hide tabs`
- **THEN** `clients/layouts/laptop.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** the layout holds `quiet = ["sent"]`
- **AND** `mu config show --device laptop` holds `layout = "laptop"` with the source `clients/devices/laptop.toml`

#### Scenario: A save to a player layout
- **GIVEN** `clients/global.toml` holds `layout = "mine"`, and `clients/layouts/mine.toml` holds the lines `output` and `editor below main`
- **WHEN** the user of `mu client --device laptop` runs the command `/place tabs at top`
- **THEN** `clients/layouts/mine.toml` holds three lines, and the last is `tabs at top`
- **AND** no file `clients/devices/laptop.toml` exists

#### Scenario: A second client gets the change
- **GIVEN** two clients show the player layout `mine`
- **WHEN** the user of the first client runs the command `/pane hide tabs`
- **THEN** the second client shows no tabs

### Requirement: A new configuration ends an edit of the layout
Arrange mode and a drag of a border SHALL end with no save when the client takes a configuration with a new revision, when a save fails, when the focus moves to another world, and when the screen goes under 40 columns or under 8 rows. After a move of the focus, the layout from before the edit SHALL be back under that world. The client SHALL show a line that names what ended the edit, and after a small screen it SHALL show that line at the first frame that is big enough again.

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
- **WHEN** the entry `focus-next` runs
- **THEN** arrange mode is off, the layout holds the tabs again, and a notice contains `the focus moved`

#### Scenario: A focus move ends a drag
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%` as the player layout `mine`, and the user holds a drag of the divider 10 columns to the left
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user runs the command `/focus beta/bryn`, and then moves and releases the mouse
- **THEN** the plan holds the same five lines, the client asks the server for no save, and the pane of `notices` shows a line that contains `the drag ended`

#### Scenario: A small screen ends arrange mode
- **GIVEN** the layout `mine` is in use in a terminal of 80 columns and 24 rows, and arrange mode is on with a block picked
- **WHEN** the terminal becomes 30 columns and 24 rows, and then 80 columns and 24 rows
- **THEN** arrange mode is off, the layout `mine` holds the lines that it held before arrange mode, and a notice contains `the screen was too small`

### Requirement: The name of a layout saved from a built-in layout
If the field `layout` is the choice in use, the new layout SHALL have the name of the device. If an entry of `[world-layouts]` is the choice in use, the name SHALL have three parts: the device name, then `.`, then the key of the entry. Each `/` of the key SHALL become `.`. If that name is not a good name of a layout file, the client SHALL NOT save. Such a name has more than 64 characters, is the name of a built-in layout, or is `.` or `..`. It SHALL show a notice that names `/layout save`.

#### Scenario: A save from the built-in layout of one world
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user of `mu client --device laptop` runs the command `/pane hide tabs`
- **THEN** `clients/layouts/laptop.alpha.aria.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** the layout holds `quiet = ["sent"]`
- **AND** `mu config show --device laptop` holds `world-layouts."alpha/aria" = "laptop.alpha.aria"` with the source `clients/devices/laptop.toml`
- **AND** it holds `layout = "default"` with the source `default`

#### Scenario: The other world keeps its layout
- **GIVEN** the client of the scenario "A save from the built-in layout of one world", after the command
- **WHEN** the user runs the entry `focus-next`
- **THEN** row 1 shows the tab `[beta/bryn]`

#### Scenario: A name that is too long
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, and the device name of the client has 60 characters
- **WHEN** the user runs the command `/pane hide tabs`
- **THEN** the screen shows no tabs, and a warning line that contains `/layout save`
- **AND** the directory `clients/layouts` holds no file

#### Scenario: A device with a built-in name
- **GIVEN** the device name of the client is `default`, and the client shows the layout `default`
- **WHEN** the user runs the command `/pane hide tabs`
- **THEN** the screen shows no tabs, and a warning line that contains `/layout save`
- **AND** the directory `clients/layouts` holds no file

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

## REMOVED Requirements

### Requirement: The plan commands take the quiet line
**Reason**: `quiet` is no line of a plan.
**Migration**: Use `/quiet` or `mu layout quiet`.
