# Spec Delta

## ADDED Requirements

### Requirement: A snapshot names the pane of a world
A snapshot SHALL name the pane of the world in focus, or of no world when no world has the focus, by the rule of the requirement "The pane of a world" of the capability client-layout. It SHALL give the id of the block of that pane, and the snapshot SHALL hold the pane of that block. The core SHALL make that pane when it starts, when a world comes, and when the layout on the screen or the focus changes, so the snapshot always names a pane that exists.

#### Scenario: A layout with main
- **GIVEN** a core with the layout `default` and the world `alpha/aria`, which has the focus
- **WHEN** the client takes a snapshot
- **THEN** the snapshot names the block `main`, and the snapshot holds the pane of `main` of `alpha/aria`

#### Scenario: A layout with no main
- **GIVEN** a core with the world `alpha/aria`, which has the focus, and its layout holds the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the client takes a snapshot
- **THEN** the snapshot names the block `side`, and the snapshot holds the pane of `side` of `alpha/aria`

#### Scenario: No world and a layout with no main
- **GIVEN** a core whose first list of the worlds is empty, and the field `layout` names a layout with the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the client takes a snapshot
- **THEN** the snapshot names the block `side`, and the snapshot holds the pane of `side` of no world

#### Scenario: A hide of main moves the pane of the world
- **GIVEN** a core with the world `alpha/aria`, which has the focus, and its layout holds the lines `output`, `editor below main` and `output as notices right of main`
- **WHEN** the client runs the command `/pane hide main`, and takes a snapshot
- **THEN** the snapshot names the block `notices`, and the snapshot holds the pane of `notices` of `alpha/aria`

#### Scenario: A move of the focus to a world with no main
- **GIVEN** a core with the worlds `alpha/aria` and `beta/bryn`, `alpha/aria` has the focus and the layout `default`, and a `[world-layouts]` entry gives `beta/bryn` a layout with the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the client runs the entry `focus-next`, and takes a snapshot
- **THEN** the snapshot names the block `side`, and the snapshot holds the pane of `side` of `beta/bryn`

#### Scenario: A new block in front of the stack
- **GIVEN** a core with the world `alpha/aria`, which has the focus, and its layout holds the lines `output as side`, `editor below side` and `output as chat with side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the client runs the entry `pane-next`, and takes a snapshot
- **THEN** the snapshot names the block `chat`, and the snapshot holds the pane of `chat` of `alpha/aria`
