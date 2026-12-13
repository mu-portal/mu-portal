# Spec Delta

## MODIFIED Requirements

### Requirement: A stream with no output gets one notice
IF no output of the layout of its world shows a line, THEN the client SHALL show one warning for each of its streams that is not quiet. The warning names the stream and the world, as a line of the stream `notices` of that world. A line that an output shows SHALL give no warning. The client SHALL show no other such warning for that pair until it starts again, or until 256 newer pairs got one. A Reset SHALL make it forget each pair. The line SHALL stay in the journal.

#### Scenario: A channel with no output
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`
- **AND** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one` and `[Public] two`
- **THEN** the pane of `main` shows one warning line that contains `chan-public` and `alpha/aria`
- **AND** the pane of `main` shows neither `You say, "[Public] one"` nor `You say, "[Public] two"`

#### Scenario: The notice of a stream comes back after a Reset
- **GIVEN** the layout `default` is in use, and a line of the stream `chan-public` of `alpha/aria` gave the notice of a stream with no output
- **WHEN** the server sends a Reset, and the replay of the journal sends that line again
- **THEN** the pane of `main` shows one line that contains `chan-public`

#### Scenario: The notice of a stream goes to the world of the line
- **GIVEN** the layout `default` is in use, the fake worlds `alpha/aria` and `beta/bob` exist, and `beta/bob` has the focus
- **WHEN** a line of the stream `chan-public` of `alpha/aria` comes
- **THEN** the pane of `main` of `beta/bob` shows no line that contains `chan-public`
- **AND** after the command `/focus alpha/aria`, the pane of `main` shows one line that contains `chan-public`

#### Scenario: The notice comes back after 256 newer pairs
- **GIVEN** the client showed the notice of the stream `chan-public` of `alpha/aria`
- **WHEN** lines of 256 other streams with no output come for `alpha/aria`
- **AND** a line of `chan-public` comes for `alpha/aria` again
- **THEN** the client shows the notice of `chan-public` a second time

#### Scenario: The echo with no quiet line
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `one` and `two`
- **THEN** the pane of `main` shows one warning line that contains `sent` and `alpha/aria`

#### Scenario: A line that one output shows
- **GIVEN** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** a line of `alpha/aria` with the streams `pages` and `main` comes
- **THEN** the pane of `main` shows the line one time
- **AND** the screen shows no warning that contains `pages`

#### Scenario: A stream alone after a line that showed
- **GIVEN** the layout `default` is in use, and a line of `alpha/aria` with the streams `pages` and `main` came
- **WHEN** a line of `alpha/aria` with the one stream `pages` comes
- **THEN** the pane of `main` shows one warning line that contains `pages` and `alpha/aria`
