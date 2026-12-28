# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Switch to a world by name`
- TO: `### Requirement: Switch to a world by name or by place`

- FROM: `### Requirement: The entries of a tab are in the group Blocks`
- TO: `### Requirement: The entries of a pane tab are in the group Blocks`

## MODIFIED Requirements

### Requirement: Switch to a world by name or by place
`/world-switch <world>` SHALL make that world the current world. `/world-switch <n>`, with `<n>` one digit from 1 to 9, SHALL make the world at that place in the top row the current world. If no world is at that place, the command SHALL do nothing and show no notice. A text that is no place and names no world SHALL give a warning that names the text.

#### Scenario: Focus by name
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/world-switch beta/bryn` and presses Enter
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A world with a trailing space
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/world-switch beta/bryn ` with a trailing space and presses Enter
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A place
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/world-switch 2` and presses Enter
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: No world at the place
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/world-switch 3` and presses Enter
- **THEN** the top row shows `[alpha/aria]`, and the screen shows no warning line

#### Scenario: A number that is no place
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/world-switch 12` and presses Enter
- **THEN** a warning line contains `no world is named 12`, and the top row shows `[alpha/aria]`

#### Scenario: The digit zero
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/world-switch 0` and presses Enter
- **THEN** a warning line contains `no world is named 0`, and the top row shows `[alpha/aria]`

### Requirement: Each entry name follows the dictionary
Each entry name SHALL be a noun, then a verb, then an optional detail, joined with `-`. The noun SHALL be a noun that the dictionary of the commands lists for the group of the entry, and the verb SHALL be a verb that the dictionary lists. Each noun SHALL belong to one group. A number at the end of a name, as in `arrange-pick-3`, SHALL count as its detail.

#### Scenario: Every entry of the registry
- **WHEN** a test reads each entry of the registry with its group, and the dictionary of the commands
- **THEN** each name starts with a noun of the dictionary for its group, and its second word is a verb of the dictionary

#### Scenario: A noun that belongs to another group
- **GIVEN** a registry with the entry `world-next` in the group `Editor`
- **WHEN** a test checks the registry against the dictionary
- **THEN** the check names `world-next` and the group `Worlds`

#### Scenario: A verb first
- **GIVEN** a registry with the entry `refresh-player-names` in the group `Worlds`
- **WHEN** a test checks the registry against the dictionary
- **THEN** the check names `refresh-player-names`

### Requirement: An old entry name is an unknown command
IF the user types a command with a name that a change renamed or removed, THEN the client SHALL treat it as any unknown command: it SHALL keep the text in the editor and show a warning that names the command. No old name SHALL run an entry. The first word of a command SHALL be its whole entry name: the client SHALL NOT join it with the next word into an entry name.

#### Scenario: A typed old name
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/focus-2` and presses Enter
- **THEN** a warning line holds `focus-2`
- **AND** the top row shows `[alpha/aria]`
- **AND** the editor holds `/focus-2`

#### Scenario: An old name with a word after it
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/search open door` and presses Enter
- **THEN** a warning line holds `unknown command /search`
- **AND** the editor holds `/search open door`

#### Scenario: Two words of an entry name
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/block hide main` and presses Enter
- **THEN** a warning line holds `unknown command /block`
- **AND** the editor holds `/block hide main`

#### Scenario: An old name in the palette
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses Ctrl+Shift+P and types `refresh-player-names`
- **THEN** the view shows no row of `refresh-player-names`

#### Scenario: A typed entry of a place
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/world-switch-2` and presses Enter
- **THEN** a warning line holds `unknown command /world-switch-2`
- **AND** the top row shows `[alpha/aria]`
- **AND** the editor holds `/world-switch-2`

#### Scenario: The typed old name of the tab step
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/tab-next` and presses Enter
- **THEN** a warning line holds `unknown command /tab-next`
- **AND** the editor holds `/tab-next`

#### Scenario: An entry of a place in the palette
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses Ctrl+Shift+P and types `world-switch-2`
- **THEN** the view shows no row of `world-switch-2`

### Requirement: The entries of a pane tab are in the group Blocks
The dictionary of the commands SHALL hold the noun `pane-tab` in the group `Blocks`, and SHALL NOT hold the noun `tab`. The registry SHALL hold the entry `pane-tab-next`, with no argument, and the entry `pane-tab-send`, with a text, both in the group `Blocks`. `pane-tab-send` SHALL run from a command, from the entry view and from a key whose binding gives it a text. It SHALL have no default key.

#### Scenario: The help lists the entries of a tab
- **GIVEN** the client runs on a screen of 120 columns and 200 rows
- **WHEN** the user presses F1
- **THEN** `pane-tab-next` and `pane-tab-send` show under the heading `Blocks`

#### Scenario: The dictionary holds the noun
- **WHEN** a test reads each entry of the registry with its group, and the dictionary of the commands
- **THEN** `pane-tab-next` and `pane-tab-send` pass the check of the dictionary, the dictionary holds the noun `pane-tab` only in the group `Blocks`, and it holds no noun `tab`

#### Scenario: No default key sends a text
- **WHEN** a test reads each binding of the built-in keys
- **THEN** no binding runs `pane-tab-send`
