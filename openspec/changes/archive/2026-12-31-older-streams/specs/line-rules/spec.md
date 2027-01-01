## ADDED Requirements

### Requirement: The rules in use decide the streams of each line
The server SHALL judge each line of the game that the journal holds by the line rules in use, whatever rules were in use when the line came. A line that no rule names SHALL have the one stream `main`. So SHALL each line of a world that is not in the configuration. WHEN `mu config reload` ends with new rules, a stream or a search that starts after it SHALL use them. A change of the rules while the server is stopped SHALL have the same effect at the next start.

#### Scenario: A new rule
- **GIVEN** a server with a journal file and the configured world `alpha/aria` of the type `tinymux`, whose game sent `Bob beeps you.`, and no rule names that line
- **WHEN** the user adds the rule `beep` with `pattern = 'beeps you'` and `stream = ["pages", "main"]` to `global.toml` and runs `mu config reload`, and a client reads the stream from sequence 1
- **THEN** the event `Bob beeps you.` has the streams `pages` and `main`

#### Scenario: A rule that went
- **GIVEN** a server with a journal file, the configured world `alpha/aria` and the rule `beep` with `pattern = 'beeps you'` and `stream = "pages"`, and the game sent `Bob beeps you.`
- **WHEN** the user removes the rule and runs `mu config reload`, and a client reads the stream from sequence 1
- **THEN** the event `Bob beeps you.` has the one stream `main`

#### Scenario: A change while the server is stopped
- **GIVEN** the journal file of a stopped server holds the line `Bob beeps you.` of the configured world `alpha/aria`, and no rule named it
- **WHEN** the user adds the rule `beep` with `pattern = 'beeps you'` and `stream = "pages"` to `global.toml`, the server starts, and a client reads the stream from sequence 1
- **THEN** the event `Bob beeps you.` has the one stream `pages`

#### Scenario: A world that left the configuration
- **GIVEN** a server with a journal file, the configured world `alpha/aria` and the rule `beep` in `global.toml` with `pattern = 'beeps you'` and `stream = "pages"`, and the game sent `Bob beeps you.`
- **WHEN** the user runs `mu world remove alpha/aria`, and a client reads the stream from sequence 1
- **THEN** the event `Bob beeps you.` has the one stream `main`

#### Scenario: A search for the IC lines
- **GIVEN** `global.toml` sets `ic.login_ms = 0`, and a server with a journal file and the configured world `alpha/aria`, whose game sent `Bob beeps you.` and `Bob waves.`
- **WHEN** the user adds the rule `beep` with `pattern = 'beeps you'` and `stream = ["pages", "main"]` and runs `mu config reload`, and a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob waves.` and no other event

#### Scenario: A restored line
- **GIVEN** a version 3 backup `<dir>/b.jsonl` with the line `Bob beeps you.` of `alpha/aria`, and a server that waits for a restore, with the configured world `alpha/aria` and the rule `beep` with `pattern = 'beeps you'` and `stream = "pages"`
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl`, and a client reads the stream from sequence 1
- **THEN** the event `Bob beeps you.` has the one stream `pages`

### Requirement: A change of the rules judges each line again
WHEN a reload changes the line rules of a world, the server SHALL turn each rule on again and SHALL judge each line of the world by the new rules, in the order of the journal. A capture that runs by the new rules at the last line SHALL go on with the next line from the game. This holds also for a rule that another requirement keeps off until the world connects again.

#### Scenario: A change of another rule during a capture
- **GIVEN** the connected world `alpha/aria` with the rule `who` with `pattern = '^Player Name'`, `until = '^End'` and `stream = "who"`, and the rule `chan` with `pattern = '^#'` and `stream = "chat"`, and the game sent `Player Name  Idle`
- **WHEN** the user changes the stream of `chan` to `talk` and runs `mu config reload`, and the game sends `Aria  3m`
- **THEN** the event `Aria  3m` has the one stream `who`

