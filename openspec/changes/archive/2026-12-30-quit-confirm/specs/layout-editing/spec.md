## MODIFIED Requirements

### Requirement: The default keys of arrange mode
By default, the arrange context SHALL bind no wheel step, and only these keys to the `arrange-` entries of these names: Ctrl+S `save`, Esc `cancel`, `h` or Left `left`, `j` or Down `below`, `k` or Up `above`, `l` or Right `right`, `,` `rename`, `.` `show`, `w` `save-as`, `=` `stack`, `>` `grow`, `<` `shrink`, `-` `hide`, `plus` `add`, and the other letters to `pick-`. Ctrl+Z SHALL run `editor-undo`, and Ctrl+C and Ctrl+D `client-quit`.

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
