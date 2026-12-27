# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
