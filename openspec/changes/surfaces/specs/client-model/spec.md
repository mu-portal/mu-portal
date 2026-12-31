# Spec Delta

## MODIFIED Requirements

### Requirement: A change of the layout needs the shown layout
IF another world is the current world in the core than the client showed, or if the layout on the screen has another id, THEN a command that changes, saves or chooses the layout of the screen SHALL change nothing and save nothing. A warning SHALL have the text `the layout on the screen changed first, so this command changed nothing`. The command `layout-use` sets the layout of the surface, so it SHALL run in each case.

#### Scenario: Each command after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the current world another layout
- **WHEN** the client runs, with a good argument, one of the commands `block-place`, `block-hide`, `block-size`, `output-set` with a new value, `quiet-set` with a new value, `plan-insert`, `plan-delete`, `plan-edit`, `layout-save`, `layout-use-world`, `layout-forget` and `layout-next`
- **THEN** the layout stays, the core makes no call to the server, and the warning comes

#### Scenario: Each command after a move of the focus
- **GIVEN** the client showed `alpha/aria` as the current world, and `beta/bryn` is the current world in the core with the same layout
- **WHEN** the client runs, with a good argument, one of the commands `block-place`, `block-hide`, `block-size`, `output-set` with a new value, `quiet-set` with a new value, `plan-insert`, `plan-delete`, `plan-edit`, `layout-save`, `layout-use-world`, `layout-forget` and `layout-next`
- **THEN** the layout stays, the core makes no call to the server, and the warning comes

#### Scenario: A typed command after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the current world another layout
- **WHEN** the client gives the text `/plan-delete 2`
- **THEN** the core did not take the text, the layout stays, and no history holds the text

#### Scenario: A bad argument after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the current world another layout
- **WHEN** the client runs the command `plan-delete` with `0`
- **THEN** the layout stays, and the warning is the one about the layout on the screen

#### Scenario: A layout of the device after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the current world another layout
- **WHEN** the client runs the command `layout-use` with `mine`
- **THEN** the core asks the server to set `mine` for the layout of the surface, and no warning about the layout on the screen comes

#### Scenario: The layout is the shown one
- **GIVEN** the client took a snapshot, and then the game sent a line and another world got the unseen mark
- **WHEN** the client runs the command `block-place` with the sentence `output as side right of main`
- **THEN** the layout holds `side`, and the core saves it

#### Scenario: The shown layout came back
- **GIVEN** the client took a snapshot, and then a configuration gave another layout and the next one gave the first layout again, with no snapshot between them
- **WHEN** the client runs the command `block-hide` for a block of that layout
- **THEN** the layout does not hold the block

#### Scenario: A command that only prints
- **GIVEN** the client took a snapshot, and then a configuration gave the current world another layout
- **WHEN** the client runs `plan-show`, `quiet-set` with no value, or `output-set` with the name of an output alone
- **THEN** the core prints the answer for the layout that it holds now, and no warning comes

### Requirement: The next layout starts at the key press
The command `layout-next` SHALL ask the server for the names of the layouts. WHEN the names come, the core SHALL set the layout after the one that the screen had at the command, for the choice that the screen had at the command. A later change of the current world or a later change of the layout SHALL NOT change that.

#### Scenario: The focus moves before the names come
- **GIVEN** `alpha/aria` is the current world and has an entry of its own with the layout `default`, `beta/bryn` has no entry, and the client ran the command `layout-next`
- **WHEN** the current world changes to `beta/bryn`, and then the server gives the names `default` and `mine`
- **THEN** the core asks the server to set `mine` for the entry of `alpha/aria`, and it makes no other call for a layout

#### Scenario: The layout changes before the names come
- **GIVEN** the settings of the surface hold `layout = "default"`, which is on the screen, and the client ran the command `layout-next`
- **WHEN** a configuration puts the layout `mine` on the screen, and then the server gives the names `default`, `mine` and `wide`
- **THEN** the core asks the server to set `mine` for the layout of the surface, and not `wide`

#### Scenario: The names come at once
- **GIVEN** the settings of the surface hold `layout = "default"`, which is on the screen, and the client ran the command `layout-next`
- **WHEN** the server gives the names `default` and `mine`
- **THEN** the core asks the server to set `mine` for the layout of the surface
