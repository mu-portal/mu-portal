# Spec Delta

## MODIFIED Requirements

### Requirement: An editor gets its draft back
A draft is the unsent text of one editor of one world, and for a bound editor of one target. WHEN a client shows an editor of a world for the first time in its run, and a free draft of that world, that editor name and that target exists, the client SHALL put the newest one in the editor, with the cursor at the end. A draft is free if no running client holds it. The client then holds the draft.

#### Scenario: A quit and a restart
- **GIVEN** the current world is `alpha/aria`, and its editor holds the two lines `one` and `two`
- **WHEN** the user quits the client and starts it again
- **THEN** the editor holds the two lines `one` and `two`, and the cursor is after `two`

#### Scenario: A kill
- **GIVEN** the client saved the draft `one` of `alpha/aria`
- **WHEN** the signal SIGKILL ends the client, and the user starts it again
- **THEN** the editor holds `one`

#### Scenario: Two editors
- **GIVEN** a layout with the editors `editor` and `notes`, which hold `one` and `two` for `alpha/aria`
- **WHEN** the user quits the client and starts it again
- **THEN** `editor` holds `one`, and `notes` holds `two`

#### Scenario: Two worlds
- **GIVEN** the editor holds `one` for `alpha/aria` and `two` for `beta/bryn`
- **WHEN** the user quits the client, starts it again and goes to `beta/bryn`
- **THEN** the editor holds `two`

#### Scenario: A rename of the world
- **GIVEN** the client quit with the draft `one` for `alpha/aria`
- **WHEN** the server renames the world to `alpha/anna`, and the user starts the client
- **THEN** the editor of `alpha/anna` holds `one`

#### Scenario: A layout that comes later
- **GIVEN** a free draft `two` of the editor `notes` of `alpha/aria`, and a layout with no `notes`
- **WHEN** the user changes to a layout with `notes`
- **THEN** `notes` holds `two`

#### Scenario: A draft of a conversation after a restart
- **GIVEN** the editor `reply`, bound to an output of pages, holds `yes, one mom` for the tab `Bob` of `alpha/aria`, and the draft is saved
- **WHEN** the user quits, starts `mu client` again and clicks the tab `Bob`
- **THEN** `reply` holds `yes, one mom`, and on the tab `all` it does not
