# Spec Delta

## REMOVED Requirements

### Requirement: Rules and scripts have unique ids
**Reason**: Rules and scripts each have their own ids. The requirement "Rules and scripts have separate ids" replaces it.
**Migration**: None. A configuration with unique ids stays valid.

## MODIFIED Requirements

### Requirement: Rules and scripts accumulate
The rules and the scripts of the layers SHALL accumulate in the merge order. The id of a script SHALL be the name of its file without `.lua`. Of two rules with one id, the rule whose layer is first in the order of the check SHALL replace the other. A script with the id of an inherited script SHALL replace that script in its place.

#### Scenario: Entries from each layer
- **GIVEN** `global.toml` has the rule `hl-page`, the game `alpha` has the rule `hl-ooc`, and the character has the rule `hl-aria`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the rules `hl-aria`, `hl-ooc` and `hl-page`, in that order

#### Scenario: A layer disables an inherited rule
- **GIVEN** `global.toml` has the rules `hl-page` and `hl-ooc`, and the character sets `disable.rules = ["hl-ooc"]`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists only the rule `hl-page`

#### Scenario: A layer replaces an inherited rule
- **GIVEN** `global.toml` has the rule `hl-page` with `pattern = "pages"` and the rule `hl-ooc`, and the game has the rule `hl-page` with `pattern = "pages you"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists `hl-page`, then `hl-ooc`
- **AND** the table of `hl-page` has the line `pattern = "pages you"`, and stdout does not have the line `pattern = "pages"`

#### Scenario: An entry with no id
- **GIVEN** the game `alpha` sets `pattern = "x"` in the table `[rules]` itself, so no table names the rule
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `rules.pattern`
- **AND** the exit status is 1

#### Scenario: A disable with no target
- **GIVEN** the character sets `disable.rules = ["nosuch"]` or `disable.scripts = ["nosuch"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml` and `nosuch`
- **AND** the exit status is 1

#### Scenario: A layer disables an inherited script
- **GIVEN** `scripts/global/a.lua` adds `!` to each line of input, and the character sets `disable.scripts = ["a"]`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `hi`

#### Scenario: A layer replaces an inherited script
- **GIVEN** `scripts/global/a.lua` adds `!` to each line of input, and `scripts/games/alpha/a.lua` adds `?`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `hi?`

#### Scenario: A rule of global.toml with the id of a built-in rule
- **GIVEN** a test gives the resolver the built-in type `tinymux` with the rule `page`
- **AND** the game `alpha` extends `tinymux`, and `global.toml` has the rule `page`
- **WHEN** the test resolves the world `alpha/aria`
- **THEN** the world holds one rule `page`, and its source is `global.toml`

#### Scenario: A game disables a rule that two layers hold
- **GIVEN** a test gives the resolver the built-in type `tinymux` with the rule `page`
- **AND** `global.toml` has the rule `page`, and the game `alpha` extends `tinymux` and sets `disable.rules = ["page"]`
- **WHEN** the test resolves the world `alpha/aria`
- **THEN** the world holds no rule

### Requirement: The tables and arrays of a layer
The tables of a layer SHALL be `login`, `keepalive`, `anti_idle`, `reconnect`, `tls`, `names`, `rules` and `disable`. `login` holds `template`, `name` and `secret`. `keepalive` holds `mode` and `seconds`. `anti_idle` holds `mode`, `command` and `seconds`. `reconnect` holds `mode`, `initial`, `max` and `attempts`. `tls` holds `enabled` and `pin`. `names` holds `commands` and `patterns`. An unknown field or a wrong type SHALL be an error that names the file and the field.

#### Scenario: An unknown mode
- **GIVEN** the game `alpha` sets `keepalive.mode = "often"`, `keepalive.mode = "interval"`, `anti_idle.mode = "always"` or `reconnect.mode = "always"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and the field
- **AND** the exit status is 1

#### Scenario: A keepalive command
- **GIVEN** the game `alpha` sets `keepalive.command = "IDLE"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `keepalive.command`
- **AND** the exit status is 1

#### Scenario: A pin from the game and TLS from the global layer
- **GIVEN** `global.toml` sets `tls.enabled = true`, and the game `alpha` sets `tls.pin`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** the line of `enabled` under `tls` names `global.toml`, and the line of `pin` names `games/alpha.toml`

#### Scenario: A scripts array in a layer file
- **GIVEN** the game `alpha` holds the array `scripts` with one entry that has `id = "a"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `scripts`
- **AND** the exit status is 1

#### Scenario: A wrong names table
- **GIVEN** the game `alpha` sets `names.commands = "page"`, `names.patterns = [1]` or `names.words = ["page"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and the field
- **AND** the exit status is 1

#### Scenario: An array of rules
- **GIVEN** the game `alpha` holds the array `rules` with one entry that has `id = "chan"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `rules`
- **AND** the exit status is 1

#### Scenario: A wrong disable table
- **GIVEN** the game `alpha` sets `disable = ["page"]`, `disable.rules = "page"` or `disable.macros = ["page"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and the field
- **AND** the exit status is 1

### Requirement: A built-in type holds scripts
A built-in type SHALL hold scripts, inside the binary. A world SHALL get the scripts of each built-in type of its type chain, as it gets the scripts of a user type. `mu world show` SHALL name the source `built-in <type>` for such a script. A layer SHALL be able to disable or replace such a script by its id.

#### Scenario: A script of a built-in type
- **GIVEN** a test gives the resolver the built-in type `tinymux` with the script `t`, and the game `alpha` extends `tinymux`
- **WHEN** the test resolves the world `alpha/aria`
- **THEN** the world holds the script `t`, and its source is `built-in tinymux`

#### Scenario: A character disables the script of a built-in type
- **GIVEN** a test gives the resolver the built-in type `tinymux` with the script `t`, and the character `aria` sets `disable.scripts = ["t"]`
- **WHEN** the test resolves the world `alpha/aria`
- **THEN** the world holds no script

#### Scenario: The shipped scripts of a built-in type
- **GIVEN** the game `alpha` extends `rhostmush`, and the directory has no `scripts`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the scripts `mux-emit` and `mux-page` with the source `built-in rhostmush`, `mux-whisper` with the source `built-in tinymux`, and no other script

## ADDED Requirements

### Requirement: Rules and scripts have separate ids
The ids of the rules and the ids of the scripts SHALL be two separate sets. A rule and a script with the same id SHALL both run, and neither SHALL replace the other. An id twice in the table `rules` of one file SHALL be an error that names the file and the line.

#### Scenario: A rule and a script with the same id
- **GIVEN** the game `alpha` has the script `greet` that adds `!` to each line of input, and the rule `greet` with `pattern = 'hi'` and `stream = "chat"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` and then `mu world match alpha/aria --config <dir>`, each with the stdin line `hi`
- **THEN** the stdout of the first command is the line `hi!`
- **AND** the stdout of the second command is the line `chat` TAB `hi`

#### Scenario: A rule id twice in one file
- **GIVEN** `games/alpha.toml` has the line `[rules.hl-page]` twice
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and the line number of the second one
- **AND** the exit status is 1

### Requirement: Disable names rules and scripts apart
The table `disable` of a layer SHALL hold the lists `rules` and `scripts`, both optional. Each id in `disable.rules` SHALL remove the inherited rule with that id, and each id in `disable.scripts` the inherited script. An id SHALL NOT remove an entry of the other kind. An id that names no inherited entry of its kind SHALL be an error that names the file, the list and the id.

#### Scenario: A disable of the rule keeps the script
- **GIVEN** `global.toml` has the rule `greet`, `scripts/global/greet.lua` exists, and the character sets `disable.rules = ["greet"]`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the script `greet` and no rule

#### Scenario: An id of the other kind
- **GIVEN** `global.toml` has the rule `page`, no script has that id, and the character sets `disable.scripts = ["page"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml`, `disable.scripts` and `page`
- **AND** the exit status is 1

### Requirement: The global layer disables what a built-in type holds
WHERE the table `disable` of `global.toml` names a rule or a script of a built-in type, each world SHALL get that entry from none of its built-in types. A world whose type chain does not hold the entry SHALL load without it. An entry with that id in `global.toml` or in another layer SHALL still run. An id that no built-in type holds SHALL be an error that names `global.toml`, the list and the id.

#### Scenario: A built-in script off for each world
- **GIVEN** `global.toml` sets `disable.scripts = ["mux-page"]`, and the game `alpha` extends `evennia`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `p Bob=hi`
- **THEN** stdout is the line `p Bob=hi`

#### Scenario: A world without the disabled script
- **GIVEN** `global.toml` sets `disable.scripts = ["mux-page"]`, and the game `alpha` extends a user type that extends no type
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout lists `alpha/aria`
- **AND** the exit status is 0

#### Scenario: A script of the game with the disabled id
- **GIVEN** `global.toml` sets `disable.scripts = ["mux-page"]`, the game `alpha` extends `evennia`, and `scripts/games/alpha/mux-page.lua` adds `!` to each line of input
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `p Bob=hi`
- **THEN** stdout is the line `p Bob=hi!`

#### Scenario: A built-in rule off for each world
- **GIVEN** a test gives the resolver the built-in type `tinymux` with the rule `page`
- **AND** `global.toml` sets `disable.rules = ["page"]`, and the game `alpha` extends `tinymux`
- **WHEN** the test resolves the world `alpha/aria`
- **THEN** the world holds no rule

#### Scenario: A rule of global.toml with the id that it disables
- **GIVEN** a test gives the resolver the built-in type `tinymux` with the rule `page`
- **AND** `global.toml` has the rule `page` and sets `disable.rules = ["page"]`, and the game `alpha` extends `tinymux`
- **WHEN** the test resolves the world `alpha/aria`
- **THEN** the world holds one rule `page`, and its source is `global.toml`

#### Scenario: A game disables the script again
- **GIVEN** `global.toml` sets `disable.scripts = ["mux-page"]`, and the game `alpha` extends `evennia` and sets `disable.scripts = ["mux-page"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `disable.scripts` and `mux-page`
- **AND** the exit status is 1

#### Scenario: An id of the other kind in global.toml
- **GIVEN** `global.toml` sets `disable.rules = ["mux-page"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `global.toml`, `disable.rules` and `mux-page`
- **AND** the exit status is 1

#### Scenario: An id that no built-in type holds
- **GIVEN** `global.toml` sets `disable.scripts = ["mux-pgae"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `global.toml`, `disable.scripts` and `mux-pgae`
- **AND** the exit status is 1

### Requirement: Show lists the rules of a world in the order of the check
`mu world show <id>` SHALL print each rule of the world as its table `rules.<id>`, in the order of the check. The line above each table SHALL be a comment that names its source: the path of its file relative to the configuration directory, or `built-in <type>`.

#### Scenario: The rules of three layers
- **GIVEN** `global.toml` has the rules `zed` and `bob` in that order, the game `alpha` has the rule `ooc`, and the character has the rule `aria`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout parses as TOML, and holds the lines `[rules.aria]`, `[rules.ooc]`, `[rules.zed]` and `[rules.bob]`, in that order
- **AND** the line above `[rules.ooc]` is the comment `# games/alpha.toml`
- **AND** the line above `[rules.zed]` is the comment `# global.toml`
