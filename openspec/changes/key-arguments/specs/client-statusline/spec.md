# Spec Delta

## MODIFIED Requirements

### Requirement: The statusline shows the next keys of a waiting sequence
WHILE a key sequence waits, the row of the statusline SHALL show a hint in place of its segments. The hint SHALL start with the steps so far, then `: `. Each next key SHALL follow, by its key name, with two spaces between them. A next key that ends a binding SHALL show the name of its entry, and the argument of the binding after a space. A next key that goes on SHALL show the group of the entries under it, or `more` for more than one group. The hint SHALL be cut at the end of the row.

#### Scenario: The hint after the leader
- **GIVEN** the layout `default` is in use with the built-in keys, on a screen of 120 columns
- **WHEN** the user presses Ctrl+G
- **THEN** the row of the statusline starts with `leader: w Worlds  e Editor  p Blocks  t Blocks  l more  s more  h help-toggle  c commands-toggle`

#### Scenario: The hint after a group
- **GIVEN** the layout `default` is in use with the built-in keys
- **WHEN** the user presses Ctrl+G and L
- **THEN** the row of the statusline starts with `leader l: n layout-next  l layout-list  p plan-show  a arrange-start`

#### Scenario: A group of more than one kind
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader x n" = "layout-next"` and `"leader x f" = "world-next"`, and a server serves that directory
- **WHEN** the user starts `mu client` and presses Ctrl+G
- **THEN** the row of the statusline holds `x more`

#### Scenario: The segments come back
- **GIVEN** the layout `default` is in use with the built-in keys
- **WHEN** the user presses Ctrl+G and Esc
- **THEN** the row of the statusline shows its segments again

#### Scenario: The hint of a key with an argument
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader x 2" = "world-switch 2"` and `"leader x b" = "world-switch beta/bryn"`, and a server serves that directory
- **WHEN** the user starts `mu client` and presses Ctrl+G and X
- **THEN** the row of the statusline starts with `leader x: 2 world-switch 2  b world-switch beta/bryn`
