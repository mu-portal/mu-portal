# client-layout Specification

## Purpose

Defines the layout of the terminal client: its blocks, panes, splits and stacks, the placement sentences that write it, the built-in layouts, and how the client draws it. Also defines the `[tabs]` label of the world tabs.

## Requirements

### Requirement: The blocks of the screen
The blocks SHALL be `tabs`, `output`, `editor` and `statusline`. `tabs` shows the row of world tabs. `output` shows lines of text. `editor` takes typed text. A layout SHALL hold `editor` one to four times, `output` one to eight times, and each other block at most once. A block that the layout does not hold SHALL NOT show, and the keys and commands SHALL work the same without it.

#### Scenario: No tabs
- **GIVEN** the layout in use holds the lines `output` and `editor below main`
- **AND** a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`, presses Alt+Right, types `hi` and presses Enter
- **THEN** the screen shows no row with `alpha/aria`
- **AND** the server records a player event `hi` for `beta/bryn`

#### Scenario: The editor alone
- **GIVEN** `clients/layouts/mine.toml` holds the line `editor`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

#### Scenario: Nine outputs
- **GIVEN** `clients/layouts/mine.toml` holds `editor` and nine lines that each place an `output` with its own name
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `output`

### Requirement: An output shows the lines of its name
Each line of text SHALL have one or more streams. The client SHALL take the streams of a line of a world from its event. The notices of the client SHALL be in the stream `notices`. An `output` with no `show` in its table SHALL show the stream with the same name as its name. The output `main` with no `show` SHALL show the streams `main` and `notices`. It SHALL NOT show the stream `sent` of the echo.

#### Scenario: One output shows the notices too
- **GIVEN** the layout `default` is in use, and the current world is the fake world `alpha/aria`
- **WHEN** the user runs the command `/world-switch nowhere/nobody`
- **THEN** the pane of `main` shows `Welcome, aria.` and a warning line

#### Scenario: An output for the notices
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **AND** the current world is the fake world `alpha/aria`
- **WHEN** the user runs the command `/world-switch nowhere/nobody`
- **THEN** the pane of `notices` shows a warning line
- **AND** the pane of `main` shows `Welcome, aria.` and no notice line

#### Scenario: An output with no stream yet
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as channels right of main`
- **WHEN** the client draws the screen
- **THEN** the pane of `channels` shows its title row and no other line

#### Scenario: The main output shows no echo
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the pane of `main` shows no row that starts with `> `

### Requirement: At most one output is the main output
A layout SHALL hold at most one `output` with the name `main`, and a layout with none SHALL be good. A line `output` with no `as` SHALL make the block `main`, so each other `output` SHALL set its own name with `as`. The name `main` SHALL give the block no other role than its default `show`, and than the pane of a world that the requirement "The pane of a world" gives it.

#### Scenario: The main output is not the first output line
- **GIVEN** a layout holds the lines `editor`, `output as notices above editor` and `output left of notices`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]` and `quiet = ["sent"]`
- **WHEN** a world sends the line `A line.`, and the user runs the command `/world-switch nowhere/nobody`
- **THEN** the pane of `main` shows `A line.`, and the pane of `notices` shows a warning line

#### Scenario: No main output
- **GIVEN** `clients/layouts/side.toml` holds `place` with the lines `output as side` and `editor below side`, and `[outputs.side]` with `show = ["pages", "chan-*", "notices"]`
- **WHEN** the user runs `mu layout plan-show side`
- **THEN** the exit status is 0, and stdout holds `1. output as side` and `2. editor below side`

#### Scenario: No main output and no output of the notices
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `output as side above editor`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

#### Scenario: A second main output
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as main right of editor`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3` and `main`

#### Scenario: A second screen with no main
- **GIVEN** `clients/layouts/side.toml` holds `place` with the lines `output as side` and `editor below side`, `quiet = ["*"]`, and `[outputs.side]` with `show = ["pages", "chan-*", "notices"]`
- **AND** `clients/devices/<id of side>.toml` holds `layout = "side"`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` on the device `side` in a terminal of 80 columns and 24 rows, the world `alpha/aria` sends `Welcome, aria.` in the stream `main`, and then the line `Hi there.` in the stream `pages`
- **THEN** the pane of `side` shows `Hi there.`
- **AND** no row shows `Welcome, aria.`, and no row shows a warning line
- **AND** row 24 is the editor

#### Scenario: The default layout keeps main
- **GIVEN** the configuration directory of the server holds no `clients` directory, and a server serves it
- **WHEN** the user runs `mu layout plan-show default`
- **THEN** stdout holds `1. output`, `2. tabs above main`, `3. editor below main` and `4. statusline below editor`, and `quiet = ["sent"]`

