# Spec Delta

## MODIFIED Requirements

### Requirement: Arrange mode marks each block
The command `/arrange-start` and the entry `arrange-start`, with the default key Alt+L, SHALL start arrange mode. In arrange mode, each block on the screen SHALL show a mark. The last row of the screen SHALL show the keys of the mode. Typed text SHALL NOT reach the editor, and the editor SHALL keep its text. Events of the worlds SHALL still show.

#### Scenario: The letters
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the tabs show the badge `A`, the editor shows the badge `C`, and the statusline shows the badge `D`
- **AND** the output shows the large mark `B`
- **AND** the last row contains `enter` and `esc`

#### Scenario: Typing in arrange mode
- **GIVEN** the user typed `draft` and then pressed Alt+L
- **WHEN** the user presses `z`, and then Esc
- **THEN** the editor holds `draft`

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

### Requirement: The default keys of arrange mode
By default, the arrange context SHALL bind only these keys, and no wheel step:

- Enter to `arrange-save`, and Esc to `arrange-cancel`
- `h` and Left to `arrange-left`, `j` and Down to `arrange-below`, `k` and Up to `arrange-above`, `l` and Right to `arrange-right`
- the letters of the default marks to pick entries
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

### Requirement: The marks and the last row show the keys of the arrange keymap
The mark of the block in slot N, in the order of the screen, SHALL be the first key bound to `arrange-pick-N`. The mark SHALL be the key name in uppercase, such as `A` or `F2`. A block whose slot has no key and no wheel step SHALL show no mark. The last row SHALL name each key of the mode by its key name, and the key `plus` as `+`.

#### Scenario: A rebound pick key moves the mark
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"f2" = "arrange-pick-1"` and `"a" = "none"`, and the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the tabs show the badge `F2`

#### Scenario: The last row follows a rebind
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"s" = "arrange-save"` and `"enter" = "none"`, and the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the last row contains `s save`
- **AND** the last row does not contain `enter`

#### Scenario: The plus key
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the last row contains `+ add`, and it does not contain `plus`

## ADDED Requirements

### Requirement: The default marks skip the movement letters
By default, the arrange context SHALL bind the 22 letters from `a` to `z` without `h`, `j`, `k` and `l`, in the order of the alphabet, to `arrange-pick-1` to `arrange-pick-22`. The entries `arrange-pick-23` to `arrange-pick-26` SHALL have no default key.

#### Scenario: A movement letter is no mark
- **GIVEN** the layout `default` is in use, and arrange mode is on
- **WHEN** the user presses `h`
- **THEN** no block is picked, and the last row starts with ` ARRANGE`

#### Scenario: The mark of the eighth block
- **GIVEN** the layout in use holds the lines `output`, `output as b right of main`, `output as c right of b`, `output as d right of c`, `output as e right of d`, `output as f right of e`, `output as g right of f` and `editor at bottom`
- **WHEN** the user presses Alt+L, and then `i`
- **THEN** the editor shows the badge `I`
- **AND** the last row starts with ` I editor`

### Requirement: A wheel step names a mark or a part that has no key
IF `arrange-pick-N` has no key and has a wheel step, THEN the mark of slot N SHALL be the name of its first wheel step in uppercase. IF an entry of a part of the last row has no key and has a wheel step, THEN the part SHALL show the name of that step. A part whose entries have neither SHALL be left out.

#### Scenario: A pick slot bound to a wheel step
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"wheel-up" = "arrange-pick-1"` and `"a" = "none"`, and the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the tabs show the badge `WHEEL-UP`
- **AND** the last row does not contain `no key`

#### Scenario: A part bound to a wheel step
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"wheel-down" = "arrange-save"` and `"enter" = "none"`, and the layout `default` is in use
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

### Requirement: A border moves in arrange mode
WHEN the user drags a rule, a divider or a title row that a drag can move in arrange mode, the border SHALL follow the mouse with the limits of a drag outside the mode. The release SHALL save nothing, and the whole drag SHALL be one step of the undo list of the mode. WHILE the mouse is over such a border or drags it, the client SHALL draw it in the style `rule-active`. IF the mode ends during the drag, THEN the drag SHALL end too, and a later report of the mouse SHALL change nothing.

#### Scenario: A drag of a divider in the mode
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses the left button on the divider, drags to column 40 and releases
- **THEN** the divider is in column 40
- **AND** arrange mode is still on, and the client asked the server for no save

#### Scenario: Enter saves the new size
- **GIVEN** the client of the scenario "A drag of a divider in the mode"
- **WHEN** the user presses Enter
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

