# Spec Delta

## MODIFIED Requirements

### Requirement: A bad name is reported once
A name from a capture is bad if it is not valid, or if it is `notices` or `sent`, because only the client writes those streams. If a name from a capture is bad, the server SHALL record a script error event that names the rule and the name. The event SHALL hold at most the first 64 bytes of the name, and `…` in place of the rest. It SHALL record no other bad-name event for that rule until the world connects again or a reload changes the line rules of the world.

#### Scenario: Two bad names
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[([^\]]+)\] '` and `stream = "chan-$1"`
- **AND** a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client sends `[Role.Play] one` and then `[Role.Play] two` to `alpha/aria`, and reads the stream
- **THEN** the stream holds exactly one script error event for `alpha/aria`, and its text contains `chan` and `chan-role.play`
- **AND** the game events `You say, "[Role.Play] one"` and `You say, "[Role.Play] two"` each have the one stream `main`

#### Scenario: A capture names the notices
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[(\w+)\] '` and `stream = "$1"`
- **AND** `global.toml` sets `disable.rules = ["mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[notices] hi`
- **THEN** stdout is the line `main` TAB `[notices] hi`
- **AND** stderr names `chan` and `notices`

#### Scenario: A capture names sent
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[(\w+)\] '` and `stream = "$1"`
- **AND** `global.toml` sets `disable.rules = ["mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `[sent] hi` and `[Sent] yo`
- **THEN** stdout is the lines `main` TAB `[sent] hi` and `main` TAB `[Sent] yo`
- **AND** exactly one line of stderr names `chan` and `sent`

#### Scenario: A long bad name
- **GIVEN** a world with the rule `chan` with `pattern = '^\[([^\]]+)\] '` and `stream = "chan-$1"`
- **WHEN** the game sends a line of `[`, 500 letters `é` of 2 bytes each, and `] hi`
- **THEN** the script error names the rule `chan`, and holds the name as `chan-`, 29 letters `é` and `…`
- **AND** it holds no other `é` of the name, because a 30th letter would pass 64 bytes

#### Scenario: A reload of the rules
- **GIVEN** a connected world with the rule `chan` with `pattern = '^\[([^\]]+)\] '` and `stream = "chan-$1"`
- **AND** the game sent `[Role.Play] one`, so the journal holds one script error that names `chan` and `chan-role.play`
- **WHEN** a reload adds the rule `who` with `pattern = '^WHO'` and `stream = "who"` with no new connection, and the game sends `[Role.Play] two`
- **THEN** the journal holds exactly two script errors that name `chan` and `chan-role.play`