#### Scenario: The table of main with all worlds in a layout with no main
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output as notices` and `editor below notices`, and `[outputs.main]` with `worlds = ["*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.main` and `worlds`

### Requirement: A line stays in the output where it arrived
At the arrival of a line, the client SHALL put it into each `output` that shows one of its streams at that time. The client SHALL use the outputs for the world of the line. A later change of the layout SHALL NOT move the line. Each notice, except one of line-notifications, SHALL be a line of the stream `notices` for the current world. The notice of a line that the server refused SHALL be a line of the stream `notices` for the world of that line, and SHALL come back after a Reset.

#### Scenario: A refused line goes to the notices
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor`, `output as notices right of main, 30%` and `alpha/aria` is the current world
- **AND** the layout also has the table `outputs.main` with `show = ["main"]` and `quiet = ["sent"]`
- **WHEN** the user sends the line `hi`, and the server refuses it with the reason `down`
- **THEN** the last line of the pane of `notices` is the warning line `down`
- **AND** the pane of `main` shows no notice line

#### Scenario: A refused line of a world that lost the focus
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor`, `output as notices right of main, 30%` and `alpha/aria` is the current world
- **AND** the layout also has the table `outputs.main` with `show = ["main"]` and `quiet = ["sent"]`
- **WHEN** the user sends the line `hi`, runs the command `/world-switch beta/bryn`, and the server then refuses the line with the reason `down`
- **THEN** no pane shows a notice line
- **AND** after the command `/world-switch alpha/aria`, the last line of the pane of `notices` is the warning line `down`

#### Scenario: A refused line after a Reset
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor`, `output as notices right of main, 30%` and `alpha/aria` is the current world
- **AND** the layout also has the table `outputs.main` with `show = ["main"]` and `quiet = ["sent"]`
- **WHEN** the server refuses a line of `alpha/aria` with the reason `down`, and then sends a Reset
- **THEN** the pane of `notices` shows the warning line `down` one time

#### Scenario: A line with no world goes to the notices
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and the server has no world
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `notices` shows a warning line, and the pane of `main` shows none

#### Scenario: A notice shows under the world in focus only
- **GIVEN** the layout `default` is in use, a server has the fake worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` is the current world
- **WHEN** the user runs the command `/world-switch nowhere/nobody`, and then the entry `world-next`
- **THEN** the pane of `main` shows `Welcome, bryn.` and no line that contains `nowhere/nobody`

#### Scenario: An output that comes later starts with new lines
- **GIVEN** the layout `default` is in use, the current world is the fake world `alpha/aria`, and the user ran the command `/world-switch nowhere/nobody`
- **WHEN** the user runs the command `/block-place output as notices right of main`
- **THEN** the pane of `notices` shows its title row and no other line
- **AND** the pane of `main` shows a warning line that contains `nowhere/nobody`

### Requirement: A layout can hold several editors
Each `editor` after the first SHALL set its own name with `as`. Each editor SHALL keep its own text for each world, and one more text while there is no current world. A key that sends SHALL send the text of the editor with the input focus to its target, and SHALL clear only that editor. The target of an editor with no binding is the current world. The editors of a world with no binding SHALL share the input history of that world.

#### Scenario: Two editors keep two texts
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`
- **AND** the current world is the fake world `alpha/aria`
- **WHEN** the user types `one`, presses Alt+E, and types `two`
- **THEN** the left editor holds `one`, and the right editor holds `two`

#### Scenario: Enter sends the editor with the input focus
- **GIVEN** the layout of the scenario "Two editors keep two texts", the editor `editor` holds `one`, and `scratch` holds `two` and has the input focus
- **WHEN** the user presses Enter
- **THEN** the server records a player event `two` for `alpha/aria`
- **AND** the left editor still holds `one`, and the right editor is empty

#### Scenario: One text for each world
- **GIVEN** the layout of the scenario "Two editors keep two texts", the fake worlds `alpha/aria` and `beta/bryn`, and `scratch` holds `two` for `alpha/aria`
- **WHEN** the user presses Alt+Right
- **THEN** the editor `scratch` is empty
- **WHEN** the user presses Alt+Left
- **THEN** the editor `scratch` holds `two`

#### Scenario: A second editor with no id
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `editor above editor`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 2` and `editor`

#### Scenario: Five editors
- **GIVEN** `clients/layouts/mine.toml` holds `editor` and four more lines that each place an editor with its own name
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `editor`

### Requirement: One editor has the input focus
Typed text and each entry that edits or sends SHALL go to the editor with the input focus. At the start, and after a new layout, the first editor of the plan SHALL have it. The entry `editor-next`, with the default key Alt+E, SHALL give it to the next editor of the plan, and after the last the first. A click in an editor SHALL give it to that editor. The terminal cursor SHALL be in the editor with the input focus.

#### Scenario: The key moves the input focus
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`
- **WHEN** the user presses Alt+E and types `x`
- **THEN** the editor `scratch` holds `x`, and the terminal cursor is in it

#### Scenario: A click moves the input focus
- **GIVEN** the layout of the scenario "The key moves the input focus"
- **WHEN** the user clicks in the editor `scratch` and types `x`
- **THEN** the editor `scratch` holds `x`

#### Scenario: One editor
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Alt+E and types `x`
- **THEN** the editor holds `x`

#### Scenario: The input focus after a change of the world
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "mine"`, and `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `editor as scratch right of editor`
- **AND** a server has the fake worlds `alpha/aria` and `beta/bryn`, and the user pressed Alt+E, so `scratch` has the input focus
- **WHEN** the user runs the entry `world-next`, and types `x`
- **THEN** the editor of `beta/bryn` holds `x`

### Requirement: A layout is a plan of numbered lines
A layout SHALL be a plan: a list of 1 to 32 lines in order. mu SHALL show each line with its number, from 1, and each error about a line SHALL name its number. Each line SHALL place one block. The first line SHALL be one block, which takes the whole screen. Each later block line SHALL place one new block next to an anchor, a block of an earlier line: `<block> above <anchor>`, `below`, `left of` or `right of`. The new block SHALL take a part of the pane of the anchor, on that side.

#### Scenario: The output above the tabs
- **GIVEN** the layout in use holds the lines `output`, `tabs below main` and `editor below tabs`
- **AND** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 22 shows `[alpha/aria]`, and `Welcome, aria.` shows above it

#### Scenario: A block beside another
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main` and `output as notices right of main`
- **AND** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 shows `[alpha/aria]` over the whole width
- **AND** `Welcome, aria.` shows in the left half of the rows between

#### Scenario: The numbers of the lines
- **GIVEN** a server serves `<dir>`
- **WHEN** the user runs `mu layout plan-show default`
- **THEN** stdout holds `1. output`, `2. tabs above main`, `3. editor below main` and `4. statusline below editor`

#### Scenario: A quiet line is no line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `quiet sent`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3` and `quiet`

#### Scenario: A sentence names no stream
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `output as comms showing chan-* above editor`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 2` and `showing`

### Requirement: A line and a key have a limit
A line of a plan SHALL have at most 256 characters as mu writes it, and SHALL NOT name one anchor twice. Each part of a key of `[world-layouts]` SHALL have at most 64 characters, so a key has at most 129. A line or a key past a limit SHALL be an error that names the limit.

#### Scenario: A line of 257 characters
- **GIVEN** a plan whose first line is `editor` and then 251 spaces
- **WHEN** mu reads the plan
- **THEN** the error names line 1 and holds `256`

#### Scenario: An anchor twice
- **GIVEN** a plan with the lines `output` and `editor below main and main`
- **WHEN** mu reads the plan
- **THEN** the error names line 2 and holds `twice`

#### Scenario: A key with a part of 65 characters
- **GIVEN** a key of a part of 64 characters, `/` and a part of 65 characters
- **WHEN** mu reads the key
- **THEN** the error holds `64`

#### Scenario: A line that mu writes with 257 characters
- **GIVEN** a plan whose last line has 256 characters and ends with the size `,300`, which mu writes as `, 300`
- **WHEN** mu reads the plan
- **THEN** the error names that line and holds `256`

#### Scenario: A resize that makes a line too long
- **GIVEN** a plan whose last line has 255 characters and ends with the size `, 3`
- **WHEN** mu sets the size of that block to 300 cells
- **THEN** the change is refused with an error that holds `256`

### Requirement: The order of the lines decides the shape
A line SHALL split only the pane that its anchor has after the lines before it. So the same lines in another order can give another screen.

#### Scenario: The editor after the notices
- **GIVEN** the layout in use holds the lines `output`, `output as notices right of main` and `editor below main`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the pane of `notices` takes columns 42 to 80 of rows 1 to 24
- **AND** the editor takes columns 1 to 40 of row 24

#### Scenario: The editor before the notices
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the editor takes columns 1 to 80 of row 24
- **AND** the pane of `notices` takes columns 42 to 80 of rows 1 to 23

### Requirement: A line can name several anchors
A line SHALL take two or more anchors joined with `and`, such as `output as notices right of main and editor`. The anchors SHALL be neighbors in one split. The new block SHALL stand beside all of them, and the blocks outside the anchors SHALL keep their places.

#### Scenario: A block beside two rows
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main and editor, 33%`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** rows 1 and 24 take the whole width
- **AND** the pane of `notices` takes columns 55 to 80 of rows 3 to 22, and a divider shows in column 54
- **AND** the editor takes columns 1 to 53 of row 22

#### Scenario: Anchors that are not neighbors
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `tabs above main`, `editor below main` and `output as notices right of tabs and editor`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 4`, `tabs` and `editor`

### Requirement: Each block has a stable name
Each block of a layout SHALL have a name that is unique in the layout. The default name SHALL be the kind of the block, but `main` for an `output`. A line SHALL set another name with `as`, such as `output as side right of main`. A name SHALL be 1 to 64 characters from `a` to `z`, `0` to `9`, `-` and `_`. It SHALL start with a letter, and SHALL NOT be a word of the sentences. An anchor, a command and a call SHALL name a block by its name. No change to another line SHALL change a name.

#### Scenario: An id in a later line
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as side right of main` and `tabs above side`
- **AND** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 shows `[alpha/aria]` from column 42, and shows `[main]` from column 1

#### Scenario: An id twice
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor`, `output as main above editor` and `output as main at right`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3` and `main`

#### Scenario: An id that is a word of the sentences
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `output as above above editor`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 2` and `above`

#### Scenario: The length of an id
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as <block> right of main`
- **WHEN** the user runs `mu layout plan-show mine` with a `<block>` of 64 letters `a`, and then with one of 65 letters `a`
- **THEN** the first run has the exit status 0
- **AND** the stderr of the second run holds one line that contains `line 3` and `64`

### Requirement: A sentence can place a block at an edge of the screen
The forms `<block> at top`, `<block> at bottom`, `<block> at left` and `<block> at right` SHALL place the new block along that whole edge of the screen. The blocks of the earlier lines SHALL take the rest.

#### Scenario: The statusline at the bottom
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as notices right of main` and `statusline at bottom`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 24 is the statusline over the whole width

### Requirement: Blocks can share a pane as a stack
The form `<block> with <block>` SHALL put the new block in the pane of the earlier block. The pane SHALL show one block of the stack at a time, and a title row with the name of each. The name of the block that shows SHALL be in square brackets. Only `output` blocks SHALL stack.

#### Scenario: Notices behind the output
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices with main`
- **AND** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** row 1 shows `[main] notices`
- **AND** the screen shows `Welcome, aria.`

#### Scenario: The editor does not stack
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor with main`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml`, `line 2` and `editor`

### Requirement: The size of a block
A line that places a block SHALL take a size after a comma: a percent from `10%` to `90%` of the split, or a whole count of cells from 1. A placed block with no size SHALL share the rest of its split in equal parts with its anchor side and the other such blocks. The first line SHALL take no size. `tabs` and `statusline` SHALL take 1 row, and SHALL refuse a size. The requirements "The editor grows with its text" and "An editor beside another block takes a width" hold the sizes of an editor.

#### Scenario: A percent
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main, 25%`
- **AND** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the divider is in column 60

#### Scenario: A count of cells
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices below main, 5`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the pane of `notices` takes 5 rows, its title row included

#### Scenario: A size on the tabs
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `tabs above editor, 3`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml`, `line 2` and `tabs`

#### Scenario: A size on the first line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output, 50%` and `editor below main`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 1`

### Requirement: The editor grows with its text
WHILE its split has the rows, an editor SHALL take one row for each wrapped row of its text: at least 1, at most its `max`, and at most half the rows of its split. If no part of the split shares the rest, the last part SHALL also take the rows left over. `max N` after a comma SHALL set the `max`, from 1 to 100. The default SHALL be 8. An editor above or below its anchor, or at the top or the bottom edge, SHALL refuse another size, and the error SHALL say where an editor takes a width.

#### Scenario: The editor stops at its max
- **GIVEN** the layout in use holds the lines `output` and `editor below main, max 3`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types five lines with Ctrl+J between them, in a terminal of 80 columns and 24 rows
- **THEN** the editor takes the bottom 3 rows

#### Scenario: The default max
- **GIVEN** the layout `default` is in use, and the current world is the fake world `alpha/aria`
- **WHEN** the user types twelve lines with Ctrl+J between them, in a terminal of 80 columns and 24 rows
- **THEN** the editor takes the 8 rows above the rule over the statusline

#### Scenario: An editor takes the rows left over
- **GIVEN** the layout in use holds the lines `tabs`, `output below tabs, 50%` and `editor below main`
- **WHEN** the client draws the layout with an empty editor, in a terminal of 80 columns and 24 rows
- **THEN** the pane of `main` takes rows 3 to 14, and the editor takes rows 16 to 24

#### Scenario: A count of rows on an editor
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main, 5`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 2`, `5`, `max` and `right`

#### Scenario: A percent on an editor at the bottom edge
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `editor as scratch at bottom, 20%`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3` and `20%`

### Requirement: Editors side by side take the same rows
A part of the screen that holds only editors side by side SHALL take the rows of its tallest editor. Each editor SHALL count its rows at its own width, and up to its own `max`.

#### Scenario: Two editors side by side
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types three lines with Ctrl+J between them, in a terminal of 80 columns and 24 rows
- **THEN** the pane of `editor` and the pane of `scratch` each take rows 22 to 24

#### Scenario: The shorter max does not stop the taller editor
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, max 2`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types three lines with Ctrl+J between them, in a terminal of 80 columns and 24 rows
- **THEN** the pane of `editor` and the pane of `scratch` each take rows 22 to 24

#### Scenario: An editor counts its rows at its width
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, 37%`, and `scratch` has the input focus
- **WHEN** the user types 60 letters `x` with no space, in a terminal of 80 columns and 24 rows
- **THEN** the pane of `editor` and the pane of `scratch` each take rows 22 to 24

### Requirement: A bad sentence makes its layout bad
A layout SHALL be bad in each of these cases, and its notice SHALL name the line number and the word:

- an unknown block, an unknown form, or a bad size
- a block or a name that an earlier line placed
- an anchor that is not on an earlier line
- no `editor`
- no `output` that shows the stream `notices`
- more than 32 lines, or more than 8 levels of splits

#### Scenario: An unknown block
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `spawns above editor`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml`, `line 2` and `spawns`

#### Scenario: A block twice
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor`, `output above editor` and `output at top`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3`, `main` and `as`

#### Scenario: A block that is not placed yet
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `tabs above main`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 2` and `main`

#### Scenario: No editor
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `tabs above main`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `editor`

#### Scenario: No output for the notices
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.main]` with `show = ["main", "chan-*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

#### Scenario: A percent out of range
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `output above editor, 95%`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 2` and `95%`

#### Scenario: Too many lines
- **GIVEN** `clients/layouts/mine.toml` holds 33 lines
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `32`

### Requirement: A plan that mu writes again gives the same screen
When mu writes a plan again from a screen, the new plan SHALL give the same screen at each terminal size. It SHALL keep the name of each block, and the quiet streams and the tables of the layout.

#### Scenario: Any layout reads back
- **GIVEN** any valid layout, with or without quiet streams and tables
- **WHEN** mu writes a plan from it and reads that plan
- **THEN** the second layout equals the first, and each block has the same name
- **AND** the second layout has the same quiet streams and tables as the first

### Requirement: The built-in layouts
mu SHALL have one built-in layout, `default`, with the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `quiet = ["sent"]`, and no table. It SHALL be the default layout.

#### Scenario: The default layout
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `layout = "default"` with the source `default`

#### Scenario: The default screen
- **GIVEN** the configuration directory of the server holds no `clients` directory, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 shows `[alpha/aria]`, and rows 2, 21 and 23 are rules
- **AND** row 22 is the editor, and row 24 is the statusline

#### Scenario: The sidebar layout
- **GIVEN** `clients/layouts/sidebar.toml` holds `place` with the lines `output`, `tabs above main`, `editor below main`, `statusline below editor`, `output as notices right of main, 30%` and `clients/global.toml` holds `layout = "sidebar"`, and a server has the fake world `alpha/aria`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]` and `quiet = ["sent"]`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 shows `[alpha/aria]`, row 24 is the statusline, and a divider shows in column 56

#### Scenario: The sidebar keeps notices out of main
- **GIVEN** the layout of the scenario "The sidebar layout", and the current world is the fake world `alpha/aria`
- **WHEN** the user runs the command `/world-switch nowhere/nobody`
- **THEN** the pane of `notices` shows a warning line, and the pane of `main` shows none

#### Scenario: One built-in layout
- **GIVEN** the configuration directory of the server holds no `clients` directory, and a server serves it
- **WHEN** the user runs `mu layout list`
- **THEN** stdout names `default` and no other layout

#### Scenario: An old built-in name
- **GIVEN** `clients/global.toml` holds `layout = "classic"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds the lines of `default`, and stderr holds one line that contains `clients/global.toml` and `classic`

### Requirement: The client draws dividers and title rows
Between two panes, the client SHALL draw a rule. A pane of `output` SHALL show a title row in two cases: its pane is a stack, or the layout holds more than one `output`. The title row SHALL show the name of each block of the pane. The title row SHALL be the first row of the pane.

#### Scenario: Two text panes
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the client draws the screen
- **THEN** the first row of the left pane shows `[main]`, and the first row of the right pane shows `[notices]`

#### Scenario: One text pane has no title row
- **GIVEN** the layout `default` is in use, and a server has the fake world `alpha/aria`
- **WHEN** the client draws the screen
- **THEN** no row shows `[main]`

### Requirement: A small terminal keeps each pane usable
A pane of `output` SHALL keep at least 2 rows and 10 columns while the terminal has room for each pane at that size. An editor whose line gives a width SHALL keep at least 10 columns by the same rule, and each other editor SHALL keep at least 1 column. The client SHALL NOT stop in a terminal with less room.

#### Scenario: A percent in a narrow terminal
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main, 10%`
- **WHEN** the user starts `mu client` in a terminal of 40 columns
- **THEN** the pane of `notices` is 10 columns wide

#### Scenario: The width of an editor in a narrow terminal
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, 10%`
- **WHEN** the user starts `mu client` in a terminal of 40 columns
- **THEN** the pane of `scratch` is 10 columns wide

#### Scenario: The width of an editor inside a narrow column
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `editor as scratch right of editor, 10%` and `output as chat right of main and editor, 90%`
- **WHEN** the user starts `mu client` in a terminal of 40 columns
- **THEN** the pane of `editor` is 1 column wide, the pane of `scratch` is 10 columns wide, and the pane of `chat` is 27 columns wide

#### Scenario: An editor with no width in a narrow terminal
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as side right of editor, 90%`
- **WHEN** the user starts `mu client` in a terminal of 40 columns
- **THEN** the pane of `editor` is 3 columns wide

### Requirement: The client applies a new layout live
When an attached client gets a configuration with another layout, it SHALL draw the new layout at the next draw. The scroll position of each pane and the text of each editor SHALL stay.

#### Scenario: A reload changes the layout
- **GIVEN** a client shows the fake world `alpha/aria` with the layout `default`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and the user typed `draft`
- **WHEN** the user writes `layout = "bare"` to `clients/global.toml`, and runs `mu config reload`
- **THEN** the bottom row is the editor
- **AND** the editor holds `draft`

### Requirement: The client checks the layout that it gets
The client SHALL check the lines, the quiet streams and the tables of each layout that it gets with the same rules as the server. If the check fails, the client SHALL keep its layout and show a notice that names `layout`.

#### Scenario: A layout with no editor from the server
- **GIVEN** a client with the layout `default`
- **WHEN** it gets a configuration whose layout holds the one line `output`
- **THEN** the client keeps the layout `default`
- **AND** the screen shows an error line that contains `layout`

#### Scenario: A bad table from the server
- **GIVEN** a client with the layout `default`
- **WHEN** it gets a configuration whose layout has a `show` with the pattern `!chan`
- **THEN** the client keeps the layout `default`
- **AND** the screen shows an error line that contains `layout`

### Requirement: The tab label
The table `[tabs]` SHALL hold `label`, a template of 1 to 64 characters. Its default SHALL be `{world}`. The tab SHALL show the label in place of the world name. The marks of the focus, of unseen lines and of the sends that wait SHALL stay around it.

#### Scenario: A label with the number
- **GIVEN** `clients/global.toml` holds `[tabs]` with `label = "{number}:{character}"`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`
- **THEN** the top row shows `[1:aria] 2:bryn`

#### Scenario: A label keeps the unseen mark
- **GIVEN** `clients/global.toml` holds `[tabs]` with `label = "{character}"`, the focus is on `alpha/aria`, and the fake world `beta/bryn` sent a line
- **WHEN** the client draws the screen
- **THEN** the top row shows `bryn*`

### Requirement: The fields of a tab label
The label SHALL replace each field with its value. `{{` SHALL give `{`, and `}}` SHALL give `}`. The fields SHALL be these:

- `{world}`: the world name
- `{game}`: the part of the name before the first `/`
- `{character}`: the part of the name after the first `/`
- `{number}`: the place of the world in the tabs, from 1

#### Scenario: The game and the character
- **GIVEN** `clients/global.toml` holds `[tabs]` with `label = "{character}@{game}"`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the top row shows `[aria@alpha]`

#### Scenario: Braces
- **GIVEN** `clients/global.toml` holds `[tabs]` with `label = "{{{character}}}"`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the top row shows `[{aria}]`

### Requirement: A bad tab label makes its layer bad
The layer SHALL be bad, and its notice SHALL name the file and `tabs.label`, in each of these cases:

- an empty label, or a label of more than 64 characters
- an unknown field
- a `{` with no closing `}`, or a lone `}`

#### Scenario: An unknown field
- **GIVEN** `clients/global.toml` holds `[tabs]` with `label = "{name}"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml`, `tabs.label` and `name`

#### Scenario: An open brace
- **GIVEN** `clients/global.toml` holds `[tabs]` with `label = "{world"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `tabs.label`

