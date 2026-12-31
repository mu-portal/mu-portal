# Spec Delta

## ADDED Requirements

### Requirement: The table ic sets what counts as an IC line
A layer SHALL take the table `ic` with the fields `commands`, `answer_ms` and `login_ms`. `answer_ms` and `login_ms` SHALL be numbers from 0 to 10000. With no layer that sets them, `answer_ms` SHALL be 1000 and `login_ms` SHALL be 2000. A value that breaks one of these rules, and a field that the table does not have, SHALL be an error that names the file and the field.

#### Scenario: The edges of the times
- **GIVEN** the game `alpha` sets `ic.answer_ms` or `ic.login_ms` to 0, 10000, 10001 or -1
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 0 and 10000
- **AND** for 10001 and -1, stderr names `games/alpha.toml` and the field, and the exit status is 1

#### Scenario: The default times
- **GIVEN** `global.toml` sets `ic.login_ms = 500`, and no layer sets `ic.answer_ms`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `ic`, stdout shows `answer_ms = 1000` with the source `default`, and `login_ms = 500` with the source `global.toml`

#### Scenario: A field that the table ic does not have
- **GIVEN** the game `alpha` sets `ic.window = 5`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `ic.window`, and the exit status is 1

### Requirement: The items of ic.commands
`ic.commands` SHALL be a list of at most 32 texts in each layer. Each text SHALL have 1 to 32 characters, with no space and no control character. A value that breaks one of these rules SHALL be an error that names the file and `ic.commands`.

#### Scenario: The edges of a scene command
- **GIVEN** the game `alpha` sets `ic.commands` to a list of one of these texts: `"`, `scene/emit`, 32 letters `é`, an empty text, 33 letters `é`, `a b`, and `a` with a tab
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for the first three texts
- **AND** for each other text, stderr names `games/alpha.toml` and `ic.commands`, and the exit status is 1

#### Scenario: The edges of the list of a layer
- **GIVEN** the game `alpha` sets `ic.commands` to a list of 0, 32 or 33 good items
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 0 and 32 items
- **AND** for 33 items, stderr names `games/alpha.toml` and `ic.commands`, and the exit status is 1

### Requirement: The scene commands of the layers add up
The scene commands of a world SHALL be the items of `ic.commands` of each of its layers, from the most general layer to the character. An item that an earlier layer has in any case SHALL count one time. `mu world show` SHALL print the joined list as `commands` under `ic`, and its comment SHALL name each layer that gave an item, in the same order. With no item, the list SHALL be empty with the source `default`.

#### Scenario: A game adds a scene command
- **GIVEN** the game `alpha` extends the user type `mine`, which extends no type and sets `ic.commands = [":", "say"]`, and `alpha` sets `ic.commands = ["+spose", "SAY"]`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `ic`, `commands` is exactly `:`, `say` and `+spose`, with the comment `# types/mine.toml, games/alpha.toml`

#### Scenario: An empty list removes nothing
- **GIVEN** the game `alpha` extends the user type `mine`, which extends no type and sets `ic.commands = [":"]`, and the character `alpha/aria` sets `ic.commands = []`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `ic`, `commands` is exactly `:`, with the comment `# types/mine.toml`

#### Scenario: No layer sets a scene command
- **GIVEN** the game `alpha` extends the user type `plain`, which extends no type, and no layer sets `ic.commands`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `ic`, `commands` is an empty list, with the source `default`

### Requirement: The scene commands of the built-in types
Each built-in type SHALL set `ic.commands` to the commands of its server that talk, pose or emit in a room. The type `pennmush` SHALL add its items to the items of `tinymux`, and `rhostmush` SHALL have the items of `tinymux`.

#### Scenario: The scene commands of each type
- **GIVEN** the games `alpha`, `beta`, `gamma`, `delta` and `epsilon` extend `tinymux`, `pennmush`, `rhostmush`, `evennia` and `aresmush`, and set no `ic.commands`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** `ic.commands` of `alpha` is `"`, `:`, `;`, `\`, `say`, `pose`, `emit`, `@emit`, `@nemit`, `@fsay`, `@fpose`, `@femit` and `@oemit`
- **AND** `ic.commands` of `beta` is the list of `alpha`, and then `semipose`, `@nsemit`, `@remit` and `@lemit`
- **AND** `ic.commands` of `gamma` is the list of `alpha`
- **AND** `ic.commands` of `delta` is `"`, `'`, `:`, `say`, `pose`, `emote`, `emit` and `@emit`
- **AND** `ic.commands` of `epsilon` is `"`, `:`, `;`, `\`, `'`, `>`, `say`, `pose`, `emit`, `ooc` and `scene/emit`

