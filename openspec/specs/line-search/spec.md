# line-search Specification

## Purpose

Defines the call `SearchLines` of the API, which finds lines of the journal: the lines that it reads, the order and the pages of its reply, its limits and its refusals.

## Requirements

### Requirement: SearchLines gives the lines that match
The API SHALL have the unary call `SearchLines`. Its request SHALL name its scope, a query, the kinds of line, the number of an event to start from or none, and a limit. The call SHALL read the lines of the journal and give each line that matches the query by the rule of the capability `text-match`. Its reply SHALL hold the journal id and the lines. Each line SHALL be the event of the journal, with each field that `Subscribe` gives for that event. The call SHALL NOT change the journal.

#### Scenario: A line of an earlier run of the server
- **GIVEN** a server with `--journal-file <dir>/j.db` recorded the line `The dragon enters the cave.` of the game for `alpha/aria`, and the server restarted on the same file
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `drag cav`
- **THEN** the reply holds one event with the kind `line`, the source `game` and the text `The dragon enters the cave.`
- **AND** the event has the sequence number, the id and the time that a stream from sequence 1 gives for that line

#### Scenario: The line keeps its colors
- **GIVEN** the game of `alpha/aria` sent a line with the text `a `, the code for red, `red`, the code that ends the color, and ` dragon`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `dragon`
- **THEN** the text of the event in the reply holds both codes

#### Scenario: The reply names the journal
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query
- **THEN** the journal id of the reply equals the journal id of the first message of a stream

### Requirement: The match reads the text as the screen shows it
The match SHALL read the text of a line with no color code and no other code that the screen does not show.

#### Scenario: A color in the middle of a word
- **GIVEN** the game of `alpha/aria` sent a line with the text `a dra`, the code for red and `gon`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `dragon`
- **THEN** the reply holds that line

#### Scenario: The digits of a color code
- **GIVEN** the game of `alpha/aria` sent a line with the code for red and the text `a dragon`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `31m`
- **THEN** the reply holds no line

### Requirement: A line is a line of the game or a sent line
The call SHALL read the events of the kinds `line` from the game, `input` from the player, and `typed`, and no other event. A request SHALL name the kinds of line that it wants. A request that names no kind SHALL get the lines of the game and the sent lines. IF a request names the kind `LINE_KIND_UNSPECIFIED`, or a kind that the API does not have, THEN the call SHALL fail with `invalid_argument`.

#### Scenario: Two kinds named
- **GIVEN** the game of `alpha/aria` sent the line `Bob waves.`, and a client called `Send` for `alpha/aria` with the text `wave bob`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `bob` and the kinds `LINE_KIND_GAME` and `LINE_KIND_SENT`
- **THEN** the reply holds both lines

#### Scenario: An unspecified kind
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the kind `LINE_KIND_UNSPECIFIED`
- **THEN** the call fails with `invalid_argument`

#### Scenario: An unknown kind
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the kind 7, which the API does not have
- **THEN** the call fails with `invalid_argument`

#### Scenario: A sent line
- **GIVEN** a client called `Send` for `alpha/aria` with the text `say marker-11`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `marker-11` and no kind
- **THEN** the reply holds one event with the kind `input`, the source `player` and the text `say marker-11`

#### Scenario: Only the lines of the game
- **GIVEN** the game of `alpha/aria` sent the line `Bob waves.`, and a client called `Send` for `alpha/aria` with the text `wave bob`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `bob` and the kind of the lines of the game
- **THEN** the reply holds the line `Bob waves.` and no other line

#### Scenario: Only the sent lines, from the newest one
- **GIVEN** the game of `alpha/aria` sent the line `Bob waves.`, and a client called `Send` for `alpha/aria` with `one` and then with `two`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and the kind of the sent lines
- **THEN** the reply holds the events `two` and `one`, in this order, and no other event

#### Scenario: A prompt is no line
- **GIVEN** the game of `alpha/aria` sent the prompt `HP 20>` with no line end
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `HP 20`
- **THEN** the reply holds no event

#### Scenario: The login line is no line
- **GIVEN** the fake world `alpha/aria` reads its password from `ALPHA_PW`, and the world logged in
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and no kind
- **THEN** no event of the reply has the kind `login`

#### Scenario: Only the typed texts
- **GIVEN** a client called `Send` for `alpha/aria` with `/me waves`, and `RecordTyped` for `alpha/aria` with `//me waves`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and the kind `LINE_KIND_TYPED`
- **THEN** the reply holds one event, with the kind `typed`, the source `player` and the text `//me waves`

