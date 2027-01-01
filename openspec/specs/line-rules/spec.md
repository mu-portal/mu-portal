# line-rules Specification

## Purpose

Defines the line rules of a world: a match part that finds lines from the game, and the actions that apply to a line that matches. The first action is `stream`, which sends a line to named streams. The spec covers the checks of a rule, the order of the rules, the names from captures, the captures of several lines, and `mu world match`.

## Requirements

### Requirement: A rule is a match part and actions
A rule SHALL be a table `rules.<name>` of a layer, and the name of the table SHALL be the name of the rule. It SHALL have a match part, with `pattern`, `until` and `lines`, and the actions `stream`, `stop`, `style`, `ic` and `notify`. A rule with no action SHALL do nothing, and the server SHALL check none of its fields, except a table with an action. A rule with an action SHALL hold `pattern`. Another field in a rule with an action SHALL be an error that names the file, the name and the field.

#### Scenario: A rule with a stream loads
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[(\w+)\] '` and `stream = "chan-$1"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the rule `chan`
- **AND** the exit status is 0

#### Scenario: An unknown field
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"`, `stream = "chat"` and `colour = "red"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `colour`
- **AND** the exit status is 1

#### Scenario: A rule with no action
- **GIVEN** `global.toml` has the rule `hl-page` with `pattern = "pages"` and `colour = "red"`
- **AND** `global.toml` sets `disable.rules = ["mux-page"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `Bob pages: hi`
- **THEN** stdout is the line `main` TAB `Bob pages: hi`
- **AND** the exit status is 0

#### Scenario: An action with no pattern
- **GIVEN** the game `alpha` has the rule `chan` with `stream = "chat"` and no `pattern`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `pattern`
- **AND** the exit status is 1

#### Scenario: A field id in a rule
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"`, `stream = "chat"` and `id = "chan"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `rules.chan.id`
- **AND** the exit status is 1

#### Scenario: A rule with only ic loads
- **GIVEN** `global.toml` has the rule `sep` with `pattern = '^-----'` and `ic = false`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the rule `sep` with `ic = false`
- **AND** the exit status is 0

#### Scenario: A rule with only notify loads
- **GIVEN** `global.toml` has the rule `me` with `pattern = 'Aria'` and `notify = "bell"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the rule `me` with `notify = "bell"`

### Requirement: The fields of a rule are checked at the load
In a rule with an action, `pattern` and `until` SHALL be strings that compile as regular expressions. `lines` SHALL be an integer from 1 to 1000, in a rule that has `until`. `stream` SHALL be a string or a list of 1 to 8 strings. The server SHALL turn each entry of `stream` with no `$` to lower case. Then each such entry SHALL be a valid stream name other than `notices` and `sent`, because only the client writes those streams. Each error SHALL name the file, the name and the field.

#### Scenario: A pattern that does not compile
- **GIVEN** the character `alpha/aria` has the rule `chan` with `pattern = "(["` and `stream = "chat"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml`, `chan` and `pattern`
- **AND** the exit status is 1

#### Scenario: A fixed stream that is not a name
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and `stream = ["chat", "1chat"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `1chat`
- **AND** the exit status is 1

#### Scenario: A fixed stream in upper case
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\['` and `stream = "Chat"`
- **AND** `global.toml` sets `disable.rules = ["mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Public] hi`
- **THEN** stdout is the line `chat` TAB `[Public] hi`

#### Scenario: An empty list of streams
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and `stream = []`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `stream`
- **AND** the exit status is 1

#### Scenario: Too many streams
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and a `stream` list of 9 names
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `stream`
- **AND** the exit status is 1

#### Scenario: Lines out of range
- **GIVEN** the game `alpha` has the rule `who` with `pattern = "x"`, `stream = "who"`, `until = "y"` and `lines = 1001`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `who` and `lines`
- **AND** the exit status is 1

#### Scenario: Lines of zero
- **GIVEN** the game `alpha` has the rule `who` with `pattern = "x"`, `stream = "who"`, `until = "y"` and `lines = 0`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `who` and `lines`
- **AND** the exit status is 1

#### Scenario: Lines without until
- **GIVEN** the game `alpha` has the rule `who` with `pattern = "x"`, `stream = "who"` and `lines = 5`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `who` and `lines`
- **AND** the exit status is 1