#### Scenario: A label too long
- **GIVEN** `clients/global.toml` holds `[tabs]` with a `label` of 65 characters, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `tabs.label`

### Requirement: The client draws the layout of the current world
The client SHALL draw the layout of the current world. That SHALL be the layout of the `[world-layouts]` entry of its world name. With no such entry, it SHALL be the layout of the entry of its game. With neither, and with no current world, it SHALL be the layout of the field `layout`. The entry or the field that gives the layout on the screen is the choice in use.

#### Scenario: A world with its own layout
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 is not the tab row, and row 24 is the editor

#### Scenario: The focus moves to a world with no entry
- **GIVEN** the client of the scenario "A world with its own layout"
- **WHEN** the user runs the entry `world-next`
- **THEN** the tab of `beta/bryn` is the current world, and row 24 is the statusline

#### Scenario: A layout for a game
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `alpha = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`
- **THEN** row 1 shows no tab

#### Scenario: The world entry comes before the game entry
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `alpha = "bare"` and `"alpha/aria" = "default"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** row 1 shows `[alpha/aria]`

#### Scenario: No world in focus
- **GIVEN** `clients/global.toml` holds `layout = "default"` and `[world-layouts]` with `alpha = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server with no world
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 24 is the statusline

#### Scenario: A world keeps its text across a change of layout
- **GIVEN** the client of the scenario "A world with its own layout", and the user typed `draft`
- **WHEN** the user runs the entry `world-next`, and then the entry `world-prev`
- **THEN** the editor holds `draft`, and row 24 is the editor

#### Scenario: A world entry of the global layer beats the layout of a device
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `alpha = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `clients/devices/<id of side>.toml` holds `layout = "side"`, and `clients/layouts/side.toml` holds `place` with the lines `output as side` and `editor below side`, and `[outputs.side]` with `show = ["pages", "notices"]`
- **AND** a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` on the device `side`, and the current world is `alpha/aria`
- **THEN** the layout on the screen is `bare`
- **WHEN** the user runs the command `/layout-use-world side`
- **THEN** the layout on the screen is `side`, and `mu config show --surface side#default` holds `world-layouts."alpha/aria" = "side"` with the source `clients/surfaces/<id of side>/<id of default>.toml`

### Requirement: A bad list of patterns is refused
A list `show`, `omit` or `quiet` SHALL hold at most 32 patterns of at most 64 characters, and `show` at least 1. A pattern that is empty, starts with `!`, `re:`, `/` or a digit, is a word of the sentences, or holds a character other than those of a stream name, `*` and `?`, SHALL be bad. The error SHALL name the field.

#### Scenario: Only exclusions
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `show = ["chan-*", "!chan-ooc"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.side.show`, `!chan-ooc` and `omit`