#### Scenario: A query finds a typed text
- **GIVEN** a client called `RecordTyped` for `alpha/aria` with `//me waves`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `waves` and the kind `LINE_KIND_TYPED`
- **THEN** the reply holds the `typed` event `//me waves`

#### Scenario: IC lines with the typed kind
- **WHEN** a client calls `SearchLines` with `ic` and the kind `LINE_KIND_TYPED`
- **THEN** the call fails with `invalid_argument`

#### Scenario: No kind gives no typed text
- **GIVEN** a client called `RecordTyped` for `alpha/aria` with `look`, and no client sent a line
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and no kind
- **THEN** the reply holds no event

### Requirement: A search reads one world or each world
A request SHALL name its scope: the id of one world, or each world. A request for one world SHALL get only the lines of that world. A request for each world SHALL get the lines of each world of the journal. IF the server lists no world with the id of the request, THEN the call SHALL fail with `not_found`. IF a request names no scope, THEN the call SHALL fail with `invalid_argument`.

#### Scenario: One world
- **GIVEN** the game of `alpha/aria` sent the line `a dragon`, and the game of `beta/bryn` sent the line `two dragons`
- **WHEN** a client calls `SearchLines` for the id of `alpha/aria` with the query `dragon`
- **THEN** the reply holds the line `a dragon` and no other line

#### Scenario: Each world
- **GIVEN** the game of `alpha/aria` sent the line `a dragon`, and then the game of `beta/bryn` sent the line `two dragons`
- **WHEN** a client calls `SearchLines` with the scope of each world and the query `dragon`
- **THEN** the reply holds the event `two dragons` with the world `beta/bryn`, and then the event `a dragon` with the world `alpha/aria`

#### Scenario: An unknown world
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `SearchLines` for the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, which the server does not list
- **THEN** the call fails with `not_found`

#### Scenario: A request with no scope
- **GIVEN** the game of `alpha/aria` sent the line `a dragon`
- **WHEN** a client calls `SearchLines` with the query `dragon` and no scope, as a client of an older build does
- **THEN** the call fails with `invalid_argument`, and the message contains `scope`

### Requirement: A request names where the read starts
A request with no start SHALL read from the newest line to older lines. A request with the start `before` SHALL read the lines with a sequence number below that number, the newest first. A request with the start `after` SHALL read the lines with a sequence number above that number, the oldest first. The reply SHALL hold the lines in the order of the read.

#### Scenario: The newest line first
- **GIVEN** the game of `alpha/aria` sent the lines `dragon 1`, `dragon 2` and `dragon 3`, in this order
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `dragon`
- **THEN** the reply holds `dragon 3`, `dragon 2` and `dragon 1`, in this order, and `next` is 0

#### Scenario: The lines after a line
- **GIVEN** the game of `alpha/aria` sent the lines `one`, `two`, `three` and `four`, in this order
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `after` equal to the sequence number of `two`
- **THEN** the reply holds `three` and `four`, in this order

### Requirement: The lines come in pages
The reply SHALL hold at most as many lines as the limit of the request. A limit of 0 SHALL mean 100. IF the limit is above 200, THEN the call SHALL fail with `invalid_argument`. IF the reply holds as many lines as the limit, THEN its field `next` SHALL hold the number of its last line, also if no line is left after it. The next request gives that number as its start, in the same direction. IF the read ran out of lines first, THEN `next` SHALL be 0.

#### Scenario: Two pages
- **GIVEN** the journal of a server holds 150 lines of the game for `alpha/aria`, and each holds `dragon`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `dragon` and the limit 0, and then again with `before` equal to the `next` of the first reply
- **THEN** the first reply holds the 100 newest lines, and its `next` is the sequence number of its last line
- **AND** the second reply holds the 50 other lines, and its `next` is 0

#### Scenario: A limit above 200
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the limit 201
- **THEN** the call fails with `invalid_argument`

#### Scenario: A limit of 200
- **GIVEN** the journal of a server holds 250 lines of the game for `alpha/aria`, and each holds `dragon`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `dragon` and the limit 200
- **THEN** the reply holds the 200 newest lines, and its `next` is the sequence number of its last line

#### Scenario: As many lines as the limit
- **GIVEN** the journal of a server holds 100 lines of the game for `alpha/aria`, and each holds `dragon`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `dragon` and the limit 0, and then again with `before` equal to the `next` of the first reply
- **THEN** the first reply holds the 100 lines, and its `next` is the sequence number of its last line
- **AND** the second reply holds no event, and its `next` is 0

