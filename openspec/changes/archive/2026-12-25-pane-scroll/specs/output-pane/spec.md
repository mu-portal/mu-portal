# Spec Delta

## ADDED Requirements

### Requirement: A scrolled pane marks the newer lines below
WHILE a pane is away from its bottom and holds a finished line that came after the pane was last at its bottom, the last cell of its scroll bar SHALL show `↓`. A scroll bar of fewer than two rows SHALL show no mark. A change of the unfinished line SHALL NOT count as a line.

#### Scenario: A new line below a scrolled pane
- **GIVEN** a pane 3 rows high that holds the lines `1` to `10`, scrolled back so that it shows `4`, `5` and `6`
- **WHEN** the line `11` arrives, and the pane renders
- **THEN** the last cell of the scroll bar shows `↓`
- **AND** the rows still show `4`, `5` and `6`

#### Scenario: A scroll with no new line
- **GIVEN** a pane 3 rows high that holds the lines `1` to `10` and is at its bottom
- **WHEN** the user scrolls it back one row, and the pane renders
- **THEN** no cell of the scroll bar shows `↓`

#### Scenario: Forward, but not to the bottom
- **GIVEN** the pane of the scenario "A new line below a scrolled pane", with the mark
- **WHEN** the user scrolls it forward by one row
- **THEN** the last cell of the scroll bar still shows `↓`

#### Scenario: The mark goes at the bottom
- **GIVEN** the pane of the scenario "A new line below a scrolled pane", with the mark
- **WHEN** the pane returns to the bottom, and the user then scrolls it back one row
- **THEN** no cell of the scroll bar shows `↓`

#### Scenario: An unfinished line gives no mark
- **GIVEN** a pane 3 rows high that holds the lines `1` to `10` and is scrolled back
- **WHEN** the unfinished line `Name: ` arrives, and the pane renders
- **THEN** no cell of the scroll bar shows `↓`

#### Scenario: The mark above an unfinished line
- **GIVEN** a pane 4 rows high that holds the lines `1` to `10` and is scrolled back
- **WHEN** the line `11` and the unfinished line `Name: ` arrive, and the pane renders
- **THEN** the last row shows `Name: `, and the last cell of the row above it shows `↓`

#### Scenario: A scroll bar of one row
- **GIVEN** a pane 1 row high that holds the lines `1` to `10` and is scrolled back
- **WHEN** the line `11` arrives, and the pane renders
- **THEN** no cell of the scroll bar shows `↓`

#### Scenario: A pane with room for the unfinished line only
- **GIVEN** a pane 1 row high that holds the lines `1` to `10` and is scrolled back, below a row that shows the text `title`
- **WHEN** the line `11` and the unfinished line `Name: ` arrive, and the pane renders
- **THEN** the row of the pane shows `Name: `, and the row above it still shows `title`
