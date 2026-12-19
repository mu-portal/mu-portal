# Spec Delta

## MODIFIED Requirements

### Requirement: Each front end runs an entry the same way
A key, a command and the entry view SHALL only choose an entry and its argument. The client SHALL run the entry the same way for each of them. An entry that acts on the text of the editor SHALL NOT run from a command, because the command is that text. A key can run every entry that needs no argument, an editing entry included. The palette layout of the entry view can run every entry, an editing entry included.

#### Scenario: A key and a command give the same focus
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the world in focus is `alpha/aria`
- **WHEN** the user presses Alt+Right, or types `/focus-next` and presses Enter
- **THEN** in both cases the top row shows `[beta/bryn]`

#### Scenario: An editing entry is not a command
- **WHEN** the user types `/undo` and presses Enter
- **THEN** the screen shows a warning line that contains `not a command`
- **AND** the editor holds `/undo`

#### Scenario: The palette and a key give the same focus
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the world in focus is `alpha/aria`
- **WHEN** the user presses Ctrl+Shift+P, types `focus-next` and presses Enter
- **THEN** the top row shows `[beta/bryn]`, as after Alt+Right