### Requirement: A default rule finds each connect notice
The rule `mux-connect` SHALL have `ic = false` and match the whole line of a connect notice of its server, which is a name and then a fixed text. The name SHALL be 1 to 64 characters with no `,`, `:`, `=`, `"`, `“`, `”`, `[` and `]`. The rule SHALL change no stream.

#### Scenario: The connect notices of each server
- **GIVEN** the games `alpha`, `beta`, `gamma`, `delta` and `epsilon` extend `tinymux`, `pennmush`, `rhostmush`, `evennia` and `aresmush`, and `global.toml` sets `ic.login_ms = 0`
- **AND** each game sent its character these lines: `Bob has connected.`, `Bob has reconnected.`, `Bob has disconnected.`, `Bob has partially disconnected.`, `Bob has partially HIDDEN-disconnected.`, `Bob has connected here.`, `Bob has disconnected here.`, `Bob has entered the game.`, `Bob has left the game.`, and `Bob has left the game (idle).`
- **WHEN** a client calls `SearchLines` for each character with an empty query and `ic` set
- **THEN** the reply for `alpha` and for `gamma` leaves out exactly the first four lines
- **AND** the reply for `beta` leaves out exactly the first five lines
- **AND** the reply for `delta` leaves out exactly the last three lines
- **AND** the reply for `epsilon` leaves out exactly `Bob has connected.`, `Bob has disconnected.`, `Bob has connected here.` and `Bob has disconnected here.`

#### Scenario: A pose with the words of a notice
- **GIVEN** the game `alpha` extends `tinymux`, `global.toml` sets `ic.login_ms = 0`, and the game sent `alpha/aria` the lines `Bob has connected. He waves.` and `Bob says, "Cat has connected."`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds both lines

#### Scenario: The edges of the name of a notice
- **GIVEN** the game `alpha` extends `tinymux`, and `global.toml` sets `ic.login_ms = 0`
- **AND** the game sent `alpha/aria` one line ` has connected.` for each of these names before it: `B`, 64 letters `é`, no name, 65 letters `é`, and `B` and then each of `,`, `:`, `=`, `"`, `“`, `”`, `[` and `]`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply leaves out the lines of the first two names, and holds each other line

#### Scenario: A world that keeps the connect notices
- **GIVEN** the game `alpha` extends `tinymux` and sets `disable.rules = ["mux-connect"]`, `global.toml` sets `ic.login_ms = 0`, and the game sent `alpha/aria` the line `Bob has connected.`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob has connected.`

### Requirement: A default rule finds the OOC talk of AresMUSH
The rule `mux-ooc` of the type `aresmush` SHALL have `ic = false` and match a line that starts with `<OOC> `. It SHALL change no stream. No rule of the type SHALL set `ic` for a line that starts with `<FS3> ` or `<FS3Combat> `.

#### Scenario: The marks of a room
- **GIVEN** the game `alpha` extends `aresmush`, `global.toml` sets `ic.login_ms = 0`, and the game sent `alpha/aria` the lines `<OOC> Bob says, "brb"`, `<FS3> Bob rolls Stealth: Success`, `<FS3Combat> Bob attacks Cat` and `Bob waves.`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the last three lines, and not `<OOC> Bob says, "brb"`

## MODIFIED Requirements

### Requirement: Built-in types set only quirks and line rules
The binary SHALL hold the built-in types `tinymux`, `pennmush`, `rhostmush`, `aresmush` and `evennia`. A built-in type SHALL set only line rules and the quirk fields `charset`, `line_break`, `login.template`, `anti_idle.command`, `names.commands`, `names.patterns`, `names.who`, `names.reply`, `names.pages`, `quote`, `quit_pattern` and `ic.commands`. It can hold scripts. A user type SHALL NOT have the name of a built-in type.

#### Scenario: Each built-in type reads as quirks
- **WHEN** a test reads each built-in type with the schema of a built-in type, which refuses every other field
- **THEN** each read succeeds

#### Scenario: A global preference is not hidden by a type
- **GIVEN** `global.toml` sets `columns = 100`, and the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `columns = 100`

#### Scenario: A user type with a built-in name
- **GIVEN** a directory with `types/tinymux.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `types/tinymux.toml` and `tinymux`
- **AND** the exit status is 1

#### Scenario: A built-in type sets no time of the table ic
- **WHEN** a test reads a built-in type file that sets `ic.answer_ms` or `ic.login_ms` with the schema of a built-in type
- **THEN** the read fails

