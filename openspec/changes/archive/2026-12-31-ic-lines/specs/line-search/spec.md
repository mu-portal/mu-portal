# Spec Delta

## ADDED Requirements

### Requirement: A login screen is not IC
A line of the game SHALL NOT be an IC line if it came after a disconnect of its world and before the next connect, or before the first connect in the journal. A line with no connect and no disconnect of its world before it or after it SHALL be no part of a login screen.

#### Scenario: A login screen
- **GIVEN** `global.toml` sets `ic.login_ms = 0`, and the journal holds for `alpha/aria`, in this order, the line `Welcome to Alpha.` of the game, a connect, the line `Bob waves.`, a disconnect, the line `Welcome back.` and a connect
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob waves.` and no other event

#### Scenario: An attempt that ends before the login
- **GIVEN** `global.toml` sets `ic.login_ms = 0`, and the journal holds for `alpha/aria`, in this order, a connect, the line `Bob waves.` of the game, a disconnect, the line `Welcome back.`, a disconnect, and the line `Welcome again.`, with no event after it
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob waves.` and no other event

#### Scenario: A line with no connect in the journal
- **GIVEN** the journal holds only the line `Bob waves.` of the game of `alpha/aria`, with no connect and no disconnect
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob waves.`

### Requirement: The first lines after a login are not IC
A line of the game that came less than `ic.login_ms` milliseconds after the last connect of its world, or after the last login line, SHALL NOT be an IC line. If the clock of the line is before the clock of that connect or login line, the time between them SHALL count as 0.

#### Scenario: The lines after the login
- **GIVEN** no layer sets `ic.login_ms`, so it is 2000, and the journal holds for `alpha/aria` a connect, the line `You have no mail.` 1999 ms after it, and the line `Bob waves.` 2000 ms after it
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob waves.` and no other event

#### Scenario: A second login line
- **GIVEN** `global.toml` sets `ic.login_ms = 2000`, and the journal holds for `alpha/aria` a connect, a login line 60 seconds after it, and the line `Welcome back.` 500 ms after that login line
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event

#### Scenario: A clock that goes back after the connect
- **GIVEN** `global.toml` sets `ic.login_ms = 2000`, and the journal holds for `alpha/aria` a connect, and as the next event the line `You have no mail.` with a time 5 seconds before the time of the connect
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event

#### Scenario: A time of zero
- **GIVEN** `global.toml` sets `ic.login_ms = 0`, and the journal holds for `alpha/aria` a connect, and the line `Bob waves.` with the same time as the connect
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob waves.`

### Requirement: The answer to a command is not IC
WHERE a world has a scene command, a line of the game that came less than `ic.answer_ms` milliseconds after the last line that the player sent to that world SHALL NOT be an IC line, unless that sent line is a scene command. The order of the events in the journal SHALL decide which sent line is the last one. If the clock of a line is before the clock of the sent line, the time between them SHALL count as 0. A line that mu or a script sent SHALL NOT count.

#### Scenario: The answer to who
- **GIVEN** the scene commands of `alpha/aria` are `:` and `say`, no layer sets `ic.answer_ms`, so it is 1000, and `ic.login_ms` is 0
- **AND** the player sent `who`, and the game sent the line `Bob  3m  0s` 999 ms after it and the line `Bob waves.` 1000 ms after it
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob waves.` and no other event

#### Scenario: The answer to a pose
- **GIVEN** the scene commands of `alpha/aria` are `:` and `say`, `ic.answer_ms` is 1000 and `ic.login_ms` is 0
- **AND** the player sent `:nods.`, and the game sent the line `Aria nods.` 100 ms after it
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Aria nods.`

#### Scenario: A pose after a command
- **GIVEN** the scene commands of `alpha/aria` are `:` and `say`, `ic.answer_ms` is 1000 and `ic.login_ms` is 0
- **AND** the player sent `who`, sent `:nods.` 100 ms later, and the game sent the line `Aria nods.` 100 ms after that
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Aria nods.`

