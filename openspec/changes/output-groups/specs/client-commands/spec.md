# Spec Delta

## ADDED Requirements

### Requirement: The entries of a tab are in the group Blocks
The dictionary of the commands SHALL hold the noun `tab` in the group `Blocks`. The registry SHALL hold the entry `tab-next`, with no argument, and the entry `tab-send`, with a text, both in the group `Blocks`. `tab-send` SHALL run from a command and from the entry view, and SHALL have no default key.

#### Scenario: The help lists the entries of a tab
- **GIVEN** the client runs on a screen of 120 columns and 200 rows
- **WHEN** the user presses F1
- **THEN** `tab-next` and `tab-send` show under the heading `Blocks`

#### Scenario: The dictionary holds the noun
- **WHEN** a test reads each entry of the registry with its group, and the dictionary of the commands
- **THEN** `tab-next` and `tab-send` pass the check of the dictionary, and the dictionary holds the noun `tab` only in the group `Blocks`