### Requirement: The tables of a layer
The tables of a layer SHALL be `login`, `keepalive`, `anti_idle`, `reconnect`, `tls`, `names`, `quote`, `images`, `ic`, `rules` and `disable`. `login` holds `template`, `name` and `secret`. `keepalive` holds `mode` and `seconds`, and `anti_idle` also `command`. `reconnect` holds `mode`, `initial`, `max`, `attempts`, `secret_factor` and `secret_max`. `tls` holds `enabled` and `pin`.

#### Scenario: A pin from the game and TLS from the global layer
- **GIVEN** `global.toml` sets `tls.enabled = true`, and the game `alpha` sets `tls.pin`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** the line of `enabled` under `tls` names `global.toml`, and the line of `pin` names `games/alpha.toml`

### Requirement: The line rules of the built-in types
Each built-in type SHALL give its worlds the line rules `mux-page`, `mux-channel` and `mux-connect`. The type `aresmush` SHALL also give `mux-ooc`. A type SHALL get a rule that it does not hold from a type that it extends. A layer SHALL be able to disable or replace such a rule by its name. `mu world show` SHALL name the source `built-in <type>` for it. A built-in rule SHALL keep the line in `main`.

#### Scenario: The rules of each type
- **GIVEN** the games `alpha`, `beta`, `gamma`, `delta` and `epsilon` extend `tinymux`, `pennmush`, `rhostmush`, `evennia` and `aresmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** each output lists the rules `mux-page`, `mux-channel` and `mux-connect`, and only the output for `epsilon` lists `mux-ooc`
- **AND** each rule names the built-in type of its game, but `mux-channel` and `mux-connect` of `gamma` name `built-in tinymux`

#### Scenario: A rule off for each world
- **GIVEN** `global.toml` sets `disable.rules = ["mux-page"]`, and the game `alpha` extends `pennmush`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `Bob pages: hi` and `<Public> hi`
- **THEN** the first fields of the two lines on stdout are `main` and `chan-public,main`

#### Scenario: A rule of the user with the id of a default
- **GIVEN** the game `alpha` extends `tinymux` and has the rule `mux-channel` with `pattern = '^\[(\w+)\] '` and `stream = "chan-$1"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Public] hi`
- **THEN** stdout is the line `chan-public` TAB `[Public] hi`

#### Scenario: A rule of the user with stop
- **GIVEN** the game `alpha` extends `tinymux` and has the rule `quiet` with `pattern = '^\[Public\] '`, `stream = "public"` and `stop = true`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Public] hi`
- **THEN** stdout is the line `public` TAB `[Public] hi`

### Requirement: Rules and scripts accumulate
The rules and the scripts of the layers SHALL accumulate in the merge order. The name of a script SHALL be the name of its file without `.lua`. Of two rules with one name, the rule whose layer is first in the order of the check SHALL replace the other. A script with the name of an inherited script SHALL replace that script in its place.

#### Scenario: Entries from each layer
- **GIVEN** `global.toml` has the rule `hl-page`, the game `alpha` has the rule `hl-ooc`, and the character has the rule `hl-aria`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the rules `hl-aria`, `hl-ooc` and `hl-page`, in that order

#### Scenario: A layer disables an inherited rule
- **GIVEN** `global.toml` has the rules `hl-page` and `hl-ooc`, and the character sets `disable.rules = ["hl-ooc"]`
- **AND** `global.toml` sets `disable.rules = ["mux-page", "mux-channel", "mux-connect"]`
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

### Requirement: Disable names rules and scripts apart
The table `disable` of a layer SHALL hold the lists `rules` and `scripts`, both optional. Each name in `disable.rules` SHALL remove the inherited rule with that name, and each name in `disable.scripts` the inherited script. A name SHALL NOT remove an entry of the other kind. A name that names no inherited entry of its kind SHALL be an error that names the file, the list and the name.

#### Scenario: A disable of the rule keeps the script
- **GIVEN** `global.toml` has the rule `greet`, `scripts/global/greet.lua` exists, and the character sets `disable.rules = ["greet"]`
- **AND** `global.toml` sets `disable.rules = ["mux-page", "mux-channel", "mux-connect"]`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the script `greet` and no rule

#### Scenario: An id of the other kind
- **GIVEN** `global.toml` has the rule `page`, no script has that name, and the character sets `disable.scripts = ["page"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml`, `disable.scripts` and `page`
- **AND** the exit status is 1
