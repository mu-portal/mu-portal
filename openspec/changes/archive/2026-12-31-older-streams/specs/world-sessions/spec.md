## ADDED Requirements

### Requirement: The journal holds each line as the game sent it
A line rule, a hook or a script SHALL NOT change the text of a line from the game in the journal, and SHALL NOT keep the line out of it. A hook SHALL run only on a line from the player and on the anti-idle line.

#### Scenario: A rule and a script leave the text alone
- **GIVEN** the configured world `alpha/aria` with the rule `beep` with `pattern = 'beeps'`, `stream = "pages"` and `style = { fg = "cyan" }`, and with the script `scripts/global/a.lua`, whose input function changes each line to `say x`
- **WHEN** the game sends the bytes `Bob ESC[31mbeepsESC[0m you.` and a line end, where `ESC` is the byte 27
- **THEN** the journal holds one event of the kind line for them, and its text is `Bob ESC[31mbeepsESC[0m you.` with the same two color codes

### Requirement: A hook can change a line from the player
The engine SHALL run each hook of a world on each line from the player. The hooks run before the event reaches the journal. A hook SHALL pass the line, replace its text, gag it or refuse it. A gagged line SHALL make no event and SHALL NOT reach the game. A hook can replace a player line with a text that holds CR or LF. Then the line SHALL not reach the game and SHALL make no player event, and the engine SHALL record a script error.

#### Scenario: A hook replaces a player line
- **GIVEN** a world with a test hook that replaces the player line `hi` with `say hi`
- **WHEN** a client sends `hi`
- **THEN** the game gets the line `say hi`
- **AND** the journal holds a player event with the text `say hi`

#### Scenario: A hook puts a line break in a player line
- **GIVEN** a world with a test hook that replaces the player line `hi` with a text that holds LF
- **WHEN** a client sends `hi`
- **THEN** the reply holds no sequence number
- **AND** the game gets no line
- **AND** the journal holds one script error and no player event

#### Scenario: A hook gags a player line
- **GIVEN** a world with a test hook that gags the player line `secret plan`
- **WHEN** a client sends `secret plan`
- **THEN** the reply holds no sequence number
- **AND** the game gets no line
- **AND** no event contains `secret plan`

### Requirement: A hook can refuse a line from the player
WHEN a hook refuses a player line with a text, the line SHALL NOT reach the game and SHALL make no player event. The engine SHALL record one echo event that holds the text. The hooks after it SHALL NOT run on that line.

#### Scenario: A hook refuses a player line
- **GIVEN** a world with a test hook that refuses the player line `x` with the text `not here`
- **WHEN** a client sends `x`
- **THEN** the reply holds no sequence number
- **AND** the game gets no line
- **AND** the journal holds one echo event that holds `not here`, and no player event

## REMOVED Requirements

### Requirement: A hook can change a line before the journal
**Reason**: No hook runs on a line from the game any more, because a hidden or changed line is lost for good.
**Migration**: None. The requirement `A hook can change a line from the player` takes its place.

### Requirement: A hook can refuse a player line
**Reason**: No hook runs on a line from the game any more, so the scenario about such a line goes.
**Migration**: None. The requirement `A hook can refuse a line from the player` takes its place.