### Requirement: A call examines a limited count of lines
A call SHALL examine at most 20,000 lines of the journal. IF it examined that count, THEN it SHALL stop and give the lines that it found, with `next` as the number of the last line that it examined, also if no line is left after it. The reply SHALL hold the time of the last line that the call examined, or 0 if it examined none.

#### Scenario: A long read stops and goes on
- **GIVEN** `<dir>/j.db` is a journal file with 20,001 lines of the game for `alpha/aria`, and no line holds `zz`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `zz`, and then again with `before` equal to the `next` of the first reply
- **THEN** the first reply holds no event, its `next` is the sequence number of the second line of the file, and its time is the time of that line
- **AND** the second reply holds no event, and its `next` is 0

#### Scenario: A journal with as many lines as the count
- **GIVEN** `<dir>/j.db` is a journal file with 20,000 lines of the game for `alpha/aria` and no other event, and no line holds `zz`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `zz`, and then again with `before` equal to the `next` of the first reply
- **THEN** the first reply holds no event, and its `next` is the sequence number of the first line of the file
- **AND** the second reply holds no event, and its `next` is 0

### Requirement: A query has a limit
IF the query has more than 1024 bytes, THEN the call SHALL fail with `invalid_argument`, and its message SHALL name the limit.

#### Scenario: A query of 1025 bytes
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with a query of 1025 letters `a`
- **THEN** the call fails with `invalid_argument`, and the message holds `1024`

#### Scenario: A query of 1024 bytes
- **GIVEN** the game of `alpha/aria` sent a line of 1024 letters `a`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with a query of 1024 letters `a`
- **THEN** the reply holds that line

### Requirement: A search finds each line of the journal
A search SHALL give the same lines for a journal in memory and for a journal file. It SHALL find a line however the journal file got it: from a record, from a move of an older format, or from a restore of a backup. A word of 1 or 2 characters SHALL find its lines too.

#### Scenario: A journal in memory
- **GIVEN** a server with no `--journal-file`, and the game of `alpha/aria` sent the line `The dragon enters the cave.`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `drag cav`
- **THEN** the reply holds that line

#### Scenario: A short word in a journal file
- **GIVEN** a server with `--journal-file <dir>/j.db`, and the game of `alpha/aria` sent the lines `The ox sleeps.` and `The cow sleeps.`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `ox`
- **THEN** the reply holds the line `The ox sleeps.` and no other line

#### Scenario: A line of a file of the format 2
- **GIVEN** `<dir>/j.db` is a journal file of the format 2 with the line `Welcome, aria.` of the game and the sent line `look` for `alpha/aria`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`, and a client calls `SearchLines` for `alpha/aria` with the query `welc ari`, and then with the query `look`
- **THEN** the first reply holds the line `Welcome, aria.`, and the second reply holds the sent line `look`

#### Scenario: A line of a file of the format 1
- **GIVEN** `<dir>/j.db` is a journal file of the format 1 with the line `Welcome, aria.` of the game and the sent line `look` for `alpha/aria`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`, and a client calls `SearchLines` for `alpha/aria` with the query `welc ari`, and then with the query `look`
- **THEN** the first reply holds the line `Welcome, aria.`, and the second reply holds the sent line `look`

#### Scenario: A line of a restored journal
- **GIVEN** a backup of a journal that holds the line `The dragon enters the cave.` of the game for `alpha/aria`, and the user restored it to `<dir>/j.db`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`, and a client calls `SearchLines` for `alpha/aria` with the query `drag cav`
- **THEN** the reply holds that line

#### Scenario: A line after a restart
- **GIVEN** a server with `--journal-file <dir>/j.db` recorded the line `The ox sleeps.` of the game for `alpha/aria`, and the server restarted on the same file
- **WHEN** the game of `alpha/aria` sends the line `An oxcart passes.`, and a client calls `SearchLines` for `alpha/aria` with the query `oxc`
- **THEN** the reply holds the line `An oxcart passes.` and no other line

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

### Requirement: A request for IC lines names no sent line
IF a request sets `ic` and names the kind of the sent lines, THEN the call SHALL fail with `invalid_argument`. A request that sets `ic` SHALL name no kind, or only the kind of the lines of the game.

#### Scenario: The kinds with the field
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with `ic` set, one time with no kind, one time with `LINE_KIND_GAME`, one time with `LINE_KIND_SENT`, and one time with both kinds
- **THEN** the first two calls succeed
- **AND** the last two calls fail with `invalid_argument`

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