#### Scenario: A line that mu sends by itself
- **GIVEN** the one scene command of `alpha/aria` is `:`, `ic.answer_ms` is 1000 and `ic.login_ms` is 0
- **AND** mu sent the anti-idle command `@@`, with no line of the player before it, and the game sent the line `Bob waves.` 100 ms after it
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob waves.`

#### Scenario: Lines of mu and of a script after a command
- **GIVEN** the one scene command of `alpha/aria` is `:`, `ic.answer_ms` is 1000 and `ic.login_ms` is 0
- **AND** the player sent `who`, mu sent the anti-idle command `@@` 50 ms later, a script sent `:nods.` 50 ms after that, and the game sent the line `Bob  3m  0s` 100 ms after that
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event

#### Scenario: An answer time of zero
- **GIVEN** the one scene command of `alpha/aria` is `:`, and `ic.answer_ms` and `ic.login_ms` are 0
- **AND** the player sent `who`, and the game sent the line `Bob  3m  0s` with the same time as `who`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob  3m  0s`

#### Scenario: A command to another world
- **GIVEN** the one scene command of `alpha/aria` and of `beta/bryn` is `:`, `ic.answer_ms` is 1000 and `ic.login_ms` is 0
- **AND** the player sent `who` to `beta/bryn`, and the game of `alpha/aria` sent the line `Bob waves.` 100 ms after it
- **WHEN** a client calls `SearchLines` for each world with an empty query and `ic` set
- **THEN** the reply holds the line `Bob waves.` of `alpha/aria`

#### Scenario: A world with no scene command
- **GIVEN** the game `alpha` extends the user type `plain`, which extends no type, no layer sets `ic.commands`, `ic.answer_ms` is 1000 and `ic.login_ms` is 0
- **AND** the player sent `who`, and the game sent the line `Bob  3m  0s` 100 ms after it
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob  3m  0s`

#### Scenario: A clock that goes back
- **GIVEN** the one scene command of `alpha/aria` is `:`, `ic.answer_ms` is 1000 and `ic.login_ms` is 0
- **AND** the player sent `who`, and the next event in the journal is the line `Bob  3m  0s` of the game, with a time 5 seconds before the time of `who`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event

#### Scenario: A scene command that comes after the line
- **GIVEN** the one scene command of `alpha/aria` is `:`, `ic.answer_ms` is 1000 and `ic.login_ms` is 0
- **AND** the player sent `+spose nods.`, the game sent the line `Aria nods.` 100 ms after it, and a call of `SearchLines` with `ic` set does not give that line
- **WHEN** the user adds `ic.commands = ["+spose"]` to the game `alpha`, runs `mu config reload`, and a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Aria nods.`

### Requirement: A sent line matches a scene command by its mark or its first word
A scene command with no letter and no digit is a mark, and a sent line SHALL match it if the line starts with that mark. Any other scene command is a word, and a sent line SHALL match it if its first word is that word in any case, or that word and then `/` and more text. The first word SHALL end at the first space. The call SHALL ignore spaces at the start of the sent line.

#### Scenario: Marks and words
- **GIVEN** the scene commands of `alpha/aria` are `:`, `say` and `@emit`, `ic.answer_ms` is 1000 and `ic.login_ms` is 0
- **AND** the player sent these lines, 5 seconds apart, and the game sent one line 100 ms after each: `:nods.`, `  :nods.`, `SAY hi`, `@emit/room Rain falls.`, `say`, `sayings`, `@emitter x`, `look :`, and `"hi`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line of the game after each of the first five sent lines, and no other event

### Requirement: An empty line is IC only between two IC lines
An empty line is a line with no visible text. It SHALL be an IC line only if the nearest line with text before it and the nearest line with text after it are both IC lines. Only a line of the game of the same world with the one stream `main` SHALL count as such a line with text.

#### Scenario: An empty line in a pose and one before a list
- **GIVEN** `global.toml` sets `ic.login_ms = 0` and has the rule `ooc` with `pattern = '^<OOC>'` and `ic = false`
- **AND** the game of `alpha/aria` sent the lines `Bob waves.`, an empty line, `Bob sits.`, an empty line, and `<OOC> brb`, in this order
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds `Bob waves.`, the first empty line and `Bob sits.`, and no other event

#### Scenario: A page between two paragraphs
- **GIVEN** `global.toml` sets `ic.login_ms = 0` and has the rule `pages` with `pattern = '^Cat pages'` and `stream = "pages"`
- **AND** the game of `alpha/aria` sent the lines `Bob waves.`, `Cat pages: hi`, an empty line, and `Bob sits.`, in this order
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds `Bob waves.`, the empty line and `Bob sits.`, and no other event

