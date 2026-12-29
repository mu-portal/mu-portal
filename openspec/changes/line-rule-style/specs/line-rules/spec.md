# Spec Delta

## MODIFIED Requirements

### Requirement: A rule is a match part and actions
A rule SHALL be a table `rules.<name>` of a layer, and the name of the table SHALL be the name of the rule. It SHALL have a match part, with `pattern`, `until` and `lines`, and actions. The actions SHALL be `stream`, `stop` and `style`. A rule with no action SHALL do nothing, and the server SHALL check none of its fields, except a table with an action. A rule with an action SHALL hold `pattern`. Another field in a rule with an action SHALL be an error that names the file, the name and the field.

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

## ADDED Requirements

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
