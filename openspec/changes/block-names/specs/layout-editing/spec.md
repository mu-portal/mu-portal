# Spec Delta

## REMOVED Requirements

### Requirement: Enter saves and Esc restores
**Reason**: The default key of `arrange-save` is Ctrl+S, because Enter now accepts a text line.
**Migration**: The requirement "The save key saves and Esc restores".

### Requirement: A border moves in arrange mode
**Reason**: Its scenarios named Enter as the save key.
**Migration**: The requirement "A border can move in arrange mode".

## ADDED Requirements

### Requirement: The block-rename command renames a block
WHEN the user runs `/block-rename <id> <name>` for a block on the screen, the client SHALL give the block that name on its line and in each anchor that names it, move its table to the name, keep the order of the lines, and save the layout. It SHALL change no stream, no line rule and no other layout.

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
WHEN an output with no `show` is renamed, the client SHALL leave `show` unset if the old name is `main-` and a number. Otherwise it SHALL write `show` with the old name, and for the old name `main` with `main` and `notices`.

#### Scenario: A name that mu gave
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as main-2 right of main`
- **WHEN** the user runs `/block-rename main-2 pages`
- **THEN** `/plan-show` shows no `show` for `pages`
- **AND** a page of the current world shows in the pane of `pages`

#### Scenario: A name that the player chose
- **GIVEN** the layout in use holds the lines `output` and `output as notices right of main`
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

### Requirement: A bad or taken name renames nothing
IF the new name is not a good block id, or another block on the screen has it, or the layout rules refuse the result, THEN the rename SHALL change nothing and SHALL show the reason. A new name that is the old name, also in another case, SHALL change nothing with no notice.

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
In arrange mode, with an output picked, `arrange-show`, with the default key `.`, SHALL open a text line that starts with the patterns of its `show`. An accepted text SHALL set `show` as `/output-set <id> show` does, as one step of the undo list. With another block picked, the last row SHALL say that the block shows no streams.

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
The text line of `arrange-show` SHALL list the names of the streams of the lines that the client got, at most 64, those seen last, with no internal stream. `completion-accept` SHALL complete the last pattern of the text from that list.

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

### Requirement: The text line of arrange mode takes the text keys
WHILE a text line of arrange mode is open, each key that types a character SHALL add it to the line, and the editor entries of `[keys]` SHALL edit it. `editor-send`, with the default key Enter, SHALL accept it. `arrange-save` SHALL accept it and then save. `arrange-cancel` SHALL close only the line. No key SHALL reach an editor.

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

### Requirement: A placed new block stays picked
WHEN arrange mode places a block that was not on the screen, that block SHALL stay picked. WHILE a new block is picked and not yet placed, `arrange-rename` and `arrange-show` SHALL open no line, and the last row SHALL say to place the block first.

#### Scenario: Add and name
- **GIVEN** the layout `default` is in use, and arrange mode is on
- **WHEN** the user presses `+`, the letter of `output`, `b` and `l`
- **THEN** the last row names `main-2` as the picked block

#### Scenario: Name before the place
- **GIVEN** a new output is picked from the list of `+`
- **WHEN** the user presses `,`
- **THEN** no text line opens, and the last row contains `place`

### Requirement: The last row names the layout
The last row of arrange mode SHALL show the name of the layout on the screen after `ARRANGE`. On a screen too narrow for it, the row SHALL drop the name before the parts of save and cancel.

#### Scenario: The built-in layout
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the last row starts with `ARRANGE default`

#### Scenario: A narrow screen
- **GIVEN** a layout with a name of 64 characters is in use, in a terminal of 40 columns
- **WHEN** the user presses Alt+L
- **THEN** the last row holds `ctrl+s` and `esc`

### Requirement: Arrange mode saves the layout under a new name
In arrange mode, `arrange-save-as`, with the default key `w`, SHALL open a text line for a layout name. An accepted name SHALL save the layout on the screen as `/layout-save <name>` does and end the mode. IF the name is bad or built in, THEN the line SHALL stay open with the reason.

#### Scenario: Save as
- **GIVEN** the layout `default` is in use on the device `laptop`, arrange mode is on, and the user hid the tabs
- **WHEN** the user presses `w`, types `evening` and presses Enter
- **THEN** arrange mode is off, and `clients/layouts/evening.toml` holds three lines

#### Scenario: A built-in name
- **GIVEN** arrange mode is on
- **WHEN** the user presses `w`, types `default` and presses Enter
- **THEN** the last row contains `default`, and the line is still open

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

## MODIFIED Requirements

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

### Requirement: Each finished change saves the layout
The client SHALL save the layout after each of these: a command that changed it, the release of a drag that resized a pane, and `arrange-save` in arrange mode. A command or a drag that leaves the plan as it was SHALL save nothing. If the layout on the screen is a player layout, the save SHALL replace it. If it is built in, the save SHALL write a new layout if its name is free, and SHALL set the choice in use to that layout in the device layer.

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

### Requirement: The default keys of arrange mode
By default, the arrange context SHALL bind only these keys, and no wheel step:

- Ctrl+S to `arrange-save`, and Esc to `arrange-cancel`
- `,` to `arrange-rename`, `.` to `arrange-show` and `w` to `arrange-save-as`
- `h` and Left to `arrange-left`, `j` and Down to `arrange-below`, `k` and Up to `arrange-above`, `l` and Right to `arrange-right`
- the letters of the default marks, from `a` to `z` without `h`, `j`, `k`, `l` and `w`, to pick entries
- `=`, `>`, `<`, `-` and `plus` to `arrange-stack`, `arrange-grow`, `arrange-shrink`, `arrange-hide` and `arrange-add`
- Ctrl+Z to `editor-undo`, Ctrl+C and Ctrl+D to `client-quit`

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
