## MODIFIED Requirements

### Requirement: The statusline shows two lists of segments
The block `statusline` SHALL show one row. The segments of `left` SHALL start at the left edge. The segments of `right` SHALL end at the right edge. The segments of one side SHALL have ` | ` between them. A segment with no value SHALL not show, and SHALL take no separator. If the two sides do not fit, the right side SHALL show in full and the left side SHALL be cut at its end.

#### Scenario: The default segments
- **GIVEN** the configuration directory of the server holds no `clients` directory, and a server has the fake world `alpha/aria`, which is connected
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 24 starts with `alpha/aria | connected`

#### Scenario: A narrow terminal
- **GIVEN** the layout `default` is in use, `[statusline]` with `left = ["world"]` and `right = ["state"]`, and a connected world whose name is `alpha/` and 34 letters `x`
- **WHEN** the user starts `mu client` in a terminal of 40 columns
- **THEN** the row of the statusline starts with `alpha/x` and ends with `connected`

### Requirement: The segments of the statusline
`[statusline]` SHALL hold `left` and `right`, two lists of segments. Their defaults SHALL be `["world", "state", "notice"]` and `["idle"]`. These segments SHALL be about the current world:

- `world`: the world name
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
