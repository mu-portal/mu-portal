# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