#### Scenario: A fixed stream names the notices
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and `stream = ["NOTICES", "main"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `NOTICES`
- **AND** the exit status is 1

#### Scenario: A fixed stream names sent
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and `stream = ["main", "SENT"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `SENT`
- **AND** the exit status is 1

#### Scenario: A fixed stream that starts with sent
- **GIVEN** `global.toml` has the rule `mail` with `pattern = '^MAIL'` and `stream = "sent-mail"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `MAIL: one`
- **THEN** stdout is the line `sent-mail` TAB `MAIL: one`

### Requirement: A stream name follows the rule of a block name
A stream name SHALL be lower case. Before mu checks a name, it SHALL turn each upper-case letter to lower case. A stream name SHALL be 1 to 64 characters from `a` to `z`, `0` to `9`, `-` and `_`. It SHALL start with a letter, and SHALL NOT be a word of the layout sentences. These are the rules of a block name, so a stream name can also be the name of an `output`.

#### Scenario: A name that is a word of the sentences
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and `stream = "with"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `with`
- **AND** the exit status is 1

#### Scenario: The length of a name
- **GIVEN** `global.toml` has the rule `long` with `pattern = '^(\w+)$'` and `stream = "$1"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with a line of 64 letters `a` and a line of 65 letters `b`
- **THEN** the first fields of the two lines on stdout are the 64 letters `a` and `main`

#### Scenario: A word that the sentences no longer use
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and `stream = "showing"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0

### Requirement: A pattern has the full syntax of fancy-regex
A pattern SHALL accept named groups, lookahead, lookbehind, back-references and inline flags such as `(?i)`. Case SHALL count unless a flag says otherwise. A pattern SHALL match the text of the line without its color codes, cut as the requirement "A rule sees the start of a long line" says.

#### Scenario: A lookbehind and a named group
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '(?<=^\[)(?<chan>\w+)(?=\] )'` and `stream = "chan-$chan"`
- **AND** `global.toml` sets `disable.rules = ["mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Ooc] hi`
- **THEN** stdout is the line `chan-ooc` TAB `[Ooc] hi`

#### Scenario: A back-reference
- **GIVEN** `global.toml` has the rule `twice` with `pattern = '^(\w+) \1$'` and `stream = "echo"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `hey hey` and `hey you`
- **THEN** stdout is the lines `echo` TAB `hey hey` and `main` TAB `hey you`

#### Scenario: Case counts
- **GIVEN** `global.toml` has the rule `pub` with `pattern = '^\[public\]'` and `stream = "public"`
- **AND** `global.toml` sets `disable.rules = ["mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Public] hi`
- **THEN** stdout is the line `main` TAB `[Public] hi`

#### Scenario: A colored line
- **GIVEN** `global.toml` has the rule `pub` with `pattern = '^\[Public\] hi$'` and `stream = "public"`
- **AND** `global.toml` sets `disable.rules = ["mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line ESC `[1m[Public]` ESC `[0m hi`
- **THEN** the first field of the line on stdout is `public`
- **AND** the second field holds the two color codes of the input

### Requirement: A stream name comes from a template
The server SHALL expand `$1`, `$name`, `${name}` and `$$` in each entry of `stream` with the captures of the match. A group that did not take part in the match SHALL give an empty text. The server SHALL turn each result to lower case and each space in it to `__`, and SHALL drop a name that is twice in the list. A bad name SHALL add no stream. The other names of the rule and the streams of the other rules SHALL stay.

#### Scenario: A space and an underscore in a captured name
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[([^\]]+)\] '` and `stream = "chan-$1"`
- **AND** `global.toml` sets `disable.rules = ["mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `[RP Requests] hi` and `[RP_request] yo`
- **THEN** stdout is the lines `chan-rp__requests` TAB `[RP Requests] hi` and `chan-rp_request` TAB `[RP_request] yo`
- **AND** stderr is empty

#### Scenario: One stream for each channel
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[([\w-]+)\] '` and `stream = "chan-$1"`
- **AND** `global.toml` sets `disable.rules = ["mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `[Public] hi` and `[RP-Help] yo`
- **THEN** stdout is the lines `chan-public` TAB `[Public] hi` and `chan-rp-help` TAB `[RP-Help] yo`

#### Scenario: A name from a capture that is not valid
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[([^\]]+)\] '` and `stream = "chan-$1"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Role.Play] hi`
- **THEN** stdout is the line `main` TAB `[Role.Play] hi`

#### Scenario: A line in two streams
- **GIVEN** `global.toml` has the rule `page` with `pattern = 'pages: '` and `stream = ["pages", "main"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `Bob pages: hi`
- **THEN** stdout is the line `pages,main` TAB `Bob pages: hi`

#### Scenario: A bad name beside a good name of the rule
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[([^\]]+)\] '` and `stream = ["chan-$1", "chat"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Role.Play] hi`
- **THEN** stdout is the line `chat` TAB `[Role.Play] hi`
- **AND** stderr names `chan` and `chan-role.play`

#### Scenario: A bad name beside the stream of another rule
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[([^\]]+)\] '` and `stream = "chan-$1"`, and then the rule `bob` with `pattern = 'Bob'` and `stream = "bob"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Role.Play] Bob waves`
- **THEN** stdout is the line `bob` TAB `[Role.Play] Bob waves`
- **AND** stderr names `chan` and `chan-role.play`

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

### Requirement: Only lines from the game are matched
The server SHALL run the rules on the lines from the game only. Each other event SHALL have the one stream `main`. Prompts, side-protocol messages, player lines, echoes, logins, connects and script errors are such events.

#### Scenario: The line that the player sends
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '\[Public\]'` and `stream = "public"`
- **AND** a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client sends `[Public] hi` to `alpha/aria` and reads the stream
- **THEN** the player event `[Public] hi` has the one stream `main`
- **AND** the game event `You say, "[Public] hi"` has the one stream `public`

### Requirement: A capture can span several lines
If a rule has `until`, the line that matches `pattern` SHALL start a capture of that rule. The rule SHALL add the same streams to each later line from the game. The capture SHALL include the first later line that matches `until`, and SHALL end there. While a capture runs, the `pattern` of its rule SHALL NOT run, and the other rules SHALL still run. The line that starts a capture SHALL NOT end it. A match whose names are all bad SHALL start no capture.

#### Scenario: A WHO list
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^Player Name'`, `until = 'players are connected\.$'` and `stream = "who"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `Player Name  Idle`, `Aria  3m`, `2 players are connected.` and `Bob says, "hi"`
- **THEN** the first fields of the four lines on stdout are `who`, `who`, `who` and `main`

#### Scenario: A line that starts and could end
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^WHO'`, `until = 'WHO'` and `stream = "who"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `WHO list`, `Aria` and `end of WHO`
- **THEN** the first fields of the three lines on stdout are `who`, `who` and `who`

#### Scenario: Another rule during a capture
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^Player Name'`, `until = '^End'` and `stream = "who"`, and then the rule `chan` with `pattern = '^\['` and `stream = "chat"`
- **AND** `global.toml` sets `disable.rules = ["mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `Player Name`, `[Public] hi`, `End` and `[Public] yo`
- **THEN** the first fields of the four lines on stdout are `who`, `who,chat`, `who` and `chat`

#### Scenario: A bad name starts no capture
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^WHO (.+)$'`, `until = '^End'` and `stream = "who-$1"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `WHO a.b` and `Aria`
- **THEN** the first fields of the two lines on stdout are `main` and `main`

#### Scenario: A bad name beside a good name starts a capture
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^WHO (.+)$'`, `until = '^End'` and `stream = ["who-$1", "who"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `WHO a.b`, `Aria`, `End` and `x`
- **THEN** the first fields of the four lines on stdout are `who`, `who`, `who` and `main`

### Requirement: A capture ends at its line limit
A capture SHALL hold at most `lines` lines, the first included. `lines` SHALL default to 100. When a capture reaches that count, it SHALL end, and each other capture SHALL go on. The server SHALL then match the `pattern` of its rule again on the next line.

#### Scenario: A capture that never sees its end
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^WHO'`, `until = '^End'`, `lines = 2` and `stream = "who"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `WHO`, `Aria`, `Bob` and `WHO`
- **THEN** the first fields of the four lines on stdout are `who`, `who`, `main` and `who`

#### Scenario: A capture of one line
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^WHO'`, `until = '^End'`, `lines = 1` and `stream = "who"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `WHO` and `Aria`
- **THEN** the first fields of the two lines on stdout are `who` and `main`

#### Scenario: The default limit
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^WHO'`, `until = '^End'` and `stream = "who"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `WHO` and then 100 lines `x`
- **THEN** the first field of the first 100 lines on stdout is `who`, and the first field of the last line is `main`

#### Scenario: Two captures with their own limits
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^GO'`, `until = '^End'`, `lines = 2` and `stream = "who"`, and then the rule `log` with `pattern = '^GO'`, `until = '^End'`, `lines = 3` and `stream = "log"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `GO`, `one`, `two` and `three`
- **THEN** the first fields of the four lines on stdout are `who,log`, `who,log`, `log` and `main`

### Requirement: A capture ends at a disconnect
If its world disconnects, each capture SHALL end. On the first line from the game after a connect, the server SHALL match the `pattern` of each rule.

#### Scenario: A drop during a capture
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^You say, "WHO'`, `until = '^End'` and `stream = "who"`
- **AND** a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client sends `WHO` and then `@drop` to `alpha/aria`, connects `alpha/aria` again, sends `hi`, and reads the stream
- **THEN** the game event `You say, "WHO"` has the one stream `who`
- **AND** the game event `You say, "hi"` has the one stream `main`

#### Scenario: A drop during two captures
- **GIVEN** `global.toml` has the rules `who` and `log`, both with `pattern = '^You say, "WHO'` and `until = '^End'`, with `stream = "who"` and `stream = "log"`
- **AND** a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client sends `WHO` and then `@drop` to `alpha/aria`, connects `alpha/aria` again, sends `hi`, and reads the stream
- **THEN** the game event `You say, "WHO"` has the streams `who` and `log`
- **AND** the game event `You say, "hi"` has the one stream `main`

### Requirement: A slow match counts as no match
If a match passes the backtrack limit of the engine, the match SHALL stop and count as no match for that rule, and the server SHALL try the next rule. The server SHALL record one script error event that names the rule and the backtrack limit. It SHALL record no other such event for that rule until the world connects again. Bad-name and slow-rule events SHALL NOT count against this limit.

#### Scenario: A pattern that backtracks too much
- **GIVEN** `global.toml` has the rule `slow` with `pattern = '^You say, "(a|aa)+\1b'` and `stream = "slow"`, and then the rule `all` with `pattern = '^You say, "a'` and `stream = "rest"`
- **AND** a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client sends a line of 40 `a` characters to `alpha/aria` and reads the stream
- **THEN** the game event of that line has the one stream `rest`
- **AND** the first script error event of that line has a text that contains `slow` and `backtrack limit`

### Requirement: `mu world match` shows the streams of each line
`mu world match <world> --config <dir>` SHALL read lines from stdin. It SHALL match each one as a line from the game of that world, with one capture state for the whole input. For each line it SHALL print the streams with a comma between them, then a tab, then the line. It SHALL print each script error on stderr and still exit 0. An unknown world or a bad configuration SHALL be an error with the exit status 1.

#### Scenario: An unknown world
- **WHEN** the user runs `mu world match nowhere/nobody --config <dir>` with an empty stdin
- **THEN** stderr names `nowhere/nobody`
- **AND** the exit status is 1

#### Scenario: No rules
- **GIVEN** the configuration has no rule with an action
- **AND** `global.toml` sets `disable.rules = ["mux-page", "mux-channel", "mux-connect"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `main` TAB `hi`
- **AND** the exit status is 0

#### Scenario: A bad name on stderr
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[([^\]]+)\] '` and `stream = "chan-$1"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Role.Play] hi`
- **THEN** stderr holds one line that contains `chan` and `chan-role.play`
- **AND** the exit status is 0

### Requirement: `mu world match` splits stdin into lines
`mu world match` SHALL split stdin into lines with the line rule of a session. It SHALL drop each CR, and it SHALL cut a line at the longest line that a session holds. It SHALL NOT apply the telnet steps of a session: it SHALL keep a NUL after a CR, which a session drops.

#### Scenario: A carriage return in a line
- **GIVEN** the configuration has a rule with the pattern `^two$` and the stream `x`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `t`, a CR, and `wo`
- **THEN** stdout is the line `x` TAB `two`

#### Scenario: A NUL after a carriage return
- **GIVEN** the configuration has a rule with the pattern `^ab$` and the stream `x`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `a`, a CR, a NUL, and `b`
- **THEN** stdout is the line `main` TAB `a`, a NUL, and `b`

#### Scenario: A line longer than a session holds
- **GIVEN** the configuration has a rule with the pattern `^a` and the stream `x`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with one stdin line of `a` characters, 3 longer than the longest line that a session holds
- **THEN** stdout has two lines, and each one starts with `x` TAB

### Requirement: A rule sees the start of a long line
The server SHALL give `pattern` and `until` only the first `match_kib` KiB of the text of a line without its color codes. It SHALL cut the text at the last character boundary at or before that count of bytes, so no character is cut in two. The cut SHALL change only what a rule sees: the event and the output of `mu world match` SHALL hold the whole line.

#### Scenario: A word after the cut
- **GIVEN** `global.toml` has the rule `end` with `pattern = 'b'` and `stream = "x"`, and no layer sets `match_kib`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with one stdin line of 8192 `a` characters and then `b`
- **THEN** the first field of the line on stdout is `main`
- **AND** the second field holds all 8193 characters of the input line

#### Scenario: A word before the cut
- **GIVEN** `global.toml` has the rule `end` with `pattern = 'b'` and `stream = "x"`, and no layer sets `match_kib`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with one stdin line of 8191 `a` characters and then `b`
- **THEN** the first field of the line on stdout is `x`

#### Scenario: A character across the cut
- **GIVEN** `global.toml` has the rule `end` with `pattern = 'é'` and `stream = "x"`, and no layer sets `match_kib`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with one stdin line of 8191 `a` characters and then `é`, which is 2 bytes in UTF-8
- **THEN** the first field of the line on stdout is `main`

#### Scenario: A world that sets a wider cut
- **GIVEN** `global.toml` has the rule `end` with `pattern = 'b'` and `stream = "x"`, and the character `alpha/aria` sets `match_kib = 32`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with two stdin lines
- **AND** the first line is 32767 `a` characters and then `b`, and the second line is 32768 `a` characters and then `b`
- **THEN** the first fields of the two lines on stdout are `x` and `main`

#### Scenario: A character that ends at the cut
- **GIVEN** `global.toml` has the rule `end` with `pattern = 'é'` and `stream = "x"`, and no layer sets `match_kib`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with one stdin line of 8190 `a` characters and then `é`
- **THEN** the first field of the line on stdout is `x`

#### Scenario: A wider cut in the session
- **GIVEN** the world `alpha/aria` on the fake game has `match_kib = 32` and the rule `end` with `pattern = 'b"$'` and `stream = "x"`
- **WHEN** the session of the world sends a line of 9000 `a` characters and then `b`, and the game echoes it
- **THEN** the game event of the echo has the one stream `x`
- **AND** its text holds all 9001 characters that the session sent

#### Scenario: Color codes do not count
- **GIVEN** `global.toml` has the rule `end` with `pattern = 'b'` and `stream = "x"`, and no layer sets `match_kib`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with one stdin line of ESC `[1m`, 8191 `a` characters and then `b`
- **THEN** the first field of the line on stdout is `x`

#### Scenario: The cut applies to until
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^WHO'`, `until = 'End'` and `stream = "who"`, and no layer sets `match_kib`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `WHO`, a line of 8192 `a` characters and then `End`, and `x`
- **THEN** the first fields of the three lines on stdout are `who`, `who` and `who`

### Requirement: A slow rule is off until the world connects again
IF one match of a rule takes more than 250 ms, THEN the server SHALL turn that rule off until the world connects again. This applies to `pattern` and to `until`, and to each result of the match, an error of the engine included. A match of exactly 250 ms SHALL NOT be slow. The result of that match SHALL stand for its line. The server SHALL record one script error that names the rule and the limit of 250 ms. A rule that is off SHALL NOT run, SHALL start no capture, and SHALL record no other error.

#### Scenario: A slow pattern
- **GIVEN** the rule `slow` with `pattern = '^a'` and `stream = "slow"`, and then the rule `all` with `pattern = '^a'` and `stream = "rest"`
- **AND** the match of `slow` on the line `a1` takes more than 250 ms
- **WHEN** the rules of one world match the lines `a1` and `a2`
- **THEN** the streams of the two lines are `slow,rest` and `rest`
- **AND** the first line gives one error whose text contains `slow` and `250 ms`, and the second line gives no error

#### Scenario: A slow pattern with no match
- **GIVEN** the rule `slow` with `pattern = '^b'` and `stream = "slow"`, and then the rule `all` with `pattern = '^a'` and `stream = "rest"`
- **AND** the match of `slow` on the line `a1` takes more than 250 ms
- **WHEN** the rules of one world match the line `a1`
- **THEN** the stream of the line is `rest`
- **AND** the line gives one error whose text contains `slow` and `250 ms`

#### Scenario: A slow match that ends at the backtrack limit
- **GIVEN** the rule `slow` with `pattern = '^a'` and `stream = "slow"`, and then the rule `all` with `pattern = '^a'` and `stream = "rest"`
- **AND** the match of `slow` on the line `a1` ends at the backtrack limit after more than 250 ms
- **WHEN** the rules of one world match the lines `a1` and `a2`
- **THEN** the streams of the two lines are `rest` and `rest`
- **AND** the first line gives an error whose text contains `slow` and `250 ms`, and the second line gives no error

#### Scenario: A slow pattern with a bad name
- **GIVEN** the rule `chan` with `pattern = '^\[([^\]]+)\] '` and `stream = "chan-$1"`
- **AND** the match of `chan` on the line `[Role.Play] hi` takes more than 250 ms
- **WHEN** the rules of one world match the line `[Role.Play] hi`
- **THEN** the stream of the line is `main`
- **AND** the line gives two errors: one whose text contains `250 ms`, and one whose text contains `chan-role.play`

#### Scenario: A match of exactly 250 ms
- **GIVEN** the rule `slow` with `pattern = '^a'` and `stream = "slow"`
- **AND** the match of `slow` on the line `a1` takes exactly 250 ms
- **WHEN** the rules of one world match the lines `a1` and `a2`
- **THEN** the streams of the two lines are `slow` and `slow`
- **AND** neither line gives an error

#### Scenario: A connect turns the rule on again
- **GIVEN** the rule `slow` of the scenario "A slow pattern" is off after the line `a1`
- **WHEN** the world connects again, and the rules match the line `a3`
- **THEN** the streams of `a3` are `slow,rest`

#### Scenario: A slow pattern starts no capture
- **GIVEN** the rule `who` with `pattern = '^WHO'`, `until = '^End'` and `stream = "who"`
- **AND** the match of `who` on the line `WHO` takes more than 250 ms
- **WHEN** the rules of one world match the lines `WHO` and `Aria`
- **THEN** the streams of the two lines are `who` and `main`

#### Scenario: A slow until ends the capture
- **GIVEN** the rule `who` with `pattern = '^WHO'`, `until = '^End'` and `stream = "who"`, and the line `WHO` started a capture
- **AND** the match of `until` on the line `Aria` takes more than 250 ms
- **WHEN** the rules of the world match the lines `Aria` and `Bob`
- **THEN** the streams of the two lines are `who` and `main`
- **AND** the line `Aria` gives one error whose text contains `who` and `250 ms`

#### Scenario: A slow rule with stop
- **GIVEN** the rule `slow` with `pattern = '^a'`, `stream = "slow"` and `stop = true`, and then the rule `all` with `pattern = '^a'` and `stream = "rest"`
- **AND** the match of `slow` on the line `a1` takes more than 250 ms
- **WHEN** the rules of one world match the lines `a1` and `a2`
- **THEN** the streams of the two lines are `slow` and `rest`

### Requirement: An error of the engine counts as no match
IF a match of a rule fails with an error of the engine, THEN the match SHALL count as no match. The backtrack limit has its own requirement. For `pattern`, the server SHALL try the next rule. For `until`, the capture SHALL go on. The server SHALL record one script error that names the rule and the error of the engine. It SHALL record no other such error for that rule until the world connects again. A slow-match or bad-name error of the same rule SHALL NOT count against this limit.

#### Scenario: A stack overflow of the engine
- **GIVEN** the rule `deep` with `pattern = '^a'` and `stream = "deep"`, and then the rule `all` with `pattern = '^a'` and `stream = "rest"`
- **AND** each match of `deep` fails with a stack overflow of the engine
- **WHEN** the rules of one world match the lines `a1` and `a2`
- **THEN** the streams of the two lines are `rest` and `rest`
- **AND** the first line gives one error whose text contains `deep` and `stack`, and not `backtrack limit`
- **AND** the second line gives no error

### Requirement: A panic in a match turns the rule off
IF the engine panics during a match of a rule, THEN the server SHALL catch the panic, and the session SHALL go on. This applies to `pattern` and to `until`. The match SHALL count as no match. The server SHALL turn that rule off until the world connects again, and SHALL record one script error that names the rule. A capture of that rule SHALL end, and the line SHALL keep the streams of the capture.

#### Scenario: A pattern that panics
- **GIVEN** the rule `boom` with `pattern = '^a'` and `stream = "boom"`, and then the rule `all` with `pattern = '^a'` and `stream = "rest"`
- **AND** each match of `boom` panics
- **WHEN** the rules of one world match the lines `a1` and `a2`
- **THEN** the streams of the two lines are `rest` and `rest`
- **AND** the first line gives one error whose text contains `boom` and `panicked`, and the second line gives no error

#### Scenario: An until that panics
- **GIVEN** the rule `who` with `pattern = '^WHO'`, `until = '^End'` and `stream = "who"`, and the line `WHO` started a capture
- **AND** the match of `until` on the line `Aria` panics
- **WHEN** the rules of the world match the lines `Aria` and `WHO`
- **THEN** the streams of the two lines are `who` and `main`
- **AND** the line `Aria` gives one error whose text contains `who` and `panicked`

### Requirement: A name with a dot needs quotes
TOML reads `[rules.a.b]` as a table `b` inside the rule `a`. If a rule with no action holds a table with an action, at any depth, that table SHALL be an error. The error SHALL name the file, the name of the rule and the table.

#### Scenario: An id with a dot and no quotes
- **GIVEN** `global.toml` has the table `[rules.chan.public]` with `pattern = "hi"` and `stream = "chat"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `global.toml` and `rules.chan.public`
- **AND** the exit status is 1

#### Scenario: An id with a dot in quotes
- **GIVEN** `global.toml` has the table `[rules."chan.public"]` with `pattern = "hi"` and `stream = "chat"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `chat` TAB `hi`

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

### Requirement: The rules run from the character to the built-in type
The rules of a world SHALL run in the order of the check: the rules of the character, of the game, of the user types, of `global.toml`, and then of the built-in types. In a chain of types, the type that the game names SHALL come first, and then each type that the one before it extends. In one file, the rules SHALL run in the order of the file. A rule that replaces an inherited rule SHALL run in the place of its own file.

#### Scenario: A rule in each layer
- **GIVEN** the game `alpha` extends the user type `one`, `one` extends the user type `two`, and `two` extends `tinymux`
- **AND** the character, the game, `one`, `two` and `global.toml` each have a rule of their own with `pattern = 'hi'`, with the streams `aria`, `alpha`, `one`, `two` and `global`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `aria,alpha,one,two,global` TAB `hi`

#### Scenario: The order of a file
- **GIVEN** `global.toml` has the rules `zed`, `bob` and `mid` in that order, each with `pattern = 'hi'` and its own name as the stream
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `zed,bob,mid` TAB `hi`

#### Scenario: A rule that replaces an inherited rule
- **GIVEN** `global.toml` has the rules `page` and `chan` in that order, with `pattern = 'hi'` and the streams `old` and `chan`
- **AND** the game `alpha` has the rules `ooc` and `page` in that order, with `pattern = 'hi'` and the streams `ooc` and `new`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `ooc,new,chan` TAB `hi`

#### Scenario: A rule of a built-in type
- **GIVEN** a test gives the resolver the built-in type `tinymux` with the rule `t`
- **AND** the game `alpha` extends `tinymux`, `global.toml` has the rule `g`, and the character has the rule `c`
- **WHEN** the test resolves the world `alpha/aria`
- **THEN** the world holds the rules `c`, `g` and `t`, in that order

### Requirement: A rule with stop ends the check
WHEN a rule with `stop = true` applies to a line, the server SHALL run no later rule on that line. The line SHALL keep the streams of the rules before it. The default of `stop` SHALL be `false`. A rule with `stop` and no `stream` SHALL add no stream. A match whose names are all bad SHALL still end the check. A rule that does not match SHALL NOT end it. A `stop` that is not a boolean SHALL be an error that names the file, the name and the field.

#### Scenario: A stop of a character rule
- **GIVEN** the character `alpha/aria` has the rule `bob` with `pattern = '^Bob pages: '`, `stream = "bob"` and `stop = true`, and `global.toml` has the rule `page` with `pattern = ' pages: '` and `stream = "pages"`
- **AND** `global.toml` sets `disable.rules = ["mux-page"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `Bob pages: hi` and `Ann pages: hi`
- **THEN** the first fields of the two lines on stdout are `bob` and `pages`

#### Scenario: The rules before a stop
- **GIVEN** `global.toml` has the rules `a`, `b` and `c` in that order, each with `pattern = 'hi'` and its own name as the stream, and `b` has `stop = true`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `a,b` TAB `hi`

#### Scenario: A stop with no stream
- **GIVEN** the character `alpha/aria` has the rule `keep` with `pattern = '^\[Public\]'` and `stop = true`, and `global.toml` has the rule `chan` with `pattern = '^\['` and `stream = "chat"`
- **AND** `global.toml` sets `disable.rules = ["mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `[Public] hi` and `[Help] yo`
- **THEN** the first fields of the two lines on stdout are `main` and `chat`

#### Scenario: A stop of false
- **GIVEN** `global.toml` has the rules `a` and `b` in that order, each with `pattern = 'hi'` and its own name as the stream, and `a` has `stop = false`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `a,b` TAB `hi`

#### Scenario: A stop after a bad name
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[([^\]]+)\] '`, `stream = "chan-$1"` and `stop = true`, and then the rule `all` with `pattern = 'hi'` and `stream = "rest"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Role.Play] hi`
- **THEN** stdout is the line `main` TAB `[Role.Play] hi`

#### Scenario: A stop that is not a boolean
- **GIVEN** the game `alpha` has the rule `bob` with `pattern = "x"`, `stream = "bob"` and `stop = "yes"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `bob` and `stop`
- **AND** the exit status is 1

### Requirement: Several captures can run at one time
Each rule with `until` SHALL have a capture of its own, so several captures can run at one time. A line SHALL get the streams of each capture that holds it. The end of one capture SHALL NOT end another one.

#### Scenario: Two captures that overlap
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^WHO'`, `until = '^End'` and `stream = "who"`, and then the rule `log` with `pattern = '^LOG'`, `until = '^Done'` and `stream = "log"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `LOG`, `WHO`, `Aria`, `End`, `Bob`, `Done` and `x`
- **THEN** the first fields of the seven lines on stdout are `log`, `who,log`, `who,log`, `who,log`, `log`, `log` and `main`

### Requirement: A stop holds for the lines of a capture
WHILE a capture of a rule with `stop = true` runs, the server SHALL run no later rule on each line of the capture. If an earlier rule ends the check of a line, a capture of a later rule SHALL NOT hold that line. The line SHALL NOT count against `lines` of that capture, and SHALL NOT end it.

#### Scenario: A capture with stop
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^WHO'`, `until = '^End'`, `stream = "who"` and `stop = true`, and then the rule `chan` with `pattern = '^\['` and `stream = "chat"`
- **AND** `global.toml` sets `disable.rules = ["mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `WHO`, `[Public] hi`, `End` and `[Public] yo`
- **THEN** the first fields of the four lines on stdout are `who`, `who`, `who` and `chat`

#### Scenario: A capture with stop and no stream
- **GIVEN** `global.toml` has the rule `hush` with `pattern = '^WHO'`, `until = '^End'` and `stop = true`, and then the rule `chan` with `pattern = '^\['` and `stream = "chat"`
- **AND** `global.toml` sets `disable.rules = ["mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `WHO`, `[Public] hi`, `End` and `[Public] yo`
- **THEN** the first fields of the four lines on stdout are `main`, `main`, `main` and `chat`

#### Scenario: A line that a capture does not see
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\['`, `stream = "chat"` and `stop = true`, and then the rule `who` with `pattern = '^WHO'`, `until = '^End'`, `lines = 2` and `stream = "who"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `WHO`, `[Public] hi`, `Aria` and `Bob`
- **THEN** the first fields of the four lines on stdout are `who`, `chat`, `who` and `main`

#### Scenario: An end that a capture does not see
- **GIVEN** `global.toml` has the rule `fin` with `pattern = '^End'`, `stream = "fin"` and `stop = true`, and then the rule `who` with `pattern = '^WHO'`, `until = '^End'` and `stream = "who"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `WHO`, `End` and `Aria`
- **THEN** the first fields of the three lines on stdout are `who`, `fin` and `who`

### Requirement: A line has at most 8 streams
IF the rules give a line more than 8 different streams, THEN the line SHALL keep the first 8, in the order of the check, and the server SHALL drop the others. For each rule that lost a name, the server SHALL record a script error event that names the rule and its first dropped name. It SHALL record no other such event for that rule until the world connects again.

#### Scenario: Ten streams of two rules
- **GIVEN** `global.toml` has the rule `a` with `pattern = 'hi'` and the streams `s1` to `s5`, and then the rule `b` with `pattern = 'hi'` and the streams `s6` to `s10`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `hi one` and `hi two`
- **THEN** the first field of each line on stdout is `s1,s2,s3,s4,s5,s6,s7,s8`
- **AND** exactly one line of stderr names `b` and `s9`

#### Scenario: Eight streams and a name twice
- **GIVEN** `global.toml` has the rule `a` with `pattern = 'hi'` and the streams `s1` to `s8`, and then the rule `b` with `pattern = 'hi'` and the streams `s1` and `s8`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** the first field of the line on stdout is `s1,s2,s3,s4,s5,s6,s7,s8`
- **AND** stderr is empty

### Requirement: The action style is a table of fields
`style` SHALL be a table with at least one of the fields `fg`, `bg`, `bold`, `dim`, `italic`, `underline`, `reverse` and `reset`, and it can hold the field `on`. `fg` and `bg` SHALL take the values of a color of the client theme. `on` SHALL be a string, and each other field SHALL be a boolean. IF a style breaks one of these rules, THEN the load SHALL give an error that names the file, the name of the rule and the field.

#### Scenario: A style of each field loads
- **GIVEN** `global.toml` has the rule `me` with `pattern = 'Aria'` and `style = { fg = "#e5c07b", bg = 17, bold = true, dim = false, italic = true, underline = true, reverse = false, reset = true, on = "line" }`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the rule `me`
- **AND** the exit status is 0

#### Scenario: An unknown field of a style
- **GIVEN** the game `alpha` has the rule `me` with `pattern = 'Aria'` and `style = { colour = "red" }`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `rules.me.style.colour`
- **AND** the exit status is 1

#### Scenario: A bad color
- **GIVEN** the character `alpha/aria` has the rule `me` with `pattern = 'Aria'` and `style = { fg = "gold" }`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml` and `rules.me.style.fg`
- **AND** the exit status is 1

#### Scenario: An index past the last color
- **GIVEN** `global.toml` has the rule `me` with `pattern = 'Aria'` and `style = { bg = 256 }`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `global.toml` and `rules.me.style.bg`
- **AND** the exit status is 1

#### Scenario: An attribute that is no boolean
- **GIVEN** `global.toml` has the rule `me` with `pattern = 'Aria'` and `style = { bold = "yes" }`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `global.toml` and `rules.me.style.bold`
- **AND** the exit status is 1

#### Scenario: A style that sets nothing
- **GIVEN** `global.toml` has the rule `me` with `pattern = 'Aria'` and `style = { on = "line" }`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `global.toml` and `rules.me.style`
- **AND** the exit status is 1

#### Scenario: A style that is no table
- **GIVEN** `global.toml` has the rule `me` with `pattern = 'Aria'` and `style = "red"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `global.toml` and `rules.me.style`
- **AND** the exit status is 1

### Requirement: A rule with style takes no until
IF a rule has both `style` and `until`, THEN the load SHALL give an error that names the file, the name of the rule and the field `style`.

#### Scenario: A style on a capture
- **GIVEN** the game `alpha` has the rule `who` with `pattern = '^Player Name'`, `until = 'connected\.$'`, `stream = "who"` and `style = { fg = "cyan" }`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `rules.who.style` and `until`
- **AND** the exit status is 1

### Requirement: The field on chooses the text of a style
A style with no `on` SHALL apply to each match of `pattern` in the line. With `on = "line"`, it SHALL apply to the whole line if `pattern` matches. Each other value of `on` SHALL be the name of a group of `pattern`, and the style SHALL apply to the text of that group in each match. Without `line`, a match or a group with no text SHALL get no style. IF `on` names no group of `pattern`, THEN the load SHALL give an error that names the file, the name of the rule and the field.

#### Scenario: Each match
- **GIVEN** `global.toml` has the rule `me` with `pattern = '\bAria\b'` and `style = { bold = true }`
- **WHEN** the user runs `mu world match alpha/aria --styles --config <dir>` with the stdin line `Aria waves to Aria, not to Ariadne.`
- **THEN** the first field on stdout is `me 0-4 bold, me 14-18 bold`

#### Scenario: The whole line
- **GIVEN** `global.toml` has the rule `me` with `pattern = 'Aria'` and `style = { on = "line", bg = "blue" }`
- **WHEN** the user runs `mu world match alpha/aria --styles --config <dir>` with the stdin lines `Hi, Aria and Aria` and `Hi, Bob`
- **THEN** the first field of the first line on stdout is `me 0-17 bg=blue`
- **AND** the first field of the second line is empty

#### Scenario: A match with no text on the whole line
- **GIVEN** `global.toml` has the rule `x` with `pattern = '^'` and `style = { on = "line", bold = true }`
- **WHEN** the user runs `mu world match alpha/aria --styles --config <dir>` with the stdin lines `Hi` and an empty line
- **THEN** the first field of the first line on stdout is `x 0-2 bold`
- **AND** the first field of the second line is empty

#### Scenario: A named group
- **GIVEN** `global.toml` has the rule `page` with `pattern = '(?<who>\w+) pages: '` and `style = { on = "who", italic = true }`
- **WHEN** the user runs `mu world match alpha/aria --styles --config <dir>` with the stdin line `Bob pages: hi`
- **THEN** the first field on stdout is `page 0-3 italic`

#### Scenario: A group that did not take part
- **GIVEN** `global.toml` has the rule `x` with `pattern = '(?<a>one)|two'` and `style = { on = "a", bold = true }`
- **WHEN** the user runs `mu world match alpha/aria --styles --config <dir>` with the stdin line `two one`
- **THEN** the first field on stdout is `x 4-7 bold`

#### Scenario: A match with no text
- **GIVEN** `global.toml` has the rule `x` with `pattern = 'a*'` and `style = { bold = true }`
- **WHEN** the user runs `mu world match alpha/aria --styles --config <dir>` with the stdin line `baab`
- **THEN** the first field on stdout is `x 1-3 bold`

#### Scenario: A group that the pattern does not have
- **GIVEN** `global.toml` has the rule `page` with `pattern = '(?<who>\w+) pages: '` and `style = { on = "whom", bold = true }`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `global.toml`, `rules.page.style.on` and `whom`
- **AND** the exit status is 1

### Requirement: The styles of the rules follow the order of the check
The rules with `style` SHALL run in the order of the check on the text that a rule sees, cut at `match_kib`. A rule whose `pattern` matches and that has `stop = true` SHALL end the check for the styles of the line, whether or not it has a style. A rule with `until` and `stop` SHALL do this only on a line that its `pattern` matches. A rule with `style` and with neither `stream` nor `stop` SHALL change no stream.

#### Scenario: A stop before a style
- **GIVEN** the character `alpha/aria` has the rule `quiet` with `pattern = '^\[Public\]'` and `stop = true`, and `global.toml` has the rule `me` with `pattern = 'Aria'` and `style = { bold = true }`
- **WHEN** the user runs `mu world match alpha/aria --styles --config <dir>` with the stdin lines `[Public] Aria` and `Aria`
- **THEN** the first field of the first line on stdout is empty
- **AND** the first field of the second line is `me 0-4 bold`

#### Scenario: A stop of the rule itself
- **GIVEN** `global.toml` has the rules `a` and `b` in that order, with `pattern = 'Aria'`, `style = { bold = true }` and `stop = true` in `a`, and `pattern = 'Aria'` and `style = { fg = "red" }` in `b`
- **WHEN** the user runs `mu world match alpha/aria --styles --config <dir>` with the stdin line `Aria`
- **THEN** the first field on stdout is `a 0-4 bold`

#### Scenario: A stop on the lines of a capture
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^WHO'`, `until = '^End'` and `stop = true`, and then the rule `me` with `pattern = 'Aria'` and `style = { bold = true }`
- **WHEN** the user runs `mu world match alpha/aria --styles --config <dir>` with the stdin lines `WHO Aria` and `Aria`
- **THEN** the first field of the first line on stdout is empty
- **AND** the first field of the second line is `me 0-4 bold`

#### Scenario: A style changes no stream
- **GIVEN** `global.toml` has the rule `me` with `pattern = 'Aria'` and `style = { bold = true }`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `Aria waves.`
- **THEN** stdout is the line `main` TAB `Aria waves.`

#### Scenario: A word after the cut
- **GIVEN** `global.toml` has the rule `end` with `pattern = 'b'` and `style = { bold = true }`, and no layer sets `match_kib`
- **WHEN** the user runs `mu world match alpha/aria --styles --config <dir>` with one stdin line of 8191 `a` characters and then `bb`
- **THEN** the first field on stdout is `end 8191-8192 bold`

### Requirement: `mu world match --styles` shows the styles of each line
WHERE the user gives `--styles`, `mu world match` SHALL print for each line the styles in place of the streams, then a tab, then the line. It SHALL print the styles in the order of the check, with a comma and a space between two of them. A line with no style SHALL have an empty first field. The verb SHALL print each error of a pattern on stderr and still exit 0. `--styles` SHALL conflict with `--names` and `--pages`.

#### Scenario: Two rules on a line
- **GIVEN** `global.toml` has the rules `b` and `a` in that order, with `pattern = 'Aria'` and `style = { bold = true }` in `b`, and `pattern = 'Hi'` and `style = { fg = "red" }` in `a`
- **WHEN** the user runs `mu world match alpha/aria --styles --config <dir>` with the stdin lines `Hi Aria` and `Bob`
- **THEN** stdout is the lines `b 3-7 bold, a 0-2 fg=red` TAB `Hi Aria` and TAB `Bob`
- **AND** the exit status is 0

#### Scenario: A pattern that backtracks too much
- **GIVEN** `global.toml` has the rule `slow` with `pattern = '^(a|aa)+\1b'` and `style = { bold = true }`
- **WHEN** the user runs `mu world match alpha/aria --styles --config <dir>` with two stdin lines of 40 `a` characters
- **THEN** exactly one line of stderr contains `slow` and `backtrack limit`
- **AND** the first fields of the two lines on stdout are empty
- **AND** the exit status is 0

#### Scenario: Two flags
- **WHEN** the user runs `mu world match alpha/aria --styles --names --config <dir>`
- **THEN** stderr names `--styles` and `--names`
- **AND** the exit status is 2

### Requirement: The form of a printed style
A printed style SHALL be the name of the rule, the place of the text and the fields that the style names. The place SHALL be the start and the end, counted in characters of the line without its color codes, from 0, where the end is one past the last character. A color SHALL show as `fg=red`, an attribute that is on as `bold`, one that is off as `bold=false`, and a reset as `reset`.

#### Scenario: Each kind of field
- **GIVEN** `global.toml` has the rule `me` with `pattern = 'Aria'` and `style = { reset = true, fg = "#e5c07b", bg = 17, bold = true, underline = false }`
- **WHEN** the user runs `mu world match alpha/aria --styles --config <dir>` with the stdin line `Hi Aria`
- **THEN** stdout is the line `me 3-7 reset fg=#e5c07b bg=17 bold underline=false` TAB `Hi Aria`

#### Scenario: Characters and color codes
- **GIVEN** `global.toml` has the rule `me` with `pattern = 'Aria'` and `style = { bold = true }`
- **WHEN** the user runs `mu world match alpha/aria --styles --config <dir>` with the stdin line `é ` ESC `[31mAria` ESC `[0m`
- **THEN** the first field on stdout is `me 2-6 bold`

### Requirement: The field ic of a rule is true or false
The field `ic` of a rule SHALL be `true` or `false`. Another value SHALL be an error that names the file, the name of the rule and the field `ic`. A rule with `ic` and no other action SHALL change no stream and no style.

#### Scenario: A value that is no truth value
- **GIVEN** the game `alpha` has the rule `sep` with `pattern = '^-----'` and `ic = "no"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `sep` and `ic`
- **AND** the exit status is 1

#### Scenario: A rule with ic changes no stream
- **GIVEN** `global.toml` has the rule `sep` with `pattern = '^-----'` and `ic = false`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `-----`
- **THEN** stdout is the line `main` TAB `-----`

### Requirement: A rule with ic takes no until
IF a rule has both `ic` and `until`, THEN the load SHALL give an error that names the file, the name of the rule and the field `ic`.

#### Scenario: An ic on a capture
- **GIVEN** the game `alpha` has the rule `who` with `pattern = '^Player Name'`, `until = 'connected\.$'` and `ic = false`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `rules.who.ic` and `until`
- **AND** the exit status is 1

### Requirement: The first rule with ic that matches decides
A search for the IC lines SHALL check the rules of the world of a line in the order of the check, on the text that a rule sees, cut at `match_kib`. The first rule with `ic` whose `pattern` matches SHALL decide: with `ic = false` the line SHALL NOT be an IC line. A rule with `stop = true` whose `pattern` matches SHALL end this check. `ic = true` SHALL change nothing else that says that a line is not IC.

#### Scenario: A rule that comes after the line
- **GIVEN** `global.toml` sets `ic.login_ms = 0`, the game of `alpha/aria` sent the lines `-----` and `Bob waves.`, and a call of `SearchLines` for `alpha/aria` with `ic` set gives both lines
- **WHEN** the user adds the rule `sep` with `pattern = '^-----$'` and `ic = false` to the game `alpha`, runs `mu config reload`, and a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob waves.` and no other event

#### Scenario: A rule of the character before a rule of the game
- **GIVEN** `global.toml` sets `ic.login_ms = 0`, the game `alpha` has the rule `ooc` with `pattern = '^<OOC>'` and `ic = false`, and the character `alpha/aria` has the rule `dice` with `pattern = '^<OOC> Bob rolls'` and `ic = true`
- **AND** the game of `alpha/aria` sent the lines `<OOC> Bob rolls 7` and `<OOC> Bob says hi`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `<OOC> Bob rolls 7` and no other event

#### Scenario: A stop before a rule with ic
- **GIVEN** `global.toml` sets `ic.login_ms = 0`, the game `alpha` has the rule `ooc` with `pattern = '^<OOC>'` and `ic = false`, and the character `alpha/aria` has the rule `keep` with `pattern = '^<OOC> Bob'` and `stop = true`
- **AND** the game of `alpha/aria` sent the lines `<OOC> Bob says hi` and `<OOC> Cat says hi`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `<OOC> Bob says hi` and no other event

#### Scenario: A true value and the answer to a command
- **GIVEN** the one scene command of `alpha/aria` is `:`, `ic.answer_ms` is 1000 and `ic.login_ms` is 0, and `global.toml` has the rule `keep` with `pattern = '^Bob'` and `ic = true`
- **AND** the player sent `who`, and the game sent the line `Bob  3m  0s` 100 ms after it
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event

#### Scenario: A true value and the text after a login
- **GIVEN** `global.toml` sets `ic.login_ms = 2000` and has the rule `keep` with `pattern = '^You have'` and `ic = true`, and the journal holds for `alpha/aria` a connect and the line `You have no mail.` 100 ms after it
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event

#### Scenario: A true value and an exclude pattern
- **GIVEN** `global.toml` sets `ic.login_ms = 0` and `quote.exclude = ['^<OOC>']`, and has the rule `keep` with `pattern = '^<OOC>'` and `ic = true`
- **AND** the game of `alpha/aria` sent the line `<OOC> hi`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event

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

### Requirement: The field notify is a list of ways
`notify` SHALL be one of the words `notice`, `bell` and `desktop`, or a list with at least one of them. `notice` SHALL mean a notice in the client, `bell` the bell of the terminal, and `desktop` a notification of the desktop. A word that is in the list two times SHALL count one time. Another word, an empty list or a value of another type SHALL be an error that names the file, the rule and `notify`.

#### Scenario: One word
- **GIVEN** `global.toml` has the rule `me` with `pattern = 'Aria'` and `notify = "bell"`
- **WHEN** the user runs `mu world match alpha/aria --notify --config <dir>` with the stdin line `Hi Aria`
- **THEN** stdout is the line `bell` TAB `Hi Aria`
- **AND** the exit status is 0

#### Scenario: A list with a word two times
- **GIVEN** `global.toml` has the rule `me` with `pattern = 'Aria'` and `notify = ["desktop", "notice", "desktop"]`
- **WHEN** the user runs `mu world match alpha/aria --notify --config <dir>` with the stdin line `Hi Aria`
- **THEN** stdout is the line `notice,desktop` TAB `Hi Aria`

#### Scenario: An unknown word
- **GIVEN** the game `alpha` has the rule `me` with `pattern = "x"` and `notify = ["bell", "sound"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `rules.me.notify` and `sound`
- **AND** the exit status is 1

#### Scenario: An empty list of ways
- **GIVEN** the game `alpha` has the rule `me` with `pattern = "x"` and `notify = []`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `rules.me.notify`
- **AND** the exit status is 1

#### Scenario: A value that is no word
- **GIVEN** the game `alpha` has the rule `me` with `pattern = "x"` and `notify = true`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `rules.me.notify`
- **AND** the exit status is 1

### Requirement: A line has the ways of each rule that applies
A line SHALL have the ways of `notify` of each rule that applies to it. The rules SHALL run in the order of the check, so a rule after a rule with `stop = true` that applies SHALL add no way. `notify` SHALL change no stream of the line.

#### Scenario: Two rules with ways
- **GIVEN** `global.toml` has the rule `me` with `pattern = 'Aria'` and `notify = "desktop"`, and then the rule `hi` with `pattern = '^Hi'` and `notify = ["desktop", "notice"]`
- **WHEN** the user runs `mu world match alpha/aria --notify --config <dir>` with the stdin line `Hi Aria`
- **THEN** stdout is the line `notice,desktop` TAB `Hi Aria`

#### Scenario: A rule after a stop
- **GIVEN** `global.toml` has the rule `bob` with `pattern = '^Bob'`, `notify = "notice"` and `stop = true`, and then the rule `me` with `pattern = 'Aria'` and `notify = "bell"`
- **WHEN** the user runs `mu world match alpha/aria --notify --config <dir>` with the stdin lines `Bob waves to Aria.` and `Hi Aria`
- **THEN** stdout is the lines `notice` TAB `Bob waves to Aria.` and `bell` TAB `Hi Aria`

#### Scenario: A rule with only notify changes no stream
- **GIVEN** `global.toml` has the rule `me` with `pattern = 'Aria'` and `notify = "bell"`, and no other rule matches the line
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `Hi Aria`
- **THEN** stdout is the line `main` TAB `Hi Aria`

### Requirement: A capture has ways only on its first line
In a rule with `until`, the line that matches `pattern` SHALL have the ways of `notify`. A later line of the capture SHALL have no way from this rule. The line that ends the capture SHALL have none either.

#### Scenario: A list of three lines
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^Player Name'`, `until = '^End'` and `notify = "bell"`
- **WHEN** the user runs `mu world match alpha/aria --notify --config <dir>` with the stdin lines `Player Name`, `Aria` and `End`
- **THEN** stdout is the lines `bell` TAB `Player Name`, TAB `Aria` and TAB `End`

### Requirement: `mu world match --notify` shows the ways of each line
WHERE the user gives `--notify`, `mu world match` SHALL print for each line the ways in place of the streams, then a tab, then the line. The ways SHALL be in the order `notice`, `bell`, `desktop`, with a comma between two of them. A line with no way SHALL have an empty first field. The verb SHALL print each script error on stderr and still exit 0. `--notify` SHALL conflict with `--styles`, `--names` and `--pages`.

#### Scenario: A line with ways and a line with none
- **GIVEN** `global.toml` has the rule `me` with `pattern = 'Aria'` and `notify = ["desktop", "bell", "notice"]`
- **WHEN** the user runs `mu world match alpha/aria --notify --config <dir>` with the stdin lines `Hi Aria` and `Hi Bob`
- **THEN** stdout is the lines `notice,bell,desktop` TAB `Hi Aria` and TAB `Hi Bob`
- **AND** the exit status is 0

#### Scenario: A pattern of notify that backtracks too much
- **GIVEN** `global.toml` has the rule `slow` with `pattern = '^(a|aa)+\1b'` and `notify = "bell"`
- **WHEN** the user runs `mu world match alpha/aria --notify --config <dir>` with one stdin line of 40 `a` characters
- **THEN** one line of stderr contains `slow` and `backtrack limit`
- **AND** the first field of the line on stdout is empty
- **AND** the exit status is 0

#### Scenario: Notify with another flag
- **WHEN** the user runs `mu world match alpha/aria --notify` three times, with `--styles`, with `--names` and with `--pages`
- **THEN** each stderr names `--notify` and the other flag
- **AND** each exit status is 2