#### Scenario: An empty line at the end
- **GIVEN** `global.toml` sets `ic.login_ms = 0`, and the game of `alpha/aria` sent the line `Bob waves.` and then a line that holds only a color code and two spaces
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob waves.` and no other event

## MODIFIED Requirements

### Requirement: A request can ask for only the IC lines
WHERE a request of `SearchLines` sets the field `ic`, the call SHALL give only IC lines. An IC line is a line of the game with the one stream `main`. It is no text of a login, no answer to a command and no empty line outside a scene. No exclude pattern of its world matches it, and no line rule says `ic = false` for it. The reply SHALL NOT hold a sent line. A request that does not set the field SHALL get the lines that it got before the field existed.

#### Scenario: A line with another stream
- **GIVEN** `global.toml` sets `ic.login_ms = 0` and has the rule `pages` with `pattern = '^Bob pages'` and `stream = "pages"`, and a server runs with `--config <dir>` and the world `alpha/aria`
- **AND** the game of `alpha/aria` sent the lines `Bob pages: hi` and `Bob waves.`, and a client called `Send` for `alpha/aria` with the text `wave bob`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob waves.` and no other event

#### Scenario: A line with the stream main and another stream
- **GIVEN** `global.toml` sets `ic.login_ms = 0` and has the rule `both` with `pattern = '^Bob says'` and `stream = ["main", "talk"]`, and a server runs with `--config <dir>` and the world `alpha/aria`
- **AND** the game of `alpha/aria` sent the line `Bob says hi`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event

#### Scenario: A request with no field
- **GIVEN** `global.toml` has the rule `pages` with `pattern = '^Bob pages'` and `stream = "pages"`, and a server runs with `--config <dir>` and the world `alpha/aria`
- **AND** the game of `alpha/aria` sent the lines `Bob pages: hi` and `Bob waves.`, and a client then called `Send` for `alpha/aria` with the text `wave bob`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and no `ic`
- **THEN** the reply holds the lines `wave bob`, `Bob waves.` and `Bob pages: hi`

#### Scenario: The query still applies
- **GIVEN** `global.toml` sets `ic.login_ms = 0`, and the game of `alpha/aria` sent the lines `Bob waves.` and `Cat sits.`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `cat` and `ic` set
- **THEN** the reply holds the line `Cat sits.` and no other event

### Requirement: The exclude patterns of a world drop its lines
The call SHALL match each exclude pattern of `quote.exclude` of the world of a line against the text of that line with no code of a color. It SHALL give the pattern only the first `match_kib` KiB of that text, as a line rule gets it. A line that one pattern matches SHALL NOT be an IC line. The patterns SHALL be those of the configuration that the server holds at the call, so they also apply to a line that the journal got before them.

