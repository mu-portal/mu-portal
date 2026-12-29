# Spec Delta

## MODIFIED Requirements

### Requirement: The entries of a pane tab are in the group Blocks
The dictionary of the commands SHALL hold the noun `pane-tab` in the group `Blocks`, and SHALL NOT hold the noun `tab`. The registry SHALL hold the entries `pane-tab-next` and `pane-tab-prev`, each with an optional block name, and the entry `pane-tab-send`, with a text, all in the group `Blocks`. `pane-tab-send` SHALL run from a command, from the entry view and from a key whose binding gives it a text. It SHALL have no default key.

#### Scenario: The help lists the entries of a tab
- **GIVEN** the client runs on a screen of 120 columns and 200 rows
- **WHEN** the user presses F1
- **THEN** `pane-tab-next`, `pane-tab-prev` and `pane-tab-send` show under the heading `Blocks`

#### Scenario: The dictionary holds the noun
- **WHEN** a test reads each entry of the registry with its group, and the dictionary of the commands
- **THEN** `pane-tab-next`, `pane-tab-prev` and `pane-tab-send` pass the check of the dictionary, the dictionary holds the noun `pane-tab` only in the group `Blocks`, and it holds no noun `tab`

#### Scenario: No default key sends a text
- **WHEN** a test reads each binding of the built-in keys
- **THEN** no binding runs `pane-tab-send`
