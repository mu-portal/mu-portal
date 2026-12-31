# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