#### Scenario: The rule of the capture goes
- **GIVEN** the connected world `alpha/aria` with the rule `who` with `pattern = '^Player Name'`, `until = '^End'` and `stream = "who"`, and the game sent `Player Name  Idle`
- **WHEN** the user removes the rule `who` and runs `mu config reload`, the game sends `Aria  3m`, and a client reads the stream from sequence 1
- **THEN** the events `Player Name  Idle` and `Aria  3m` have the one stream `main`

### Requirement: A change that moves no line keeps each capture
A change of the rules that cannot change a stream, such as another color or another name of a rule, SHALL keep each capture and SHALL turn each rule on again. A reload that does not change the rules SHALL keep each capture.

#### Scenario: Another setting during a capture
- **GIVEN** the connected world `alpha/aria` with the rule `who` with `pattern = '^Player Name'`, `until = '^End'` and `stream = "who"`, and the game sent `Player Name  Idle`
- **WHEN** the user changes only `line_break` and runs `mu config reload`, and the game sends `Aria  3m`
- **THEN** the event `Aria  3m` has the one stream `who`

#### Scenario: A new name of the rule during a capture
- **GIVEN** the connected world `alpha/aria` with the rule `who` with `pattern = '^Player Name'`, `until = '^End'` and `stream = "who"`, and the game sent `Player Name  Idle`
- **WHEN** the user changes the name of the rule to `list` and runs `mu config reload`, and the game sends `Aria  3m`
- **THEN** the event `Aria  3m` has the one stream `who`

### Requirement: A read inside a capture gives the same streams
The streams of a line SHALL NOT depend on the event where a stream or a search starts.

#### Scenario: A stream from the middle of a capture
- **GIVEN** the rule `who` with `pattern = '^Player Name'`, `until = '^End'` and `stream = "who"`, and a journal whose events 5 to 8 are the lines `Player Name  Idle`, `Aria  3m`, `Bob  5m` and `End` of the configured world `alpha/aria`
- **WHEN** a client reads the stream from sequence 7
- **THEN** its first event is `Bob  5m` with the one stream `who`

### Requirement: An older line records no script error
WHEN the server judges lines that the journal holds already, it SHALL record no event. IF a rule gives such a line a bad name, or a match of it fails, THEN the server SHALL write one warning to its log that names the world and the rule. The warning SHALL NOT hold the text of the line.

#### Scenario: A bad name in older lines
- **GIVEN** a server with a journal file whose last event has the number 6, and events 5 and 6 are the lines `[Role.Play] hi` and `[Role.Play] yo` of the configured world `alpha/aria`
- **WHEN** the user adds the rule `chan` with `pattern = '^\[([^\]]+)\] '` and `stream = "chan-$1"`, and runs `mu config reload`
- **THEN** the journal holds one event after event 6, the echo `settings changed, applied`
- **AND** the log holds one warning that names `alpha/aria` and `chan`, and it does not hold `hi`, `yo` or `role.play`, in any case of the letters

### Requirement: A slow rule is off for the rest of the older lines
IF one match of a rule takes more than 250 ms while the server judges the lines of a world that the journal holds already, THEN the rule SHALL be off for the rest of these lines. A capture of that rule SHALL end. The result of that match SHALL stand for its line. The first new line from the game SHALL find the rule on again.

#### Scenario: A slow match in older lines
- **GIVEN** a journal with the lines `a1`, `a2` and `a3` of the configured world `alpha/aria`, and the rule `slow` with `pattern = '^a'` and `stream = "slow"`, whose match on `a2` takes more than 250 ms
- **WHEN** the server judges the three lines, and the game then sends `a4`
- **THEN** `a1`, `a2` and `a4` have the one stream `slow`, and `a3` has the one stream `main`

#### Scenario: A connect after a slow match in older lines
- **GIVEN** a journal with the lines `a1` and `a2`, a disconnect, a connect and the line `a3` of the configured world `alpha/aria`, and the rule `slow` with `pattern = '^a'` and `stream = "slow"`, whose match on `a2` takes more than 250 ms
- **WHEN** the server judges the lines
- **THEN** `a3` has the one stream `main`, and the log holds one warning that names `alpha/aria` and `slow`

