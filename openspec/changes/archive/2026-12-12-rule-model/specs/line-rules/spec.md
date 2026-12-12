# Spec Delta

## REMOVED Requirements

### Requirement: The first rule that matches applies
**Reason**: One rule took the line away from each other rule. The requirements "Each rule that matches applies" and "The rules run from the character to the built-in type" replace it.
**Migration**: Give a rule `stop = true` if no later rule must see its lines.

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

### Requirement: A stream name comes from a template
The server SHALL expand `$1`, `$name`, `${name}` and `$$` in each entry of `stream` with the captures of the match. A group that did not take part in the match SHALL give an empty text. The server SHALL turn each result to lower case, and SHALL drop a name that is twice in the list. A bad name SHALL add no stream. The other names of the rule and the streams of the other rules SHALL stay.

#### Scenario: One stream for each channel
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[([\w-]+)\] '` and `stream = "chan-$1"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `[Public] hi` and `[RP-Help] yo`
- **THEN** stdout is the lines `chan-public` TAB `[Public] hi` and `chan-rp-help` TAB `[RP-Help] yo`

#### Scenario: A name from a capture that is not valid
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[([^\]]+)\] '` and `stream = "chan-$1"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Role Play] hi`
- **THEN** stdout is the line `main` TAB `[Role Play] hi`

#### Scenario: A line in two streams
- **GIVEN** `global.toml` has the rule `page` with `pattern = 'pages: '` and `stream = ["pages", "main"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `Bob pages: hi`
- **THEN** stdout is the line `pages,main` TAB `Bob pages: hi`

#### Scenario: A bad name beside a good name of the rule
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[([^\]]+)\] '` and `stream = ["chan-$1", "chat"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Role Play] hi`
- **THEN** stdout is the line `chat` TAB `[Role Play] hi`
- **AND** stderr names `chan` and `chan-role play`

#### Scenario: A bad name beside the stream of another rule
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[([^\]]+)\] '` and `stream = "chan-$1"`, and then the rule `bob` with `pattern = 'Bob'` and `stream = "bob"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Role Play] Bob waves`
- **THEN** stdout is the line `bob` TAB `[Role Play] Bob waves`
- **AND** stderr names `chan` and `chan-role play`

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
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `Player Name`, `[Public] hi`, `End` and `[Public] yo`
- **THEN** the first fields of the four lines on stdout are `who`, `who,chat`, `who` and `chat`

#### Scenario: A bad name starts no capture
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^WHO (.+)$'`, `until = '^End'` and `stream = "who-$1"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `WHO a b` and `Aria`
- **THEN** the first fields of the two lines on stdout are `main` and `main`

#### Scenario: A bad name beside a good name starts a capture
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^WHO (.+)$'`, `until = '^End'` and `stream = ["who-$1", "who"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `WHO a b`, `Aria`, `End` and `x`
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
- **AND** the match of `chan` on the line `[Role Play] hi` takes more than 250 ms
- **WHEN** the rules of one world match the line `[Role Play] hi`
- **THEN** the stream of the line is `main`
- **AND** the line gives two errors: one whose text contains `250 ms`, and one whose text contains `chan-role play`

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

## ADDED Requirements

### Requirement: An id with a dot needs quotes
TOML reads `[rules.a.b]` as a table `b` inside the rule `a`. If a rule with no action holds a table with an action, at any depth, that table SHALL be an error. The error SHALL name the file, the id of the rule and the table.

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
The server SHALL run the rules of a world that have an action on each line from the game. The rules SHALL run after the hooks, in the order of the check. Each rule whose `pattern` matches SHALL apply its actions. The line SHALL have the streams of all of these rules, in the order of the check, with each name once. A line that gets no stream SHALL have the one stream `main`.

#### Scenario: Two rules match
- **GIVEN** `global.toml` has the rule `pub` with `pattern = '^\[Public\]'` and `stream = "public"`, and then the rule `chan` with `pattern = '^\['` and `stream = "chat"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `[Public] hi` and `[Help] yo`
- **THEN** stdout is the lines `public,chat` TAB `[Public] hi` and `chat` TAB `[Help] yo`

#### Scenario: A character rule and a global rule
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\['` and `stream = "chat"`, and the character `alpha/aria` has the rule `pub` with `pattern = '^\[Public\]'` and `stream = "public"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Public] hi`
- **THEN** stdout is the line `public,chat` TAB `[Public] hi`

#### Scenario: No match
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\['` and `stream = "chat"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `Bob says, "hi"`
- **THEN** stdout is the line `main` TAB `Bob says, "hi"`

#### Scenario: A rule that names main
- **GIVEN** `global.toml` has the rule `mine` with `pattern = '^\[Public\] Aria'` and `stream = "main"`, and then the rule `chan` with `pattern = '^\['` and `stream = "chat"`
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
- **GIVEN** `global.toml` has the rules `zed`, `bob` and `mid` in that order, each with `pattern = 'hi'` and its own id as the stream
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
WHEN a rule with `stop = true` applies to a line, the server SHALL run no later rule on that line. The line SHALL keep the streams of the rules before it. The default of `stop` SHALL be `false`. A rule with `stop` and no `stream` SHALL add no stream. A match whose names are all bad SHALL still end the check. A rule that does not match SHALL NOT end it. A `stop` that is not a boolean SHALL be an error that names the file, the id and the field.

#### Scenario: A stop of a character rule
- **GIVEN** the character `alpha/aria` has the rule `bob` with `pattern = '^Bob pages: '`, `stream = "bob"` and `stop = true`, and `global.toml` has the rule `page` with `pattern = ' pages: '` and `stream = "pages"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `Bob pages: hi` and `Ann pages: hi`
- **THEN** the first fields of the two lines on stdout are `bob` and `pages`

#### Scenario: The rules before a stop
- **GIVEN** `global.toml` has the rules `a`, `b` and `c` in that order, each with `pattern = 'hi'` and its own id as the stream, and `b` has `stop = true`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `a,b` TAB `hi`

#### Scenario: A stop with no stream
- **GIVEN** the character `alpha/aria` has the rule `keep` with `pattern = '^\[Public\]'` and `stop = true`, and `global.toml` has the rule `chan` with `pattern = '^\['` and `stream = "chat"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `[Public] hi` and `[Help] yo`
- **THEN** the first fields of the two lines on stdout are `main` and `chat`

#### Scenario: A stop of false
- **GIVEN** `global.toml` has the rules `a` and `b` in that order, each with `pattern = 'hi'` and its own id as the stream, and `a` has `stop = false`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `a,b` TAB `hi`

#### Scenario: A stop after a bad name
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[([^\]]+)\] '`, `stream = "chan-$1"` and `stop = true`, and then the rule `all` with `pattern = 'hi'` and `stream = "rest"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Role Play] hi`
- **THEN** stdout is the line `main` TAB `[Role Play] hi`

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
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `WHO`, `[Public] hi`, `End` and `[Public] yo`
- **THEN** the first fields of the four lines on stdout are `who`, `who`, `who` and `chat`

#### Scenario: A capture with stop and no stream
- **GIVEN** `global.toml` has the rule `hush` with `pattern = '^WHO'`, `until = '^End'` and `stop = true`, and then the rule `chan` with `pattern = '^\['` and `stream = "chat"`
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
