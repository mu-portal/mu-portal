# Spec Delta

## MODIFIED Requirements

### Requirement: A rule is a match part and actions
A rule SHALL be a table `rules.<id>` of a layer, and the name of the table SHALL be its id. It SHALL have a match part, with `pattern`, `until` and `lines`, and actions. The actions SHALL be `stream` and `stop`. A rule with no action SHALL do nothing, and the server SHALL check none of its fields, except a table with an action. A rule with an action SHALL hold `pattern`. Another field in a rule with an action SHALL be an error that names the file, the id and the field.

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

### Requirement: The fields of a rule are checked at the load
In a rule with an action, `pattern` and `until` SHALL be strings that compile as regular expressions. `lines` SHALL be an integer from 1 to 1000, in a rule that has `until`. `stream` SHALL be a string or a list of 1 to 8 strings. The server SHALL turn each entry of `stream` with no `$` to lower case. Then each such entry SHALL be a valid stream name other than `notices` and `sent`, because only the client writes those streams. Each error SHALL name the file, the id and the field.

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

### Requirement: A bad name is reported once
A name from a capture is bad if it is not valid, or if it is `notices` or `sent`, because only the client writes those streams. If a name from a capture is bad, the server SHALL record a script error event that names the rule and the name. It SHALL record no other bad-name event for that rule until the world connects again.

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

### Requirement: Each rule that matches applies
The server SHALL run the rules of a world that have an action on each line from the game. The rules SHALL run after the hooks, in the order of the check. Each rule whose `pattern` matches SHALL apply its actions. The line SHALL have the streams of all of these rules, in the order of the check, with each name once. A line that gets no stream SHALL have the one stream `main`.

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

### Requirement: A rule with stop ends the check
WHEN a rule with `stop = true` applies to a line, the server SHALL run no later rule on that line. The line SHALL keep the streams of the rules before it. The default of `stop` SHALL be `false`. A rule with `stop` and no `stream` SHALL add no stream. A match whose names are all bad SHALL still end the check. A rule that does not match SHALL NOT end it. A `stop` that is not a boolean SHALL be an error that names the file, the id and the field.

#### Scenario: A stop of a character rule
- **GIVEN** the character `alpha/aria` has the rule `bob` with `pattern = '^Bob pages: '`, `stream = "bob"` and `stop = true`, and `global.toml` has the rule `page` with `pattern = ' pages: '` and `stream = "pages"`
- **AND** `global.toml` sets `disable.rules = ["mux-page"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `Bob pages: hi` and `Ann pages: hi`
- **THEN** the first fields of the two lines on stdout are `bob` and `pages`

#### Scenario: The rules before a stop
- **GIVEN** `global.toml` has the rules `a`, `b` and `c` in that order, each with `pattern = 'hi'` and its own id as the stream, and `b` has `stop = true`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `a,b` TAB `hi`

#### Scenario: A stop with no stream
- **GIVEN** the character `alpha/aria` has the rule `keep` with `pattern = '^\[Public\]'` and `stop = true`, and `global.toml` has the rule `chan` with `pattern = '^\['` and `stream = "chat"`
- **AND** `global.toml` sets `disable.rules = ["mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `[Public] hi` and `[Help] yo`
- **THEN** the first fields of the two lines on stdout are `main` and `chat`

#### Scenario: A stop of false
- **GIVEN** `global.toml` has the rules `a` and `b` in that order, each with `pattern = 'hi'` and its own id as the stream, and `a` has `stop = false`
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

### Requirement: A stream name is an id
A stream name SHALL be lower case. Before mu checks a name, it SHALL turn each upper-case letter to lower case. A stream name SHALL be 1 to 64 characters from `a` to `z`, `0` to `9`, `-` and `_`. It SHALL start with a letter, and SHALL NOT be a word of the layout sentences. These are the rules of a block id, so a stream name can also be the id of an `output`.

#### Scenario: A name that is a word of the sentences
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and `stream = "showing"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `showing`
- **AND** the exit status is 1

#### Scenario: The length of a name
- **GIVEN** `global.toml` has the rule `long` with `pattern = '^(\w+)$'` and `stream = "$1"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with a line of 64 letters `a` and a line of 65 letters `b`
- **THEN** the first fields of the two lines on stdout are the 64 letters `a` and `main`

### Requirement: `mu world match` shows the streams of each line
`mu world match <world> --config <dir>` SHALL read lines from stdin. It SHALL match each one as a line from the game of that world, with one capture state for the whole input. For each line it SHALL print the streams with a comma between them, then a tab, then the line. It SHALL print each script error on stderr and still exit 0. An unknown world or a bad configuration SHALL be an error with the exit status 1.

#### Scenario: An unknown world
- **WHEN** the user runs `mu world match nowhere/nobody --config <dir>` with an empty stdin
- **THEN** stderr names `nowhere/nobody`
- **AND** the exit status is 1

#### Scenario: No rules
- **GIVEN** the configuration has no rule with an action
- **AND** `global.toml` sets `disable.rules = ["mux-page", "mux-channel"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `main` TAB `hi`
- **AND** the exit status is 0

#### Scenario: A bad name on stderr
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[([^\]]+)\] '` and `stream = "chan-$1"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Role.Play] hi`
- **THEN** stderr holds one line that contains `chan` and `chan-role.play`
- **AND** the exit status is 0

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
