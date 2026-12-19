# Spec Delta

## ADDED Requirements

### Requirement: A request can ask for only the IC lines
WHERE a request of `SearchLines` sets the field `ic`, the call SHALL give only IC lines. An IC line is a line of the game with the one stream `main`, which no exclude pattern of its world matches. The reply SHALL NOT hold a sent line. A request that does not set the field SHALL get the lines that it got before the field existed.

#### Scenario: A line with another stream
- **GIVEN** `global.toml` has the rule `pages` with `pattern = '^Bob pages'` and `stream = "pages"`, and a server runs with `--config <dir>` and the fake world `alpha/aria`
- **AND** the game of `alpha/aria` sent the lines `Bob pages: hi` and `Bob waves.`, and a client called `Send` for `alpha/aria` with the text `wave bob`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob waves.` and no other event

#### Scenario: A line with the stream main and another stream
- **GIVEN** `global.toml` has the rule `both` with `pattern = '^Bob says'` and `stream = ["main", "talk"]`, and a server runs with `--config <dir>` and the fake world `alpha/aria`
- **AND** the game of `alpha/aria` sent the line `Bob says hi`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event

#### Scenario: A request with no field
- **GIVEN** the same server and the same lines as in the first scenario
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and no `ic`
- **THEN** the reply holds the three lines

#### Scenario: The query still applies
- **GIVEN** the game of `alpha/aria` sent the lines `Bob waves.` and `Cat sits.`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `cat` and `ic` set
- **THEN** the reply holds the line `Cat sits.` and no other event

### Requirement: The exclude patterns of a world drop its lines
The call SHALL match each exclude pattern of `quote.exclude` of the world of a line against the text of that line with no code of a color. It SHALL give the pattern only the first `match_kib` KiB of that text, as a line rule gets it. A line that one pattern matches SHALL NOT be an IC line. The patterns SHALL be those of the configuration that the server holds at the call, so they also apply to a line that the journal got before them.

#### Scenario: A pattern drops a line
- **GIVEN** `global.toml` sets `quote.exclude = ['^<OOC>', 'has connected\.$']`, and a server runs with `--config <dir>` and the fake world `alpha/aria`
- **AND** the game of `alpha/aria` sent the lines `<OOC> Bob says hi`, `Bob has connected.` and `Bob waves.`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob waves.` and no other event

#### Scenario: A line with a color
- **GIVEN** `global.toml` sets `quote.exclude = ['^<OOC>']`, and the game of `alpha/aria` sent a line with the code for red and then the text `<OOC> hi`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event

#### Scenario: A pattern that comes after the line
- **GIVEN** a server runs with `--config <dir>` and the world `alpha/aria`, whose game sent the line `<OOC> hi`
- **WHEN** the user adds `quote.exclude = ['^<OOC>']` to the game `alpha`, runs `mu config reload`, and a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event

#### Scenario: Each world has its own patterns
- **GIVEN** the game `alpha` sets `quote.exclude = ['^<OOC>']` and the game `beta` sets no `quote`, and the games of `alpha/aria` and of `beta/bryn` each sent the line `<OOC> hi`
- **WHEN** a client calls `SearchLines` with no world, an empty query and `ic` set
- **THEN** the reply holds the line of `beta/bryn` and no line of `alpha/aria`

#### Scenario: A world that the configuration no longer has
- **GIVEN** the journal holds the line `<OOC> hi` for a world that the configuration no longer has
- **WHEN** a client calls `SearchLines` with no world, an empty query and `ic` set
- **THEN** the reply holds that line

#### Scenario: A pattern sees only the first KiB
- **GIVEN** `global.toml` sets `match_kib = 8` and `quote.exclude = ['END$']`
- **AND** the game of `alpha/aria` sent a line of 9000 letters `a` that ends with `END`, and the line `the END`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line of 9000 letters and no other event

### Requirement: A pattern that fails counts as no match
IF a match of an exclude pattern passes the backtrack limit of the engine, or fails in another way, THEN that pattern SHALL count as no match for that line, and the call SHALL go on with the next pattern. The call SHALL NOT fail for it.

#### Scenario: A pattern that backtracks too much
- **GIVEN** `global.toml` sets `quote.exclude = ['^(a|aa)+\1b', '^zzz']`, and the game of `alpha/aria` sent a line of 40 letters `a` and the line `zzz`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line of 40 letters `a` and no other event

### Requirement: A request for IC lines names no sent line
IF a request sets `ic` and names the kind of the sent lines, THEN the call SHALL fail with `invalid_argument`. A request that sets `ic` SHALL name no kind, or only the kind of the lines of the game.

#### Scenario: The kinds with the field
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with `ic` set, one time with no kind, one time with `LINE_KIND_GAME`, one time with `LINE_KIND_SENT`, and one time with both kinds
- **THEN** the first two calls succeed
- **AND** the last two calls fail with `invalid_argument`

### Requirement: The limits of a call count the lines that a pattern drops
A call with `ic` set SHALL count each line that it reads against the limit of the examined lines, also a line that a pattern drops. The reply SHALL say where the next call goes on, by the rules of a call with a query.

#### Scenario: A search through dropped lines
- **GIVEN** `global.toml` sets `quote.exclude = ['^x']`, and the game of `alpha/aria` sent the line `Bob waves.` and then 20,001 lines that start with `x`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event, and it names where the next call goes on
- **AND** a call from that place gives the line `Bob waves.`

### Requirement: The exclude patterns of one call have a time limit
The call SHALL add the times of the matches of its exclude patterns. WHEN that sum is above 1000 ms, the call SHALL stop after the current line, and the reply SHALL say where the next call goes on. IF one match takes more than 250 ms, THEN its result SHALL stand for its line, and the pattern SHALL count as no match for the rest of the call. The call SHALL NOT hold the lock of the journal during a match.

#### Scenario: A call that passes the limit
- **GIVEN** the world `alpha/aria` has the exclude pattern `^x`, and the journal holds the lines `a1` to `a9` of its game
- **AND** each match of that pattern takes 200 ms
- **WHEN** a search for the IC lines of `alpha/aria` reads from the oldest line
- **THEN** the page holds the lines `a1` to `a6`, and it names where the next call goes on
- **AND** a call from that place gives the lines `a7` to `a9`

#### Scenario: A slow pattern is off for the rest of the call
- **GIVEN** the world `alpha/aria` has the exclude patterns `^a` and `^b`, and the journal holds the lines `a1`, `a2` and `b1` of its game
- **AND** the match of `^a` on the line `a1` takes more than 250 ms
- **WHEN** a search for the IC lines of `alpha/aria` reads from the oldest line
- **THEN** the page holds the line `a2` and no other line

#### Scenario: A match outside the lock
- **GIVEN** the journal holds the line `a1` of the game of `alpha/aria`
- **WHEN** a search for the IC lines of `alpha/aria` asks whether a pattern drops `a1`, and the answer first appends the line `a2` to the journal
- **THEN** the append succeeds, and the search ends