#### Scenario: An empty list of patterns
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `show = []`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.side.show`

#### Scenario: A reserved pattern
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `omit = ["re:chan"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.side.omit` and `re:chan`

#### Scenario: A pattern that is a word
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `output as side right of main`, and the field `quiet = ["at"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `quiet` and `at`

#### Scenario: A pattern that starts with a digit
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `show = ["30"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.side.show` and `30`

#### Scenario: A list at both limits
- **GIVEN** a layout file whose `quiet` holds 32 patterns, one of them of 64 letters
- **WHEN** mu reads it
- **THEN** mu takes the layout

#### Scenario: A list of 33 patterns
- **GIVEN** a layout file whose `quiet` holds 33 patterns
- **WHEN** mu reads it
- **THEN** the error names `quiet` and holds `32`

#### Scenario: A pattern of 65 characters
- **GIVEN** a layout file whose `quiet` holds one pattern of 65 letters
- **WHEN** mu reads it
- **THEN** the error names `quiet` and holds `64`

### Requirement: A line shows in each output that matches it
A line SHALL show in each `output` that shows it. An output SHALL show a line if one of its streams matches the `show` of the output and none matches its `omit`, and, for an output with `worlds`, if one of its patterns matches the world of the line. One output SHALL show a line one time.

#### Scenario: Two outputs show main
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as log right of main`, with `[outputs.log]` `show = ["main"]`, and the current world is the fake world `alpha/aria`
- **WHEN** the client draws the screen
- **THEN** the panes of `main` and `log` each show `Welcome, aria.`

#### Scenario: A line in two streams of one output
- **GIVEN** `global.toml` has the rule `page` with `pattern = '^You say, "page'` and `stream = ["pages", "main"]`
- **AND** the layout `default` is in use with `[outputs.main]` `show = ["main", "notices", "pages"]`, and the current world is the fake world `alpha/aria`
- **WHEN** the user sends `page hi`
- **THEN** the pane of `main` shows `You say, "page hi"` one time

#### Scenario: A stream that only a list of other worlds shows
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as pages right of main`, with `[outputs.main]` `omit = ["pages"]` and `[outputs.pages]` `worlds = ["beta/*"]`, and the current world is the fake world `alpha/aria`
- **WHEN** a line of `alpha/aria` with the one stream `pages` comes
- **THEN** no pane shows the line
- **AND** the pane of `main` shows one warning line that contains `pages` and `alpha/aria`

### Requirement: A stream with no output gets one notice
IF no output of the layout of its world shows a line, THEN the client SHALL show one warning, as a line of `notices` of that world, for each stream of the line that no `show` matches, or, if each is matched, for each that an `omit` matches, except a quiet one. It SHALL name the stream and the world. It SHALL show none again for that pair until it starts again or 256 newer pairs got one. A Reset SHALL make it forget each pair. The line SHALL stay in the journal.

#### Scenario: A channel with no output
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`
- **AND** the layout `default` is in use, and the current world is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one` and `[Public] two`
- **THEN** the pane of `main` shows one warning line that contains `chan-public` and `alpha/aria`
- **AND** the pane of `main` shows neither `You say, "[Public] one"` nor `You say, "[Public] two"`

#### Scenario: The notice of a stream comes back after a Reset
- **GIVEN** the layout `default` is in use, and a line of the stream `chan-public` of `alpha/aria` gave the notice of a stream with no output
- **WHEN** the server sends a Reset, and the replay of the journal sends that line again
- **THEN** the pane of `main` shows one line that contains `chan-public`

#### Scenario: The notice of a stream goes to the world of the line
- **GIVEN** the layout `default` is in use, the fake worlds `alpha/aria` and `beta/bob` exist, and `beta/bob` is the current world
- **WHEN** a line of the stream `chan-public` of `alpha/aria` comes
- **THEN** the pane of `main` of `beta/bob` shows no line that contains `chan-public`
- **AND** after the command `/world-switch alpha/aria`, the pane of `main` shows one line that contains `chan-public`

#### Scenario: The notice comes back after 256 newer pairs
- **GIVEN** the client showed the notice of the stream `chan-public` of `alpha/aria`
- **WHEN** lines of 256 other streams with no output come for `alpha/aria`
- **AND** a line of `chan-public` comes for `alpha/aria` again
- **THEN** the client shows the notice of `chan-public` a second time

#### Scenario: The echo with no quiet line
- **GIVEN** the layout in use holds the lines `output` and `editor below main` and no quiet stream, and the current world is the fake world `alpha/aria`
- **WHEN** the user sends `one` and `two`
- **THEN** the pane of `main` shows one warning line that contains `sent` and `alpha/aria`

#### Scenario: A line that one output shows
- **GIVEN** the layout `default` is in use, and the current world is the fake world `alpha/aria`
- **WHEN** a line of `alpha/aria` with the streams `pages` and `main` comes
- **THEN** the pane of `main` shows the line one time
- **AND** the screen shows no warning that contains `pages`

#### Scenario: A stream alone after a line that showed
- **GIVEN** the layout `default` is in use, and a line of `alpha/aria` with the streams `pages` and `main` came
- **WHEN** a line of `alpha/aria` with the one stream `pages` comes
- **THEN** the pane of `main` shows one warning line that contains `pages` and `alpha/aria`

### Requirement: The client remembers a limited number of streams with no output
The client SHALL remember at most 256 pairs of a stream and a world that got the notice of a stream with no output. If a new pair comes past that limit, the client SHALL forget the oldest pair. A forgotten pair SHALL get the notice again.

#### Scenario: The oldest stream gets its notice again
- **GIVEN** the layout `default` is in use, and lines of `alpha/aria` came in the streams `chan-0` to `chan-256`, one stream for each line
- **WHEN** a line of `chan-1` comes, and then a line of `chan-0`
- **THEN** the line of `chan-1` gives no notice
- **AND** the line of `chan-0` gives the notice that names `chan-0`

### Requirement: A layout always keeps an output of the notices
IF a change leaves the layout with no output that shows `notices`, THEN the client SHALL refuse the change, also from a command, the mouse or arrange mode. The refusal SHALL change nothing, and SHALL show a notice with the reason. A change that leaves the layout with no `main` and with an output that shows `notices` SHALL NOT be refused, and SHALL ask for no confirmation.

#### Scenario: Hide the main output
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/block-hide main`
- **THEN** the pane of `main` still shows
- **AND** the pane of `main` shows a warning line that contains `main`

#### Scenario: Hide the only output of the notices
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **AND** the layout also has the table `outputs.main` with `show = ["main"]`
- **WHEN** the user runs the command `/block-hide notices`
- **THEN** the pane of `notices` still shows, and its last line is a warning line that contains `notices`

#### Scenario: Hide a second output of the notices
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`
- **WHEN** the user runs the command `/block-hide notices`
- **THEN** the screen shows no pane of `notices`

#### Scenario: Hide main while another output shows the notices
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, with `quiet = ["sent"]`
- **WHEN** the user runs the command `/block-hide main`
- **THEN** the screen shows no pane of `main`, and the plan holds no line that places `main`
- **AND** the client asks the server to save the layout one time

#### Scenario: Hide main while no other output shows the notices
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as pages right of main`
- **WHEN** the user runs the command `/block-hide main`
- **THEN** the pane of `main` still shows, and its last line is a warning line that contains `notices`

#### Scenario: Hide main in arrange mode
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, and arrange mode is on
- **WHEN** the user picks `main` and presses the key of `arrange-hide`
- **THEN** the screen shows no pane of `main`
- **WHEN** the user presses Esc
- **THEN** the pane of `main` shows again, and the server got no save

#### Scenario: Place main again
- **GIVEN** the layout in use holds the lines `output as notices` and `editor below notices`, with `[outputs.main]` `show = ["main"]`
- **WHEN** the user runs the command `/block-place output left of notices`
- **THEN** the pane of `main` shows, and its table has `show = ["main"]`

### Requirement: An output can show the streams of a set of worlds
An `output` whose table has `worlds` SHALL show its streams for each world that one of its patterns matches, in one pane. If the current world changes, it SHALL keep its lines. A pattern SHALL be a glob with `*` and `?` that matches the whole name of a world, and `*` SHALL also match `/`. A pattern that matches no world SHALL be no error. The table of `main` SHALL NOT set `worlds`.

#### Scenario: A page from another world
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `worlds = ["*"]`, and the server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user runs `/world-switch beta/bryn`, types `[Public] hi`, presses Enter, and runs `/world-switch alpha/aria`
- **THEN** the pane of `chat` shows `beta/bryn: You say, "[Public] hi"`
- **AND** the pane of `main` shows `Welcome, aria.`

#### Scenario: Two worlds of three
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `worlds = ["alpha/*", "beta/bryn"]`, and the server has the fake worlds `alpha/aria`, `beta/bryn` and `gamma/gil`
- **WHEN** the user sends `[Public] one` to `alpha/aria`, `[Public] two` to `beta/bryn` and `[Public] three` to `gamma/gil`
- **THEN** the pane of `chat` shows `alpha/aria: You say, "[Public] one"` and `beta/bryn: You say, "[Public] two"`
- **AND** the client shows one warning line that contains `chat` and `gamma/gil`, and after that line no pane of `chat` shows `[Public] three`

#### Scenario: A list that leaves out the current world
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `worlds = ["beta/*"]`, and the current world is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] hi`
- **THEN** the pane of `chat` does not show `[Public] hi`
- **AND** the pane of `main` shows one warning line that contains `chat` and `alpha/aria`

#### Scenario: A pattern that matches no world
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as comms right of main` and `[outputs.comms]` with `worlds = ["zeta/*"]`, and the server has no world of the game `zeta`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** the exit status is 0, and stdout holds `worlds = ["zeta/*"]`

#### Scenario: Patterns of all worlds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as comms right of main` and `[outputs.comms]` with `show = ["chan-*", "pages"]` and `worlds = ["*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stdout holds `[outputs.comms]`, `show = ["chan-*", "pages"]` and `worlds = ["*"]`

#### Scenario: The main output of all worlds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.main]` with `worlds = ["*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.main` and `worlds`

#### Scenario: The id all
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as all right of main`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stdout holds the line `3. output as all right of main`

#### Scenario: The scope after the place
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as chat of all worlds right of main`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3` and `of`

#### Scenario: A place command with the scope
- **GIVEN** the layout `default` is in use, and the current world is the fake world `alpha/aria`
- **WHEN** the user runs `/block-place output as notices right of main`, `/output-set notices worlds all` and then `/world-switch nowhere/nobody`
- **THEN** the pane of `notices` shows a line that starts with `alpha/aria: 🔶 ` and contains `nowhere/nobody`

### Requirement: A prompt goes to the outputs that show its streams
A prompt of a world SHALL be the unfinished line of each `output` of that world that shows it. An `output` with `worlds` SHALL show no prompt, because its pane is shared. This SHALL hold for a list that matches one world too.

#### Scenario: A prompt in two outputs
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as log right of main` and `output as chat below log`, with `[outputs.log]` `show = ["main"]` and `[outputs.chat]` `show = ["chan-*"]`
- **WHEN** the world `alpha/aria` sends the prompt `HP 10>` in the stream `main`
- **THEN** the panes of `main` and `log` show `HP 10>` as their unfinished line, and the pane of `chat` does not

#### Scenario: No prompt in an output of all worlds
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as log right of main`, with `[outputs.log]` `show = ["main"]` and `worlds = ["*"]`
- **WHEN** the world `alpha/aria` sends the prompt `HP 10>` in the stream `main`
- **THEN** the pane of `log` does not show `HP 10>`

#### Scenario: No prompt in an output of one world
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as log right of main`, with `[outputs.log]` `show = ["main"]` and `worlds = ["alpha/aria"]`
- **WHEN** the world `alpha/aria` sends the prompt `HP 10>` in the stream `main`
- **THEN** the pane of `log` does not show `HP 10>`
- **AND** the pane of `main` shows `HP 10>` as its unfinished line

### Requirement: A line in an output of a set of worlds names its owner
Each line in an output with `worlds` SHALL start with its owner and `: `. This SHALL hold for a list that matches one world too. The owner of a line of a world SHALL be the name of the world. The owner of a notice of the client SHALL be the world that the notice belongs to. A notice that belongs to no world SHALL show in each output with `worlds` that shows the stream `notices`, whatever its patterns, with the owner `client`. The prefix SHALL be dim.

#### Scenario: Two worlds in one pane
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `worlds = ["*"]`, and the server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user sends `[Public] one` to `alpha/aria`, runs `/world-switch beta/bryn`, and sends `[Public] two`
- **THEN** the pane of `chat` shows `alpha/aria: You say, "[Public] one"` above `beta/bryn: You say, "[Public] two"`

#### Scenario: One world in the list
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main`, with `[outputs.chat]` `worlds = ["alpha/aria"]`, and the current world is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one`
- **THEN** the pane of `chat` shows `alpha/aria: You say, "[Public] one"`

#### Scenario: A notice in an output of all worlds
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, with `[outputs.main]` `show = ["main"]` and `[outputs.notices]` `worlds = ["*"]`, and the server has no world
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `notices` shows a line that starts with `client: 🔶 `

#### Scenario: A notice of no world in a list of one game
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`, with `[outputs.notices]` `worlds = ["alpha/*"]`, and the server has no world
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `notices` shows a line that starts with `client: 🔶 `

### Requirement: A world sends a line by its own layout
A line of a world SHALL go to the panes that the layout of that world names for its streams. A pane of an output with `worlds` SHALL show the lines of each world whose layout has an output with that name and the same list of patterns, and that the list matches. Two outputs with the same name and different lists SHALL have two panes. If the current world changes to a world whose layout has no such output, that pane SHALL NOT show.

#### Scenario: A world with another layout
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the world `alpha/aria` has a layout with the lines `output`, `editor below main`, `output as chat right of main` and `[outputs.chat]` `worlds = ["*"]`, and the world `beta/bryn` has the layout `default`
- **WHEN** the user sends `[Public] two` to `beta/bryn`, and runs `/world-switch alpha/aria`
- **THEN** the pane of `chat` does not show `beta/bryn: You say, "[Public] two"`

#### Scenario: Two lists for one id
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the world `alpha/aria` has a layout with the lines `output`, `editor below main`, `output as chat right of main` and `[outputs.chat]` `worlds = ["alpha/*"]`
- **AND** the world `beta/bryn` has a layout with the same lines and `[outputs.chat]` `worlds = ["*"]`
- **WHEN** the user sends `[Public] two` to `beta/bryn`, and runs `/world-switch alpha/aria`
- **THEN** the pane of `chat` does not show `beta/bryn: You say, "[Public] two"`

### Requirement: Block names and stream names are lower case
The name of a block, each key of `outputs` and each pattern SHALL be lower case. Before mu checks one of them, it SHALL turn each upper-case letter to lower case. A plan SHALL show the lower-case form.

#### Scenario: An id in upper case
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as Comms right of main` and `[outputs.COMMS]` with `show = ["Chan-*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stdout holds `3. output as comms right of main`, `[outputs.comms]` and `show = ["chan-*"]`

#### Scenario: Two keys for one id
- **GIVEN** `clients/layouts/mine.toml` holds `[outputs.comms]` and `[outputs.Comms]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `comms`

### Requirement: A rule lies between each two panes
The client SHALL draw a rule of one column of `│` between two parts of a split of columns, and a rule of one row of `─` between two parts of a split of rows. Where two rules meet, it SHALL draw the box character that joins them. It SHALL draw no rule on the outer edge, except one under a bound editor with none. Each rule SHALL take its row or its column from the parts beside it. The readout of an editor SHALL cover the cells of a rule that it takes, also a joined box character.

#### Scenario: The joins of a rule
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 2 holds `─` in each column and `┬` in column 56
- **AND** the rule above the editor holds `┴` in column 56, and column 56 holds `│` in each row between

#### Scenario: No rule on the outer edge
- **GIVEN** the layout `default` is in use, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** column 1 and column 80 hold no `│`, and row 1 and row 24 hold no `─`

#### Scenario: A readout covers a join
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main, 25%`, and a server has the fake world `alpha/aria`
- **WHEN** the user types `hello world` in `mu client`, in a terminal of 80 columns and 24 rows
- **THEN** row 23 ends with ` 11 chars · 2 words · 1 line · <1% of 1 MiB ─`
- **AND** row 23 holds no `┴`

#### Scenario: A bound editor at the bottom edge
- **GIVEN** the layout in use holds the lines `output`, `output as pages right of main` and `editor as reply below pages`, `[outputs.pages]` sets `group = "player"`, `[editors.reply]` sets `to = "pages"`, and no block lies below `reply`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 24 holds a rule under `reply` with the label of `reply`, and row 23 is the last row of `reply`

### Requirement: The client needs a screen of 40 columns and 8 rows
`mu client` SHALL draw its layout only on a screen of at least 40 columns and 8 rows. On a smaller screen it SHALL keep running, hide the cursor, and draw only the notice `need 40x8, have <columns>x<rows>` on the first row, cut at the right edge. WHILE a quit waits for its answer, that row SHALL show the question instead, as the requirement "A small screen asks in its first row" of `client-quit` says. The next draw on a big enough screen SHALL show the layout.

#### Scenario: A screen at the minimum
- **GIVEN** the layout `default` is in use, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 40 columns and 8 rows
- **THEN** the bottom row is the statusline, and no row shows `need 40x8`

#### Scenario: A screen one column too narrow
- **GIVEN** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 39 columns and 24 rows
- **THEN** row 1 shows `need 40x8, have 39x24`, the other rows are empty, and the terminal cursor is hidden

#### Scenario: A screen one row too short
- **GIVEN** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 7 rows
- **THEN** row 1 shows `need 40x8, have 80x7`, and the other rows are empty

#### Scenario: A screen of one cell
- **GIVEN** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 1 column and 1 row
- **THEN** the only cell shows `n`, and the client is still running

#### Scenario: A quit warning on a small screen
- **GIVEN** the client runs with the built-in keys in a terminal of 39 columns and 24 rows, and one line of `alpha/aria` waits to be sent
- **WHEN** the user presses Ctrl+C
- **THEN** the client is still running, and row 1 shows `1 unsent; leave? enter yes, esc no`

#### Scenario: The line is sent while a quit waits
- **GIVEN** the client runs with the built-in keys in a terminal of 39 columns and 24 rows, one line of `alpha/aria` waits to be sent, and the user pressed Ctrl+C
- **WHEN** the server takes the line
- **THEN** row 1 shows `leave? enter yes, esc no`

#### Scenario: The screen grows back
- **GIVEN** the client runs in a terminal of 30 columns and 24 rows, and shows the notice
- **WHEN** the terminal becomes 80 columns and 24 rows
- **THEN** the bottom row is the statusline, and no row shows `need 40x8`

### Requirement: A resize below the minimum closes a modal
When the screen goes under 40 columns or under 8 rows, the client SHALL close an open modal. The text of the editor SHALL NOT change. Lines from the worlds SHALL still reach their panes. When the screen is big enough again, no modal SHALL show.

#### Scenario: The help closes
- **GIVEN** the client runs in a terminal of 80 columns and 24 rows, the editor holds `draft`, and the user pressed F1
- **WHEN** the terminal becomes 30 columns and 24 rows, and then 80 columns and 24 rows
- **THEN** no modal shows, and the editor holds `draft`

#### Scenario: Output arrives on a small screen
- **GIVEN** the client shows the fake world `alpha/aria` in a terminal of 30 columns and 24 rows
- **WHEN** a test sends `ping` to `alpha/aria` through the API, and then the terminal becomes 80 columns and 24 rows
- **THEN** the pane of `alpha/aria` shows `ping` as its newest line

### Requirement: A quiet stream gets no notice
A quiet stream of the layout of its world SHALL give no notice of a stream with no output. The client SHALL NOT remember its pair in the memory of those notices.

#### Scenario: A quiet stream by a glob
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `quiet = ["sent", "chan-*"]`, and the current world is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one`
- **THEN** the screen shows no line that contains `chan-public`, and no line that contains `sent`

#### Scenario: An exclusion keeps the notice
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `quiet = ["sent", "chan-public"]`, and the current world is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one` and `[Ooc] two`
- **THEN** the pane of `main` shows one warning line that contains `chan-ooc`, and no line that contains `chan-public`

#### Scenario: A quiet stream does not fill the memory of the notices
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `quiet = ["sent", "chan-*"]`
- **AND** the client showed the notice of the stream `other` of `alpha/aria`
- **WHEN** lines of `alpha/aria` come in the streams `chan-0` to `chan-299`, one stream for each line
- **AND** a line of `other` comes for `alpha/aria` again
- **THEN** the client shows no second notice of `other`

#### Scenario: The quiet streams of the layout of the world of the line
- **GIVEN** the layout `default` is in use for `alpha/aria`, and `beta/bob` has a world layout with the lines `output` and `editor below main`
- **AND** `alpha/aria` is the current world
- **WHEN** a player event of `beta/bob` and a player event of `alpha/aria` come
- **THEN** the pane of `main` of `alpha/aria` shows no line that contains `sent`
- **AND** after the command `/world-switch beta/bob`, the pane of `main` shows one warning line that contains `sent` and `beta/bob`

### Requirement: A place changes no table
A `/block-place` SHALL change no table. A table SHALL stay when its output is hidden, and SHALL apply again when a line places that name. A table of a name that no line places SHALL have no effect.

#### Scenario: A move keeps the table
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as comms below main`, with `[outputs.comms]` `show = ["chan-*"]` and `worlds = ["*"]`
- **WHEN** the user runs `/block-place output as comms right of main`
- **THEN** the third line is `output as comms right of main`
- **AND** `/output-set comms` shows `show = ["chan-*"]` and `worlds = ["*"]`

#### Scenario: A hidden output keeps its table
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as comms below main`, with `[outputs.comms]` `show = ["chan-*"]` and `worlds = ["*"]`
- **WHEN** the user runs `/block-hide comms` and then `/block-place output as comms right of main`
- **THEN** `/output-set comms` shows `show = ["chan-*"]`

#### Scenario: A table of no line
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.gone]` with `show = ["chan-*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** the exit status is 0, and stdout holds `[outputs.gone]`

### Requirement: A layout has a list of quiet streams
A layout SHALL have a list `quiet` of patterns, which is empty when the field is absent. A stream that one of them matches SHALL be a quiet stream of the layout. The list SHALL place no block.

#### Scenario: A layout keeps its quiet streams
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `quiet = ["sent", "chan-*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stdout holds `quiet = ["sent", "chan-*"]` after the numbered lines

### Requirement: An output shows the streams of its table
The `show` of `[outputs.<block>]` SHALL set the streams of the output `<block>`. A pattern SHALL be a glob with `*` and `?`. An output SHALL show a stream that matches at least one pattern. The order SHALL NOT matter. With no `show`, the output SHALL show its default streams.

#### Scenario: One output for all channels
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as comms right of main`, with `[outputs.comms]` `show = ["chan-*", "pages"]`, and the current world is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one` and `[Ooc] two`
- **THEN** the pane of `comms` shows `You say, "[Public] one"` and `You say, "[Ooc] two"`
- **AND** the pane of `main` shows neither

### Requirement: A table omits the lines of a stream
An `output` SHALL NOT show a line that has a stream which its `omit` matches, also when another stream of the line matches its `show`.

#### Scenario: A page stays out of main
- **GIVEN** `global.toml` has the rule `page` with `pattern = '^You say, "page'` and `stream = ["pages", "main"]`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as pages right of main`, with `[outputs.main]` `omit = ["pages"]`, and the current world is the fake world `alpha/aria`
- **WHEN** the user sends `page hi`
- **THEN** the pane of `pages` shows `You say, "page hi"`, and the pane of `main` does not

#### Scenario: A channel left out of a wildcard
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as comms right of main`, with `[outputs.comms]` `show = ["chan-*"]` and `omit = ["chan-ooc"]`, and the current world is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one` and `[Ooc] two`
- **THEN** the pane of `comms` shows the line of `Public` and not the line of `Ooc`

#### Scenario: A line that each output omits
- **GIVEN** the layout in use holds the lines `output` and `editor below main` and no other output, with `[outputs.main]` `omit = ["pages"]`, and the current world is the fake world `alpha/aria`
- **WHEN** a line of `alpha/aria` with the streams `pages` and `main` comes
- **THEN** the pane of `main` does not show the line
- **AND** it shows one warning line that contains `pages`, and no warning that names the stream `main`

#### Scenario: An omitted stream that a wildcard shows
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, with `[outputs.main]` `show = ["main", "notices", "chan-*"]` and `omit = ["chan-ooc"]`, and `quiet = ["sent", "chan-ooc"]`
- **WHEN** a line of `alpha/aria` with the streams `chan-ooc` and `main` comes
- **THEN** the screen shows neither the line nor a warning

#### Scenario: The only output of the notices omits them
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.main]` with `omit = ["notices"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

### Requirement: The tables of a layout are checked
A layout SHALL be bad if a key of `outputs` is no block name, if a table holds a field other than `show`, `omit`, `worlds` and `group`, if a table names a block that the plan places and that is no `output`, or if the layout holds more than 32 tables.

#### Scenario: A table of the editor
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `[outputs.editor]` with `show = ["pages"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.editor`

#### Scenario: An unknown field of a table
- **GIVEN** `clients/layouts/mine.toml` holds `[outputs.main]` with `shows = ["main"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `shows`

#### Scenario: The old field all_worlds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `output as chat right of main`, and `[outputs.chat]` with `all_worlds = true`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml`, `all_worlds`, `output-worlds` and `mu migrate --apply`

#### Scenario: A table of no line has no part in a check
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output` and `editor below main`, `[outputs.main]` with `show = ["main"]`, and `[outputs.gone]` with `show = ["notices"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

#### Scenario: A table of no line takes no line
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, with `[outputs.gone]` `show = ["pages"]`, and the current world is the fake world `alpha/aria`
- **WHEN** a line of `alpha/aria` with the one stream `pages` comes
- **THEN** the pane of `main` shows one warning line that contains `pages`

#### Scenario: Thirty-two tables
- **GIVEN** a layout file with 32 tables of `outputs`
- **WHEN** mu reads it
- **THEN** mu takes the layout

#### Scenario: Too many tables
- **GIVEN** a layout file with 33 tables of `outputs`
- **WHEN** mu reads it
- **THEN** the error holds `32`

#### Scenario: Each field of a table
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main` and `output as side right of main`, and `[outputs.side]` with `show = ["pages"]`, `omit = ["chan-*"]`, `worlds = ["*"]` and `group = "player"`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** the exit status is 0, and stderr is empty

### Requirement: The pane of a world
The pane of a world SHALL be the pane of the output `main` of the layout of that world. IF that layout holds no `main`, THEN it SHALL be the pane of the output on the lowest-numbered output line of the plan, also when that output shows no line of the world or has `worlds`. WHILE another output is in front of the stack of that output, it SHALL be the pane of the output in front. The pane of no world SHALL follow the same rule in the layout of no world.

#### Scenario: The lowest-numbered output line
- **GIVEN** the layout of `alpha/aria` holds the lines `editor`, `output as chat above editor` and `output as side left of chat`, with `[outputs.chat]` `show = ["chan-*", "notices"]`, and `alpha/aria` is the current world
- **WHEN** the client takes a snapshot
- **THEN** the pane of the world is the pane of `chat`

#### Scenario: The main output beats the order of the lines
- **GIVEN** the layout of `alpha/aria` holds the lines `editor`, `output as side above editor` and `output left of side`, and `alpha/aria` is the current world
- **WHEN** the client takes a snapshot
- **THEN** the pane of the world is the pane of `main` of `alpha/aria`

#### Scenario: The output in front of the stack
- **GIVEN** the layout of `alpha/aria` holds the lines `output as side`, `editor below side` and `output as chat with side`, with `[outputs.side]` `show = ["pages", "notices"]`, and `alpha/aria` is the current world
- **WHEN** the user runs the entry `pane-next`, and the client takes a snapshot
- **THEN** the title row shows `side [chat]`, and the pane of the world is the pane of `chat`

#### Scenario: The first output shows all worlds
- **GIVEN** the layout of `alpha/aria` holds the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]` and `worlds = ["*"]`, and `alpha/aria` is the current world
- **WHEN** the client takes a snapshot
- **THEN** the pane of the world is the one shared pane of `side`

#### Scenario: The pane of no world
- **GIVEN** the field `layout` names a layout with the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]`, and the server has no world
- **WHEN** the client takes a snapshot
- **THEN** the pane of the world is the pane of `side` of no world

### Requirement: The stream main of a layout with no main
WHILE no output of the layout of a world shows the stream `main`, a line of that world in the one stream `main` SHALL give the notice of a stream with no output, unless `main` is a quiet stream of that layout. The text and the count of that notice SHALL be the ones of the requirement "A stream with no output gets one notice".

#### Scenario: A layout with no main and no quiet stream
- **GIVEN** the layout of `alpha/aria` holds the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]` and no quiet stream, and `alpha/aria` is the current world
- **WHEN** the world `alpha/aria` sends `one` and `two` in the stream `main`
- **THEN** the pane of `side` shows one warning line that contains `main` and `alpha/aria`
- **AND** no pane shows `one` or `two`

#### Scenario: A second screen that is quiet
- **GIVEN** the layout of `alpha/aria` holds the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]` and `quiet = ["*"]`, and `alpha/aria` is the current world
- **WHEN** the world `alpha/aria` sends `one` in the stream `main`
- **THEN** the screen shows no warning line

### Requirement: A bad list of worlds is refused
IF the list `worlds` of a table is empty, holds more than 32 patterns, or holds a pattern that is empty, longer than 129 characters, or has a character other than `a` to `z`, `0` to `9`, `-`, `/`, `*` and `?`, THEN the layout SHALL be bad. A pattern with no `*` and no `?` SHALL be a world name. Before mu checks a pattern, it SHALL turn each upper-case letter to lower case. The error SHALL name the field `outputs.<block>.worlds`.

#### Scenario: An empty list of worlds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `worlds = []`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.side.worlds`

#### Scenario: A game name with no wildcard
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `worlds = ["alpha"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.side.worlds` and `alpha`

#### Scenario: An empty pattern
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `worlds = [""]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.side.worlds`

#### Scenario: A character that no world id holds
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `worlds = ["alpha/a_b*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `outputs.side.worlds` and `alpha/a_b*`

#### Scenario: A list of worlds at both limits
- **GIVEN** a layout file whose output `side` has `worlds` with 32 patterns, one of them of 129 characters
- **WHEN** mu reads it
- **THEN** mu takes the layout

#### Scenario: A list of 33 worlds
- **GIVEN** a layout file whose output `side` has `worlds` with 33 patterns
- **WHEN** mu reads it
- **THEN** the error names `outputs.side.worlds` and holds `32`

#### Scenario: A pattern of 130 characters
- **GIVEN** a layout file whose output `side` has `worlds` with one pattern of 130 characters
- **WHEN** mu reads it
- **THEN** the error names `outputs.side.worlds` and holds `129`

#### Scenario: A pattern in upper case
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output`, `editor below main`, `output as side right of main` and `[outputs.side]` with `worlds = ["Alpha/*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stdout holds `worlds = ["alpha/*"]`

### Requirement: An output of a set of worlds keeps the notices only with the pattern of every world
IF the list of an output with `worlds` holds no pattern `*`, THEN that output SHALL NOT count as an output that shows the stream `notices`. So a layout whose only output that shows `notices` has a list with no `*` SHALL be bad, and the client SHALL refuse a change that leaves the layout in that state.

#### Scenario: The only notices output of one game
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output as side` and `editor below side`, and `[outputs.side]` with `show = ["pages", "notices"]` and `worlds = ["alpha/*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `notices`

#### Scenario: The only notices output of every world
- **GIVEN** `clients/layouts/mine.toml` holds `place` with the lines `output as side` and `editor below side`, and `[outputs.side]` with `show = ["pages", "notices"]` and `worlds = ["alpha/*", "*"]`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** the exit status is 0

#### Scenario: A command that narrows the only notices output
- **GIVEN** the layout in use holds the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]` and `worlds = ["*"]`
- **WHEN** the user runs `/output-set side worlds alpha/*`
- **THEN** the pane of `side` shows a warning line that contains `notices`
- **AND** `/output-set side` shows `worlds = ["*"]`

### Requirement: A pane with a group shows its tabs in the title row
WHEN the block in front of a pane of `output` has a `group`, the pane SHALL show a title row, also with one output on the screen. The title row SHALL show the names of the blocks of the pane, then ` | `, then the name of each tab of that block. The name of the tab in front SHALL be in square brackets.

#### Scenario: One text pane with a group
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, with `[outputs.main]` `group = "stream"`, and a server has the fake world `alpha/aria`
- **WHEN** the client draws the screen
- **THEN** the first row of the pane shows `[main] | [all]`

### Requirement: An output can group its lines in tabs
WHERE the table of an output sets `group`, the pane of that output SHALL have tabs. The first tab SHALL be `all`, and it SHALL show each line that the output shows, as an output with no `group` does. Each other tab SHALL show the lines of one key, in the order of their arrival. The tab `all` SHALL be in front until a command or a click shows another tab. An output with no `group` SHALL have no tabs.

#### Scenario: All lines in the tab all
- **GIVEN** the current world is the fake world `alpha/aria`, and its layout holds the lines `output`, `editor below main` and `output as comms right of main`, with `[outputs.comms]` `show = ["chan-*"]` and `group = "stream"`
- **WHEN** the user sends `@line [Public] Bob: hi` and `@line [Weather] Rain`
- **THEN** the pane of `comms` shows both lines
- **AND** its title row shows `[comms] | [all] chan-public chan-weather`

#### Scenario: An output with no group
- **GIVEN** the current world is the fake world `alpha/aria`, and its layout holds the lines `output`, `editor below main` and `output as comms right of main`, with `[outputs.comms]` `show = ["chan-*"]`
- **WHEN** the user sends `@line [Public] Bob: hi`
- **THEN** the title row of the pane of `comms` shows `[comms]` and no other name

### Requirement: A group by stream gives a tab for each stream
WHERE an output has `group = "stream"`, each stream of a line that the output shows SHALL key a tab, which comes with the first such line. A line SHALL show in the tab of each of its streams that the output shows, and one time in each. A stream that the output does not show SHALL key no tab. The name of the tab SHALL be the name of the stream.

#### Scenario: A line of two shown streams
- **GIVEN** the current world is the fake world `alpha/aria`, and its layout holds the lines `output` and `editor below main`, with `[outputs.main]` `show = ["main", "chan-*"]` and `group = "stream"`
- **WHEN** the user sends `@line [Public] Bob: hi`, and the core gives the lines of each tab
- **THEN** the tab `main` and the tab `chan-public` each hold the line one time, and the tab `all` holds it one time

#### Scenario: A stream that the output omits
- **GIVEN** the current world is the fake world `alpha/aria`, and its layout holds the lines `output` and `editor below main`, with `[outputs.main]` `show = ["main", "chan-*"]`, `omit = ["chan-ooc"]` and `group = "stream"`
- **WHEN** the user sends `@line [OOC] Bob: hi`
- **THEN** the title row of `main` shows no name `chan-ooc`

### Requirement: A group by player gives a tab for each set of other persons
WHERE an output has `group = "player"`, the set of the names of `page_names` of a line SHALL key a tab, which comes with the first such line. Two names that differ only in case SHALL be one name, and the tab SHALL keep the spelling of its first line. The order of the names SHALL NOT change the key. A line with no `page_names` SHALL show only in the tab `all`. The name of the tab SHALL be the names of its key, in the order of the first line, joined by `+`.

#### Scenario: The two sides of a talk
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`, whose layout holds the lines `output`, `editor below main` and `output as pages right of main`, with `[outputs.pages]` `show = ["pages"]` and `group = "player"`
- **WHEN** the game sends `Bob pages: hi`, and then `You paged Bob with 'hello'`
- **THEN** the title row of `pages` shows `[pages] | [all] Bob`
- **AND** the tab `Bob` holds both lines

#### Scenario: A page to several characters
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`
- **WHEN** the game sends `To (Aria, Carol), Bob pages: hi`, and then `You paged (carol, bob) with 'yes'`
- **THEN** the title row of `pages` shows `[pages] | [all] Carol+Bob`
- **AND** the tab `Carol+Bob` holds both lines

#### Scenario: A line with no other person
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`, whose layout has the output `pages` with `show = ["pages", "main"]` and `group = "player"`
- **WHEN** the game sends `A bell rings.` and `Bob whispers “hi”`
- **THEN** the title row of `pages` shows `[pages] | [all]` and no other name

### Requirement: A tab of an output with worlds belongs to one world
WHERE an output has both `worlds` and `group`, the world of a line SHALL be part of the key of its tab. The name of such a tab SHALL start with the character part of the world name and `:`, such as `aria:Bob` or `aria:chan-public`. A notice of the client SHALL key no tab.

#### Scenario: A notice of the client
- **GIVEN** the layout in use holds the output `main` with `show = ["*"]`, `worlds = ["*"]` and `group = "stream"`
- **WHEN** the client core adds a notice
- **THEN** the tab `all` of `main` holds the notice, and the pane has no tab beside `all`

#### Scenario: One person in two worlds
- **GIVEN** the configured worlds `alpha/aria` and `beta/bryn` of the type `tinymux`, and the layout of each holds the output `pages` with `show = ["pages"]`, `worlds = ["*"]` and `group = "player"`
- **WHEN** the game of each world sends `Bob pages: hi`
- **THEN** the title row of `pages` shows `[pages] | [all] aria:Bob bryn:Bob`

### Requirement: A pane keeps at most 32 tabs
A pane SHALL keep at most 32 tabs beside the tab `all`, in the order in which they came. IF a line has a key with no tab and the pane holds 32 tabs, THEN the line SHALL show only in the tab `all` and in the tabs of its other keys that exist. The core SHALL make no notice for it.

#### Scenario: The 33rd channel
- **GIVEN** the current world is the fake world `alpha/aria`, and its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`
- **WHEN** the user sends one line `@line [C<n>] hi` for each `<n>` from 1 to 33
- **THEN** the pane of `comms` has 32 tabs beside `all`, and none of them is `chan-c33`
- **AND** the tab `all` holds the line `[C33] hi`

### Requirement: A tab lasts until the layout on the screen changes
The tabs of a pane SHALL stay until the client stops, or the layout on the screen loses the output of the pane or changes its `group`, `show`, `omit` or `worlds`. Then the core SHALL drop each tab beside `all` with its lines, and the tab `all` SHALL be in front. Another change of the layout SHALL keep the tabs. Later lines SHALL make new tabs. WHEN a client starts, the lines that the core loads from the journal SHALL make the tabs, as new lines do.

#### Scenario: A new layout drops the tabs
- **GIVEN** the current world is the fake world `alpha/aria`, its layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi`
- **WHEN** a configuration gives the current world another layout whose output `comms` has `show = ["chan-p*"]`, and the core gives a snapshot
- **THEN** the pane of `comms` has no tab beside `all`

#### Scenario: A new client makes the tabs from the journal
- **GIVEN** a server with the fake world `alpha/aria`, whose game sent `[Public] Bob: hi`, and a layout with the output `comms` with `show = ["chan-*"]` and `group = "stream"`
- **WHEN** a second client starts
- **THEN** its title row of `comms` shows `[comms] | [all] chan-public`

#### Scenario: A resize keeps the tabs
- **GIVEN** the layout in use has the output `comms` with `group = "stream"` right of `main`, whose tab `chan-public` is in front
- **WHEN** the user runs `/block-size comms 40%`
- **THEN** the tab `chan-public` of `comms` is still in front

#### Scenario: A binding keeps the tabs
- **GIVEN** the layout in use has the output `pages` with `group = "player"` and the editor `reply`, and the tab `Bob` of `pages` is in front
- **WHEN** the user runs `/editor-set reply to pages`
- **THEN** the tab `Bob` of `pages` is still in front, and the line below `reply` holds `to Bob`

### Requirement: A bad group makes its layout bad
IF the table of an output sets `group` to a value other than `stream` and `player`, THEN the layout SHALL be bad, and the error SHALL name the table and the field, such as `outputs.comms.group`.

#### Scenario: An unknown group
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, with `[outputs.main]` `group = "world"`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml`, `outputs.main.group` and `world`

#### Scenario: The two values
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as pages right of main`, with `[outputs.main]` `group = "stream"` and `[outputs.pages]` `group = "player"`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** the exit status is 0, and stdout holds `group = "stream"` and `group = "player"`

### Requirement: A renamed block keeps its lines
WHEN a block of the layout on the screen is renamed, its panes SHALL keep their lines, unfinished line and tabs under the new name, and an editor SHALL keep its text for each world and the input focus. WHEN the old layout comes back, after an undo, `arrange-cancel` or a failed save, they SHALL go back too.

#### Scenario: The lines stay
- **GIVEN** the pane of `main-2` shows `[Public] Bob: hi`
- **WHEN** the user renames `main-2` to `channels`
- **THEN** the pane of `channels` shows `[Public] Bob: hi`

#### Scenario: The text stays
- **GIVEN** the editor `scratch` has the input focus and holds `draft`
- **WHEN** the user runs `/block-rename scratch notes`
- **THEN** the editor `notes` holds `draft` and has the input focus

#### Scenario: A failed save
- **GIVEN** the pane of `main-2` holds a line, and the server refuses the next save
- **WHEN** the user runs `/block-rename main-2 channels`
- **THEN** the pane of `main-2` shows the line again

#### Scenario: Esc in the mode
- **GIVEN** arrange mode renamed `main-2`, which holds a line, to `channels`
- **WHEN** the user presses Esc two times
- **THEN** the pane of `main-2` shows the line

#### Scenario: A tab stays
- **GIVEN** `comms` has `group = "stream"`, and its tab `chan-public` is in front with a line
- **WHEN** the user runs `/block-rename comms talk`, and then takes it back in arrange mode with a second rename and `ctrl+z`
- **THEN** after each step the pane keeps the tab, its line and its place in front

#### Scenario: The front of a stack
- **GIVEN** a stack of `main` and `main-2` with `main-2` in front
- **WHEN** the user renames `main-2`, and then `main`
- **THEN** the same pane is still in front

### Requirement: Other clients follow a rename
WHEN a client takes a configuration in which the server names renames of its layout, the client SHALL apply each one that it has not applied, in their order, as for its own rename.

#### Scenario: A second client
- **GIVEN** two clients show the player layout `mine`, and the pane of `main-2` of the second holds a line
- **WHEN** the first client renames `main-2` to `channels`
- **THEN** the pane of `channels` of the second client shows the line

#### Scenario: Two renames in one save
- **GIVEN** two clients show `mine` with the outputs `main-2` and `main-3`, each with a line
- **WHEN** the first client renames both in one session of arrange mode and saves
- **THEN** each renamed pane of the second client shows its own line

#### Scenario: From the shell
- **GIVEN** a client shows `mine`, and the pane of `main-2` holds a line
- **WHEN** the user runs `mu layout block-rename mine main-2 channels`
- **THEN** the pane of `channels` shows the line

#### Scenario: A later save with no rename
- **GIVEN** two clients show `mine`, and the pane of `main-2` of the second holds a line
- **WHEN** the first renames `main-2` and then sets a size, and the second gets one configuration for both
- **THEN** the renamed pane of the second shows the line

#### Scenario: A layout that the client did not show
- **GIVEN** a client on the built-in layout `default`, and another client saved `default` as a new layout with a rename of `main`
- **WHEN** the first client later chooses that layout from `mine`
- **THEN** no pane of `mine` loses its lines

### Requirement: A renamed block joins a shared pane
The layouts in use that have an output with the same name and the same list of `worlds` share one pane. WHEN one of these layouts renames that output, the lines of the pane SHALL move to the new name. IF another layout in use already has the new name with the same list, and that pane holds a line, THEN no lines SHALL move, and the renamed block SHALL show that pane as it is. A rename that arrange mode or a failed save takes back SHALL undo what that rename did.

#### Scenario: The same rename in two layouts
- **GIVEN** `alpha/aria` uses `mine` and `beta/bryn` uses `other`, both have the output `main-2` with `worlds = ["*"]`, and its pane holds a line
- **WHEN** the user renames `main-2` to `channels` in `mine`, and then in `other`
- **THEN** the pane of `channels` shows the line for both worlds

#### Scenario: Esc after the block joined
- **GIVEN** the same two layouts, where `mine` already has the name `channels`
- **WHEN** the user renames `main-2` to `channels` in arrange mode in `other`, and presses Esc two times
- **THEN** the pane of `channels` shows the line for `alpha/aria`

### Requirement: An editor beside another block takes a width
WHERE a line places an editor left or right of its anchor, or at the left or the right edge, the line SHALL take a width after a comma: a percent from `10%` to `90%` of the split, or a whole count of columns from 1. The line SHALL also take a width and a `max` together, with the width first. An editor there with no width SHALL share the rest of its split. A block that a line places left or right of an editor SHALL take its size by the same rules as beside an output.

#### Scenario: A width on a second editor
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, 37%`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the pane of `editor` takes columns 1 to 50 of row 24, and the pane of `scratch` takes columns 52 to 80

#### Scenario: A count of columns on an editor
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch left of editor, 20`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the pane of `scratch` takes columns 1 to 20 of row 24, and the pane of `editor` takes columns 22 to 80

#### Scenario: An editor along the left edge
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch at left, 25%`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the pane of `scratch` takes columns 1 to 20 of rows 1 to 24

#### Scenario: A width and a max together
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor, 37%, max 3`, and `scratch` has the input focus
- **WHEN** the user types five lines with Ctrl+J between them, in a terminal of 80 columns and 24 rows
- **THEN** the pane of `scratch` takes columns 52 to 80 of rows 22 to 24

#### Scenario: Both sizes read back
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `editor as scratch right of editor,37%,max 3`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stdout holds `3. editor as scratch right of editor, 37%, max 3`

#### Scenario: The max before the width
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `editor as scratch right of editor, max 3, 37%`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3`, `37%` and `before`

#### Scenario: Two sizes on an output
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as side right of main, 30%, max 3`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3`, `max 3` and `editor`

#### Scenario: A width out of range
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `editor as scratch right of editor, 95%`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3` and `95%`

### Requirement: An editor takes rows only from its own split
WHEN an editor grows, it SHALL take the rows from the parts of its split of rows that share the rest, until each has its smallest size. A part with a size, another editor, `tabs` or `statusline` after the editor SHALL give rows next. Such a part before the editor SHALL keep its rows, and the editor SHALL stop at the rows that are left. If a part that gives rows holds columns, each column SHALL get shorter. A pane outside that split SHALL keep its rows.

#### Scenario: A column beside the editor keeps its rows
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main and editor, 37%`, in a terminal of 80 columns and 24 rows
- **WHEN** the user types eight lines with Ctrl+J between them
- **THEN** the pane of `main` takes rows 1 to 15, and the editor takes rows 17 to 24
- **AND** the pane of `chat` takes rows 1 to 24, as before

#### Scenario: Two columns above the editor
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as chat right of main, 37%`, in a terminal of 80 columns and 24 rows
- **WHEN** the user types eight lines with Ctrl+J between them
- **THEN** the pane of `main` and the pane of `chat` each take rows 1 to 15

#### Scenario: A part with a size above the editor
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as log above main, 25%`, in a terminal of 80 columns and 24 rows
- **WHEN** the user types eight lines with Ctrl+J between them
- **THEN** the pane of `log` takes rows 1 to 6, as before, and the pane of `main` takes rows 8 to 15

#### Scenario: A large part with a size above the editor
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as log above main, 60%`, in a terminal of 80 columns and 24 rows
- **WHEN** the user types eight lines with Ctrl+J between them
- **THEN** the pane of `log` takes rows 1 to 14, as before, and the pane of `main` takes rows 16 to 17
- **AND** the editor takes rows 19 to 24

#### Scenario: Editors one above the other
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `editor as notes below editor` and `editor as scratch below notes`, in a terminal of 80 columns and 24 rows
- **WHEN** the user types eight lines with Ctrl+J between them in `editor`, then in `notes`, then in `scratch`
- **THEN** the pane of `editor` takes rows 4 to 11, and the pane of `notes` takes rows 13 to 20
- **AND** the pane of `scratch` takes rows 22 to 24, and the pane of `main` takes rows 1 to 2

### Requirement: A small screen takes only a quit and its answer
On a screen under 40 columns or under 8 rows, only a key of `client-quit` that is no key sequence, and then a key of the confirm context, SHALL act. Each other key, each paste and each mouse event SHALL do nothing. A key sequence that waits for its next key SHALL end with no entry run.

#### Scenario: Typing does nothing
- **GIVEN** the client runs in a terminal of 30 columns and 24 rows with the fake world `alpha/aria`, and the editor holds `draft`
- **WHEN** the user types `hi` and presses Enter, and then the terminal becomes 80 columns and 24 rows
- **THEN** the server records no player event, and the editor holds `draft`

#### Scenario: A paste does nothing
- **GIVEN** the client runs in a terminal of 30 columns and 24 rows, and the editor is empty
- **WHEN** the user pastes `hello`, and then the terminal becomes 80 columns and 24 rows
- **THEN** the editor is empty

#### Scenario: Quit works
- **GIVEN** the client runs with the built-in keys in a terminal of 30 columns and 24 rows
- **WHEN** the user presses Ctrl+C, and then Enter
- **THEN** the client exits with status 0

#### Scenario: Esc keeps the client
- **GIVEN** the client runs with the built-in keys in a terminal of 30 columns and 24 rows, one line of `alpha/aria` waits to be sent, and the user pressed Ctrl+C
- **WHEN** the user presses `x`, Ctrl+C and then Esc
- **THEN** the client still runs, the line still waits to be sent, and row 1 shows `need 40x8, have 30x24`

#### Scenario: A question of the command on a small screen
- **GIVEN** the client runs with the built-in keys in a terminal of 80 columns and 24 rows, one line of `alpha/aria` waits to be sent, and `/client-quit` opened the box with the title `leave the client?`
- **WHEN** the terminal becomes 39 columns and 24 rows
- **THEN** row 1 shows `1 unsent; leave? enter yes, esc no`, and the client still runs

#### Scenario: A key sequence ends
- **GIVEN** the client runs in a terminal of 80 columns and 24 rows with the built-in keys, and the user pressed Ctrl+G
- **WHEN** the terminal becomes 30 columns and 24 rows, the user presses `h`, and the terminal becomes 80 columns and 24 rows
- **THEN** the editor is empty, and a key `h` after that goes into the editor

### Requirement: A layout can set the target of an editor
The table `[editors.<name>]` of a layout SHALL hold only `to`, the name of an output. IF the table has another field, names a block that is not an editor, or `to` is no block name, THEN the layout SHALL be bad, and the error SHALL name the table. A `to` that names no output of the plan SHALL NOT make the layout bad.

#### Scenario: A table of an editor
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and `[editors.editor]` with `to = "pages"`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stdout holds `[editors.editor]` and `to = "pages"`

#### Scenario: A table of an output
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and `[editors.main]` with `to = "main"`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `editors.main`

#### Scenario: Another field
- **GIVEN** `clients/layouts/mine.toml` holds the line `editor` and `[editors.editor]` with `from = "main"`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `from`
