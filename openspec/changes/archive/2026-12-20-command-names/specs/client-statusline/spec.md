# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: No world in focus`
- TO: `### Requirement: No current world`

## MODIFIED Requirements

### Requirement: The segments of the statusline
`[statusline]` SHALL hold `left` and `right`, two lists of segments. Their defaults SHALL be `["world", "state", "notice"]` and `["idle"]`. These segments SHALL be about the current world:

- `world`: the world id
- `state`: `connecting`, `connected`, `disconnected` or `reconnecting`
- `connected`: the time since the world connected, while it is connected
- `idle`: the time since the last send to the world from any client
- `typed`: the count of characters in the editor with the input focus

#### Scenario: The typed count
- **GIVEN** the layout `default` is in use, `[statusline]` with `left = ["typed"]` and `right = []`, and the current world is the fake world `alpha/aria`
- **WHEN** the user types `héllo`
- **THEN** the row of the statusline starts with `5`

#### Scenario: The state after a disconnect
- **GIVEN** the layout `default` is in use, the default segments, and the connected fake world `alpha/aria` as the current world
- **WHEN** the user runs the command `/world-disconnect`
- **THEN** the row of the statusline starts with `alpha/aria | disconnected`

#### Scenario: The idle time after a send
- **GIVEN** the layout `default` is in use, `[statusline]` with `left = []` and `right = ["idle"]`, and the connected fake world `alpha/aria` as the current world
- **WHEN** the user types `hi` and presses Enter
- **THEN** the row of the statusline ends with a time from `0:00` to `0:09`

#### Scenario: The connected time
- **GIVEN** the layout `default` is in use, `[statusline]` with `left = ["connected"]` and `right = []`, and the fake world `alpha/aria` connected at the start of the test
- **WHEN** the user starts `mu client`
- **THEN** the row of the statusline starts with a time from `0:00` to `0:09`

#### Scenario: No connected time while disconnected
- **GIVEN** the layout `default` is in use, `[statusline]` with `left = ["world", "connected"]` and `right = []`, and the disconnected fake world `alpha/aria` as the current world
- **WHEN** the client draws the screen
- **THEN** the row of the statusline holds `alpha/aria` and no `|`

### Requirement: No current world
With no current world, the statusline SHALL show `no world` at the left edge. If a side lists `notice`, the segment `notice` SHALL follow `no world` after ` | `. The statusline SHALL show no other segment.

#### Scenario: No worlds
- **GIVEN** the layout `default` is in use, and a server with no world
- **WHEN** the user starts `mu client`
- **THEN** the row of the statusline starts with `no world`

#### Scenario: A notice with no world
- **GIVEN** the layout `default` is in use, the default segments, and a server with no world
- **WHEN** an info notice that is not a reply comes
- **THEN** the row of the statusline starts with `no world | 💬 `

### Requirement: The times count each second
While the layout holds `statusline`, and its segments hold `connected` or `idle`, the client SHALL draw the screen again once a second. Without such a segment, the client SHALL NOT draw for the clock alone.

#### Scenario: A tick moves the idle time
- **GIVEN** a model with the layout `default`, and the last send to the current world at time T
- **WHEN** the model gets a tick of the clock at T plus 3 seconds
- **THEN** the segment shows `0:03`

#### Scenario: No tick without a time segment
- **GIVEN** a model with a layout whose plan is `output` and `editor below main`, so that it holds no statusline
- **WHEN** the client asks for its effects
- **THEN** the effects hold no tick of the clock

### Requirement: The statusline shows the next keys of a waiting sequence
WHILE a key sequence waits, the row of the statusline SHALL show a hint in place of its segments. The hint SHALL start with the steps so far, then `: `. Each next key SHALL follow, by its key name, with two spaces between them. A next key that ends a binding SHALL show the name of its entry. A next key that goes on SHALL show the group of the entries under it. IF those entries are of more than one group, THEN it SHALL show `more`. The hint SHALL be cut at the end of the row.

#### Scenario: The hint after the leader
- **GIVEN** the layout `default` is in use with the built-in keys
- **WHEN** the user presses Ctrl+G
- **THEN** the row of the statusline starts with `leader: w Worlds  e Editor  p Blocks  l more  s more  h help-toggle  c commands-toggle`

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
