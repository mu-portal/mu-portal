# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: A rule is a match part and actions
A rule SHALL be a table `rules.<name>` of a layer, and the name of the table SHALL be the name of the rule. It SHALL have a match part, with `pattern`, `until` and `lines`, and the actions `stream`, `stop`, `style` and `ic`. A rule with no action SHALL do nothing, and the server SHALL check none of its fields, except a table with an action. A rule with an action SHALL hold `pattern`. Another field in a rule with an action SHALL be an error that names the file, the name and the field.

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
