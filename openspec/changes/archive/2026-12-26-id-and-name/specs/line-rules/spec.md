## RENAMED Requirements

- FROM: `### Requirement: A stream name is an id`
- TO: `### Requirement: A stream name follows the rule of a block name`

- FROM: `### Requirement: An id with a dot needs quotes`
- TO: `### Requirement: A name with a dot needs quotes`

## MODIFIED Requirements

### Requirement: A rule is a match part and actions
A rule SHALL be a table `rules.<name>` of a layer, and the name of the table SHALL be the name of the rule. It SHALL have a match part, with `pattern`, `until` and `lines`, and actions. The actions SHALL be `stream` and `stop`. A rule with no action SHALL do nothing, and the server SHALL check none of its fields, except a table with an action. A rule with an action SHALL hold `pattern`. Another field in a rule with an action SHALL be an error that names the file, the name and the field.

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
