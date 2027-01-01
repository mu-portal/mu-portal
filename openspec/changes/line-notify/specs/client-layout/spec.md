# Spec Delta

## MODIFIED Requirements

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
