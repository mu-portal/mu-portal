## MODIFIED Requirements

### Requirement: A snapshot names the pane of a world
A snapshot SHALL name the pane of the current world, or of no world when there is no current world, by the rule of the requirement "The pane of a world" of the capability client-layout. It SHALL give the name of the block of that pane, and the snapshot SHALL hold the pane of that block. The core SHALL make that pane when it starts, when a world comes, and when the layout on the screen or the current world changes, so the snapshot always names a pane that exists.

#### Scenario: A layout with main
- **GIVEN** a core with the layout `default` and the world `alpha/aria`, which is the current world
- **WHEN** the client takes a snapshot
- **THEN** the snapshot names the block `main`, and the snapshot holds the pane of `main` of `alpha/aria`

#### Scenario: A layout with no main
- **GIVEN** a core with the world `alpha/aria`, which is the current world, and its layout holds the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the client takes a snapshot
- **THEN** the snapshot names the block `side`, and the snapshot holds the pane of `side` of `alpha/aria`

#### Scenario: No world and a layout with no main
- **GIVEN** a core whose first list of the worlds is empty, and the field `layout` names a layout with the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the client takes a snapshot
- **THEN** the snapshot names the block `side`, and the snapshot holds the pane of `side` of no world

#### Scenario: A hide of main moves the pane of the world
- **GIVEN** a core with the world `alpha/aria`, which is the current world, and its layout holds the lines `output`, `editor below main` and `output as notices right of main`
- **WHEN** the client runs the command `/block-hide main`, and takes a snapshot
- **THEN** the snapshot names the block `notices`, and the snapshot holds the pane of `notices` of `alpha/aria`

#### Scenario: A move of the focus to a world with no main
- **GIVEN** a core with the worlds `alpha/aria` and `beta/bryn`, `alpha/aria` is the current world and has the layout `default`, and a `[world-layouts]` entry gives `beta/bryn` a layout with the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the client runs the entry `world-next`, and takes a snapshot
- **THEN** the snapshot names the block `side`, and the snapshot holds the pane of `side` of `beta/bryn`

#### Scenario: A new block in front of the stack
- **GIVEN** a core with the world `alpha/aria`, which is the current world, and its layout holds the lines `output as side`, `editor below side` and `output as chat with side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the client runs the entry `pane-next`, and takes a snapshot
- **THEN** the snapshot names the block `chat`, and the snapshot holds the pane of `chat` of `alpha/aria`

### Requirement: A change of the layout needs the shown layout
IF another world is the current world in the core than the client showed, or if the layout on the screen has another id, THEN a command that changes, saves or chooses the layout of the screen SHALL change nothing and save nothing. A warning SHALL have the text `the layout on the screen changed first, so this command changed nothing`. The command `layout-use` sets the layout of the device, so it SHALL run in each case.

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
- **THEN** the core asks the server to set `mine` for the layout of the device, and no warning about the layout on the screen comes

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