#### Scenario: A pattern drops a line
- **GIVEN** `global.toml` sets `ic.login_ms = 0` and `quote.exclude = ['^<OOC>', '^Cat']`, and a server runs with `--config <dir>` and the world `alpha/aria`
- **AND** the game of `alpha/aria` sent the lines `<OOC> Bob says hi`, `Cat sits.` and `Bob waves.`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob waves.` and no other event

#### Scenario: A line with a color
- **GIVEN** `global.toml` sets `ic.login_ms = 0` and `quote.exclude = ['^<OOC>']`, and the game of `alpha/aria` sent a line with the code for red and then the text `<OOC> hi`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event

#### Scenario: A pattern that comes after the line
- **GIVEN** `global.toml` sets `ic.login_ms = 0`, a server runs with `--config <dir>` and the world `alpha/aria`, whose game sent the line `<OOC> hi`, and a call of `SearchLines` with `ic` set gives that line
- **WHEN** the user adds `quote.exclude = ['^<OOC>']` to the game `alpha`, runs `mu config reload`, and a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event

#### Scenario: Each world has its own patterns
- **GIVEN** `global.toml` sets `ic.login_ms = 0`, the game `alpha` sets `quote.exclude = ['^<OOC>']` and the game `beta` sets no `quote`, and the games of `alpha/aria` and of `beta/bryn` each sent the line `<OOC> hi`
- **WHEN** a client calls `SearchLines` for each world, with an empty query and `ic` set
- **THEN** the reply holds the line of `beta/bryn` and no line of `alpha/aria`

#### Scenario: A world that the configuration no longer has
- **GIVEN** the journal holds the line `<OOC> hi` of the game, and no connect and no disconnect, for a world that the configuration no longer has
- **WHEN** a client calls `SearchLines` for each world, with an empty query and `ic` set
- **THEN** the reply holds that line

#### Scenario: A pattern sees only the first KiB
- **GIVEN** `global.toml` sets `match_kib = 8`, `ic.login_ms = 0` and `quote.exclude = ['END$']`
- **AND** the game of `alpha/aria` sent a line of 9000 letters `a` that ends with `END`, and the line `the END`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line of 9000 letters and no other event

### Requirement: A pattern that fails counts as no match
IF a match of an exclude pattern, or of the pattern of a line rule, passes the backtrack limit of the engine, or fails in another way, THEN that pattern SHALL count as no match for that line, and the call SHALL go on with the next pattern. The call SHALL NOT fail for it.

#### Scenario: A pattern that backtracks too much
- **GIVEN** `global.toml` sets `ic.login_ms = 0` and `quote.exclude = ['^(a|aa)+\1b', '^zzz']`, and the game of `alpha/aria` sent a line of 40 letters `a` and the line `zzz`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line of 40 letters `a` and no other event

#### Scenario: A rule that backtracks too much
- **GIVEN** `global.toml` sets `ic.login_ms = 0`, and has the rules `slow` with `pattern = '^(a|aa)+\1b'` and `ic = false`, and `zed` with `pattern = '^zzz'` and `ic = false`
- **AND** the game of `alpha/aria` sent a line of 40 letters `a` and the line `zzz`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line of 40 letters `a` and no other event

### Requirement: The limits of a call count the lines that a pattern drops
A call with `ic` set SHALL count each line that it reads against the limit of the examined lines, also a line that is no IC line. The reply SHALL say where the next call goes on, by the rules of a call with a query.

#### Scenario: A search through dropped lines
- **GIVEN** `global.toml` sets `ic.login_ms = 0` and `quote.exclude = ['^x']`, and the game of `alpha/aria` sent the line `Bob waves.` and then 20,001 lines that start with `x`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event, and it names where the next call goes on
- **AND** a call from that place gives the line `Bob waves.`

### Requirement: The exclude patterns of one call have a time limit
The call SHALL add the times of the matches of its exclude patterns and of the patterns of the line rules with `ic`. WHEN that sum is above 1000 ms, the call SHALL stop after the current line, and the reply SHALL say where the next call goes on. IF one match takes more than 250 ms, THEN its result SHALL stand for its line, and the pattern SHALL count as no match for the rest of the call. The call SHALL NOT hold the lock of the journal during a match.

#### Scenario: A call that passes the limit
- **GIVEN** the world `alpha/aria` has the exclude pattern `^x`, and the journal holds only the lines `a1` to `a9` of its game
- **AND** each match of that pattern takes 200 ms
- **WHEN** a search for the IC lines of `alpha/aria` reads from the oldest line
- **THEN** the page holds the lines `a1` to `a6`, and it names where the next call goes on
- **AND** a call from that place gives the lines `a7` to `a9`

#### Scenario: A slow pattern is off for the rest of the call
- **GIVEN** the world `alpha/aria` has the exclude patterns `^a` and `^b`, and the journal holds only the lines `a1`, `a2` and `b1` of its game
- **AND** the match of `^a` on the line `a1` takes more than 250 ms
- **WHEN** a search for the IC lines of `alpha/aria` reads from the oldest line
- **THEN** the page holds the line `a2` and no other line

#### Scenario: A match outside the lock
- **GIVEN** the journal holds only the line `a1` of the game of `alpha/aria`
- **WHEN** a search for the IC lines of `alpha/aria` asks whether a pattern drops `a1`, and the answer first appends the line `a2` to the journal
- **THEN** the append succeeds, and the search ends

#### Scenario: A pattern of a rule counts too
- **GIVEN** the world `alpha/aria` has the exclude pattern `^x` and one rule, with `pattern = '^y'` and `ic = false`, and the journal holds only the lines `a1` to `a4` of its game
- **AND** each match of each of the two patterns takes 200 ms
- **WHEN** a search for the IC lines of `alpha/aria` reads from the oldest line
- **THEN** the page holds the lines `a1` to `a3`, and it names where the next call goes on