#### Scenario: Enter during a drag
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, arrange mode is on, and the user pressed the left button on the divider and dragged to column 40
- **WHEN** the user presses Enter with the button down
- **THEN** arrange mode is off, and the client asks the server for one save
- **WHEN** the user moves the mouse to column 30 and releases the button
- **THEN** the divider is in column 40, and the client asks the server for no save

#### Scenario: Esc during a drag
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, arrange mode is on, and the user pressed the left button on the divider and dragged to column 40
- **WHEN** the user presses Esc with the button down
- **THEN** arrange mode is off, and the divider is in column 56
- **WHEN** the user moves the mouse to column 30 and releases the button
- **THEN** the divider is in column 56, and the server got no save

### Requirement: The start of arrange mode ends a drag of a border
WHEN arrange mode starts while a drag of a border is on, the client SHALL first end the drag as a release ends it: the size on the screen SHALL stay, and the client SHALL save it. The mode SHALL start from that layout. A later report of the mouse SHALL NOT go on with the drag.

#### Scenario: The mode starts during a drag
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and the user pressed the left button on the divider and dragged to column 51
- **WHEN** the user presses Alt+L with the button down
- **THEN** arrange mode is on, and the divider is in column 51
- **AND** the client asks the server for one save, and its plan holds a line `output as notices right of main` with a whole percent larger than 30%

#### Scenario: The old layout does not come back
- **GIVEN** the client of the scenario "The mode starts during a drag", with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user presses `a` and `-`, releases the button, and presses Enter and then Ctrl+N
- **THEN** the tabs do not show, and the divider is in column 51

#### Scenario: A late release saves nothing
- **GIVEN** the client of the scenario "The mode starts during a drag"
- **WHEN** the user presses `a`, `-` and Enter with the button down, and then moves the mouse by one column and releases
- **THEN** the client asked the server for one save after Enter, and for none after the release
- **AND** the tabs do not show

#### Scenario: Esc after such a start
- **GIVEN** the client of the scenario "The mode starts during a drag"
- **WHEN** the user presses Esc
- **THEN** arrange mode is off, and the divider is in column 51

### Requirement: The last row of arrange mode names the state and its keys
WHILE arrange mode is on, the last row SHALL hold a label and then parts, each with its keys and a word, joined by ` · `. With no pick, the label SHALL be `ARRANGE`, and the parts SHALL be `mark pick`, add, save and cancel. With a block of the screen picked, the label SHALL be its mark and its id, and the parts SHALL be move, `mark onto`, size, hide and drop. With a second block, the label SHALL name both blocks, and the parts SHALL be side, stack and drop.

#### Scenario: The row with no pick
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the last row is ` ARRANGE  mark pick · + add · enter save · esc cancel`

#### Scenario: The row of a pick
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, with the table `outputs.main` of `show = ["main"]`, in a terminal of 80 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `c`
- **THEN** the last row is ` C notices  h/j/k/l move · mark onto · </> size · - hide · esc drop`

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
- **GIVEN** the layout `default` is in use, arrange mode is on, and the user hid the tabs with `a` and `-`
- **WHEN** the client draws the screen
- **THEN** the last row is ` ARRANGE  mark pick · + add · ctrl+z undo · enter save · esc cancel`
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
IF the last row is wider than the screen, THEN the client SHALL drop whole parts until the row fits. It SHALL drop the last part first that is not the part of `arrange-save` and not the part of `arrange-cancel`. With the default keys and a built-in layout, each form of the row SHALL fit a screen of 80 columns.

#### Scenario: A narrow screen with no pick
- **GIVEN** the layout `default` is in use, in a terminal of 40 columns and 24 rows
- **WHEN** the user presses Alt+L
- **THEN** the last row is ` ARRANGE  enter save · esc cancel`

#### Scenario: A narrow screen with a pick
- **GIVEN** the layout `default` is in use, in a terminal of 40 columns and 24 rows, and arrange mode is on
- **WHEN** the user presses `a`
- **THEN** the last row is ` A tabs  h/j/k/l move · esc drop`

#### Scenario: The row at its own width
- **GIVEN** the layout `default` is in use, in a terminal of 53 columns and 24 rows
- **WHEN** the user presses Alt+L
- **THEN** the last row is ` ARRANGE  mark pick · + add · enter save · esc cancel`

#### Scenario: One column under the width of the row
- **GIVEN** the layout `default` is in use, in a terminal of 52 columns and 24 rows
- **WHEN** the user presses Alt+L
- **THEN** the last row is ` ARRANGE  mark pick · enter save · esc cancel`

#### Scenario: The undo part goes first
- **GIVEN** the layout `default` is in use, in a terminal of 60 columns and 24 rows, arrange mode is on, and the user hid the tabs with `a` and `-`
- **WHEN** the client draws the screen
- **THEN** the last row is ` ARRANGE  mark pick · + add · enter save · esc cancel`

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