### Requirement: Only mu writes an internal stream
A stream whose name starts with `__` SHALL be internal, and only mu SHALL write it. A rule that names one SHALL be refused as a bad stream name. A wildcard of `show` SHALL NOT match it; its exact name SHALL. A client SHALL show no notice for a line of an internal stream that no output shows, and SHALL NOT mark its world with `*` for it.

#### Scenario: A rule names an internal stream
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and `stream = "__player_names"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `__player_names`
- **AND** the exit status is 1

#### Scenario: A capture names an internal stream
- **GIVEN** a rule with `stream = "$1"` and a line whose capture is `__player_names`
- **WHEN** the line arrives
- **THEN** it has the stream `main`, and the world gets a script error for the bad name

#### Scenario: A hidden reply after a restart
- **GIVEN** a server with a journal file that holds a hidden reply
- **WHEN** the server starts again and a client reads the stream from the first event
- **THEN** each line of the reply has the stream `__player_names`

#### Scenario: A wildcard does not match
- **GIVEN** a layout with the line `output as all right of main` and `show = ["*"]` in the table `[outputs.all]`
- **WHEN** a hidden reply arrives for a world that is not the current world, and then for the current world
- **THEN** no line of a reply shows, no notice names `__player_names`, and the world that is not the current world has no `*` mark

#### Scenario: The exact name shows the stream
- **GIVEN** a layout with the line `output as names right of main` and `show = ["__player_names"]` in the table `[outputs.names]`
- **WHEN** a hidden reply arrives for the current world
- **THEN** the lines of the reply show in `names`

## MODIFIED Requirements

### Requirement: Each rule that matches applies
The server SHALL run the rules of a world that have an action on each line from the game. The rules SHALL run in the order of the check. Each rule whose `pattern` matches SHALL apply its actions. The line SHALL have the streams of all of these rules, in the order of the check, with each name once. A line that gets no stream SHALL have the one stream `main`.

#### Scenario: Two rules match
- **GIVEN** `global.toml` has the rule `pub` with `pattern = '^\[Public\]'` and `stream = "public"`, and then the rule `chan` with `pattern = '^\['` and `stream = "chat"`
- **AND** `global.toml` sets `disable.rules = ["mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `[Public] hi` and `[Help] yo`
- **THEN** stdout is the lines `public,chat` TAB `[Public] hi` and `chat` TAB `[Help] yo`

#### Scenario: A character rule and a global rule
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\['` and `stream = "chat"`, and the character `alpha/aria` has the rule `pub` with `pattern = '^\[Public\]'` and `stream = "public"`
- **AND** `global.toml` sets `disable.rules = ["mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Public] hi`
- **THEN** stdout is the line `public,chat` TAB `[Public] hi`

#### Scenario: No match
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\['` and `stream = "chat"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `Bob says, "hi"`
- **THEN** stdout is the line `main` TAB `Bob says, "hi"`

#### Scenario: A rule that names main
- **GIVEN** `global.toml` has the rule `mine` with `pattern = '^\[Public\] Aria'` and `stream = "main"`, and then the rule `chan` with `pattern = '^\['` and `stream = "chat"`
- **AND** `global.toml` sets `disable.rules = ["mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Public] Aria says hi`
- **THEN** stdout is the line `main,chat` TAB `[Public] Aria says hi`

#### Scenario: Two rules name one stream
- **GIVEN** `global.toml` has the rule `a` with `pattern = 'hi'` and `stream = ["chat", "main"]`, and then the rule `b` with `pattern = 'hi'` and `stream = ["main", "bob"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `chat,main,bob` TAB `hi`

## REMOVED Requirements

### Requirement: A hook cannot name a stream of the client
**Reason**: No hook runs on a line from the game any more, so no hook gives it streams. The line rules in use decide them.
**Migration**: None. No script of a player could use such a hook.

### Requirement: A change of the rules ends each capture
**Reason**: The rules in use now decide the streams of each line, so a change of the rules judges the lines of a running capture again.
**Migration**: None. The requirement `A change of the rules judges each line again` takes its place.

### Requirement: An internal stream belongs to mu
**Reason**: The scenario about a hook goes, because no hook runs on a line from the game.
**Migration**: None. The requirement `Only mu writes an internal stream` takes its place.
