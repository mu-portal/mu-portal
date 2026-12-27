## MODIFIED Requirements

### Requirement: The block commands hide and resize a block
`/block-hide <block>` SHALL take the block off the screen, and the other blocks SHALL take its room. It SHALL refuse the last editor of the layout with a notice. If the hidden editor had the input focus, the first editor of the plan SHALL get it. `/block-size <block> <size>` SHALL set the size on the line of the block, and a size of `fill` SHALL remove it. For the block of the first line, it SHALL change nothing, and SHALL show a notice that names the blocks beside it that take a size.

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

### Requirement: The output-set command changes the table of an output
`/output-set <block> show <patterns>`, `omit <patterns>` and `worlds <value>` SHALL change one field of the table of `<block>`, show the result at once and save it as `/block-place` does. `/output-set <block>` SHALL print the table. `show` with no pattern SHALL give the default, and `omit` with none SHALL empty the list. A change that the layout rules refuse, or a name with no output on the screen and no table, SHALL change nothing and give a warning.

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

### Requirement: The output-set command takes a list of worlds
The value of `/output-set <block> worlds` SHALL be a list of patterns, split by spaces or commas, `all` for the list `["*"]`, or `current`, which removes the field. With no value, the command SHALL change nothing and give a warning that names `worlds`.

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

### Requirement: The last row of arrange mode names the state and its keys
WHILE arrange mode is on, the last row SHALL hold a label, then parts of keys and a word, joined by ` · `. With no pick: `ARRANGE` and the layout name; `mark pick`, add, save as, save, cancel. With a picked block of the screen: its mark and name; move, `mark onto`, name, shows (outputs only), size, hide, drop. With a second block: both blocks; side, stack, drop.

#### Scenario: The row with no pick
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the last row is ` ARRANGE default  mark pick · + add · w save as · ctrl+s save · esc cancel`

#### Scenario: The row of a pick
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `c`
- **THEN** the last row is ` C notices  h/j/k/l move · , name · . shows · </> size · - hide · esc drop`

#### Scenario: The row of a second block
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `d` and `b`
- **THEN** the last row is ` D editor → B main  h/j/k/l side · = stack · esc drop`

#### Scenario: A removed movement letter
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"h" = "none"`, the layout `default` is in use, and arrange mode is on
- **WHEN** the user presses `a`
- **THEN** the last row contains `left/j/k/l move`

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
