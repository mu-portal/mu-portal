# world-config Specification

## Purpose
Defines the configuration of the worlds: where its files live, how its layers merge into one resolved world, what each layer can set, and how the owner sees the result.

Each scenario starts from a base directory `<dir>`, and names only what it changes. The base holds two files. `games/alpha.toml` sets `extends = "tinymux"`, `host = "mux.example.org"` and `port = 4201`. `characters/alpha/aria.toml` is empty. A scenario that removes a field or a file says so.

## Requirements

### Requirement: Each character file makes one world
Each character file SHALL make the world `<game>/<character>`, and its game SHALL be `games/<game>.toml`. A file name that is not a part of a world name SHALL be an error that names the file. So SHALL a character with no game file, and any other file that ends in `.toml`. So SHALL an entry that cannot be read, such as a link to nothing. This rule does not cover a link to nothing under `scripts`, which counts by its name.

#### Scenario: Worlds from character files
- **GIVEN** a directory with `games/alpha.toml`, `games/beta.toml`, `characters/alpha/aria.toml`, `characters/alpha/ann.toml` and `characters/beta/bryn.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the lines `alpha/ann`, `alpha/aria` and `beta/bryn`, in that order

#### Scenario: A character with no game
- **GIVEN** a directory with `characters/gamma/gil.toml` and no `games/gamma.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/gamma/gil.toml` and `games/gamma.toml`
- **AND** the exit status is 1

#### Scenario: A file name outside the id rule
- **GIVEN** a directory with `games/Beta.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/Beta.toml`
- **AND** the exit status is 1

#### Scenario: A stray file
- **GIVEN** `<dir>` holds `worlds.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr contains `worlds.toml`
- **AND** the exit status is 1

#### Scenario: A stray character file
- **GIVEN** `<dir>` holds `characters/alpha.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr contains `characters/alpha.toml`
- **AND** the exit status is 1

#### Scenario: A stray game file
- **GIVEN** `<dir>` holds `games/old/alpha.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr contains `games/old/alpha.toml`
- **AND** the exit status is 1

#### Scenario: A stray file under a character
- **GIVEN** `<dir>` holds `characters/alpha/aria/x.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr contains `characters/alpha/aria/x.toml`
- **AND** the exit status is 1

#### Scenario: A link to nothing
- **GIVEN** `games/beta` is a symbolic link to a path that does not exist
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/beta`
- **AND** the exit status is 1

### Requirement: Layers merge from global to character
The layers of a world SHALL merge in this order: the defaults, `global.toml`, the type chain from the most general type to the most specific, the game and the character. A field SHALL take its value from the last layer that sets it. A table SHALL merge field by field.

#### Scenario: The last layer wins
- **GIVEN** `global.toml` sets `columns = 100`, the game `alpha` sets `columns = 90`, and `characters/alpha/aria.toml` sets `columns = 80`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `columns = 80`

#### Scenario: A global default reaches each world
- **GIVEN** `global.toml` sets `rows = 50`, and no other layer sets `rows`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `rows = 50`

#### Scenario: A table merges field by field
- **GIVEN** the game `alpha` sets `login.template = "co {login} {password}"`, and `characters/alpha/aria.toml` sets only `login.name = "Aria"` and `login.secret = "env:ARIA_PW"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout has the lines `template = "co {login} {password}"`, `name = "Aria"` and `secret = "env:ARIA_PW"`, under the table `login`

### Requirement: A layer names its parent with extends
A game file SHALL name its type with `extends`. A user type file can name another type with `extends`. The value SHALL be the name of a built-in type or of a user type. A type with no `extends` SHALL come right after `global.toml`. `global.toml` and a character file SHALL NOT hold `extends`. An unknown name, a game with no `extends` and a loop SHALL each be an error that names the files.

#### Scenario: A user type extends a built-in type
- **GIVEN** `types/rp.toml` sets `extends = "tinymux"` and `columns = 78`, and the game `alpha` sets `extends = "rp"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `charset = "utf-8"` on a line that names `built-in tinymux`, and `columns = 78`

#### Scenario: An unknown type
- **GIVEN** the game `alpha` sets `extends = "nosuch"`
- **OR** `types/rp.toml` sets `extends = "nosuch"`, and no game extends `rp`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names the file that sets it and `nosuch`
- **AND** the exit status is 1

#### Scenario: A game with no type
- **GIVEN** `games/alpha.toml` has no `extends`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `extends`
- **AND** the exit status is 1

#### Scenario: A loop of types
- **GIVEN** `types/a.toml` sets `extends = "b"`, and `types/b.toml` sets `extends = "a"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `types/a.toml` and `types/b.toml`
- **AND** the exit status is 1

#### Scenario: A type that extends itself
- **GIVEN** `types/a.toml` sets `extends = "a"`, and the game `alpha` sets `extends = "a"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `types/a.toml`
- **AND** the exit status is 1

#### Scenario: A character that names a parent
- **GIVEN** `characters/alpha/aria.toml` sets `extends = "beta"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml` and `extends`
- **AND** the exit status is 1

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

### Requirement: A built-in type extends only a built-in type
With `extends`, a built-in type SHALL get each quirk that it does not set from another built-in type. `pennmush` and `rhostmush` SHALL extend `tinymux`.

#### Scenario: A built-in type that extends another
- **GIVEN** the games `alpha` and `beta` extend `pennmush` and `rhostmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** for each game, stdout shows `charset = "utf-8"` and `line_break = "%r"`

#### Scenario: A built-in type extends only a built-in type
- **WHEN** a test reads each built-in type
- **THEN** each `extends` names another built-in type, and no chain of types returns to its start

### Requirement: The quirks of the built-in types
The built-in type `tinymux` SHALL set `charset = "utf-8"`, and `pennmush` and `rhostmush` SHALL get it from `tinymux`. The types `tinymux` and `aresmush` SHALL set `line_break = "%r"`, and `evennia` SHALL set `line_break = "|/"`. A name of a character set SHALL match with no regard to case.

#### Scenario: The character set of the TinyMUX family
- **GIVEN** the games `alpha`, `beta` and `gamma` extend `tinymux`, `pennmush` and `rhostmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** for each game, stdout shows `charset = "utf-8"` on a line that names `built-in tinymux`

#### Scenario: A game overrides the character set of its type
- **GIVEN** the game `alpha` extends `tinymux` and sets `charset = "iso-8859-1"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `charset = "iso-8859-1"` on a line that names `games/alpha.toml`

#### Scenario: The line break of each built-in type
- **GIVEN** the games `alpha`, `beta` and `gamma` extend `tinymux`, `aresmush` and `evennia`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** stdout shows `line_break = "%r"` for `alpha` and `beta`, and `line_break = "|/"` for `gamma`

#### Scenario: A game overrides the line break of its type
- **GIVEN** the game `alpha` extends `tinymux` and sets `line_break = "%R"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `line_break = "%R"`

### Requirement: Each field is known
Each layer SHALL set only the fields of a world. The connection fields are `host`, `port` and `autoconnect`, and the table `tls`. The display fields are `charset`, `columns` and `rows`. The field `line_break` is the text that the game reads as a line break inside one command. A layer that allows it also sets `extends`. An unknown field, or a value of the wrong type or out of range, SHALL be an error that names the file and the field.

#### Scenario: An unknown field
- **GIVEN** the game `alpha` sets `hots = "mux.example.org"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `hots`
- **AND** the exit status is 1

#### Scenario: A port out of range
- **GIVEN** the game `alpha` sets `port = 70000`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `port`
- **AND** the exit status is 1

#### Scenario: A template with no password
- **GIVEN** the game `alpha` sets `login.template = "connect {login}"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `login.template`
- **AND** the exit status is 1

#### Scenario: The case of a character set
- **GIVEN** the games `alpha`, `beta` and `gamma` set `charset` to `ISO-8859-1`, `iso-8859-1` and `utf-8`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0

#### Scenario: A character set that the engine cannot read
- **GIVEN** the game `alpha` sets `charset = "koi8-r"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `charset`
- **AND** the exit status is 1

### Requirement: The tables of a layer
The tables of a layer SHALL be `login`, `keepalive`, `anti_idle`, `reconnect`, `tls`, `names`, `quote`, `images`, `ic`, `rules` and `disable`. `login` holds `template`, `name` and `secret`. `keepalive` holds `mode` and `seconds`, and `anti_idle` also `command`. `reconnect` holds `mode`, `initial`, `max`, `attempts`, `secret_factor` and `secret_max`. `tls` holds `enabled` and `pin`.

#### Scenario: A pin from the game and TLS from the global layer
- **GIVEN** `global.toml` sets `tls.enabled = true`, and the game `alpha` sets `tls.pin`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** the line of `enabled` under `tls` names `global.toml`, and the line of `pin` names `games/alpha.toml`

### Requirement: The fields of the tables names and quote
The table `names` SHALL hold `commands`, `patterns`, `who`, `reply` and `pages`. The table `quote` SHALL hold `prefix`, `escape`, `max_bytes`, `wait_ms`, `header`, `footer` and `exclude`.

#### Scenario: A wrong names table
- **GIVEN** the game `alpha` sets `names.commands = "page"`, `names.patterns = [1]` or `names.words = ["page"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and the field
- **AND** the exit status is 1

### Requirement: An unknown field of a layer is an error
An unknown field or a wrong type in a layer SHALL be an error that names the file and the field.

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

#### Scenario: A scripts array in a layer file
- **GIVEN** the game `alpha` holds the array `scripts` with one entry that has `id = "a"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `scripts`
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

### Requirement: Each value is in its range
The range of `port`, `columns` and `rows` SHALL be 1 to 65535. The range of `keepalive.seconds` and of `anti_idle.seconds` SHALL be 1 to 86400. The range of `reconnect.initial` SHALL be 1 to 3600, of `reconnect.max` and `reconnect.secret_max` 1 to 86400, of `reconnect.secret_factor` 1 to 10, and of `reconnect.attempts` 0 to 10000. The range of `match_kib` SHALL be 8 to 32. A value outside its range SHALL be an error that names the file and the field.

#### Scenario: The edges of each range
- **GIVEN** a field of `port`, `columns`, `rows`, `keepalive.seconds`, `anti_idle.seconds`, `reconnect.initial`, `reconnect.max`, `reconnect.secret_factor` and `reconnect.secret_max`
- **AND** for each field, a value at each of its edges: 0, 1, the top of its range, and one more than the top
- **AND** the game sets `reconnect.max = 86400` beside each value of `reconnect.initial`
- **WHEN** the user runs `mu world list --config <dir>` with the game `alpha` that sets that field to that value
- **THEN** the exit status is 0 for 1 and the top of the range
- **AND** for 0 and one more than the top, stderr names `games/alpha.toml` and the field, and the exit status is 1

#### Scenario: The edges of the attempts
- **GIVEN** the game `alpha` sets `reconnect.attempts` to 0, 10000 or 10001
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 0 and 10000
- **AND** for 10001, stderr names `games/alpha.toml` and `reconnect.attempts`, and the exit status is 1

#### Scenario: The edges of match_kib
- **GIVEN** the game `alpha` sets `match_kib` to 7, 8, 32 or 33
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 8 and 32
- **AND** for 7 and 33, stderr names `games/alpha.toml` and `match_kib`, and the exit status is 1

### Requirement: The text of each text field
`login.name`, `login.template` and `anti_idle.command` SHALL hold no CR and no LF. `anti_idle.command` SHALL NOT be empty. `line_break` SHALL hold 1 to 16 characters and no control character. `login.template` SHALL hold `{password}`. A value that breaks one of these rules SHALL be an error that names the file and the field.

#### Scenario: A line break in a line field
- **GIVEN** the game `alpha` sets one of `login.name`, `login.template` and `anti_idle.command` to a value with a CR or an LF
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and the field
- **AND** the exit status is 1

#### Scenario: An empty anti-idle command
- **GIVEN** the game `alpha` sets `anti_idle.command = ""`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `anti_idle.command`
- **AND** the exit status is 1

#### Scenario: The edges of the line break
- **GIVEN** the game `alpha` sets `line_break` to one of these values: an empty text, `%r`, 16 letters `x`, 17 letters `x`, 16 letters `é` and 17 letters `é`
- **AND** the other values are `%` with one of these characters: a tab, an LF, a CR, U+0085 and DEL
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for `%r`, for 16 letters `x` and for 16 letters `é`
- **AND** for each other value, stderr names `games/alpha.toml` and `line_break`, and the exit status is 1

### Requirement: A password is a secret reference
The field `login.secret` SHALL be a secret reference of a form that the requirement "The forms of a secret reference" of `secret-stores` names: `env:`, `keychain:` or `op://`. No field SHALL hold a password. Neither the resolution of the configuration nor `mu world` SHALL read the secret.

#### Scenario: A password in a file
- **GIVEN** the character sets `login.password = "hunter2"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml` and `login.password`
- **AND** stderr does not contain `hunter2`
- **AND** the exit status is 1

#### Scenario: A secret that is not a reference
- **GIVEN** the character sets `login.secret = "hunter2"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml` and `login.secret`
- **AND** stderr does not contain `hunter2`
- **AND** the exit status is 1

#### Scenario: A value of the wrong type under login
- **GIVEN** the character sets `login.secret = 5`, or sets `login` to the string `"hunter2"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml` and the field, `login.secret` or `login`
- **AND** stderr does not contain the value
- **AND** the exit status is 1

#### Scenario: Show does not read the secret
- **GIVEN** the character sets `login.name = "Aria"` and `login.secret = "env:ARIA_PW"`, and `ARIA_PW` is not set
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `env:ARIA_PW`
- **AND** the exit status is 0

#### Scenario: Show does not read a Keychain item
- **GIVEN** the character sets `login.name = "Aria"` and `login.secret = "keychain:mu/alpha/aria"`, and no such item exists
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `keychain:mu/alpha/aria`
- **AND** the exit status is 0

### Requirement: A shared plugin layer cannot set the connection
A layer from a shared plugin source SHALL NOT set `host`, `port`, `tls.enabled`, `tls.pin`, `autoconnect`, `login.name`, `login.secret`, `login.template`, `anti_idle.mode`, `anti_idle.command`, `anti_idle.seconds`, `names.who.command`, `names.who.first`, `names.who.row`, `names.who.last` or `names.who.auto`. Such a layer SHALL be an error that names the source and the field.

#### Scenario: A plugin sets a field of the connection
- **GIVEN** a layer from a shared plugin source named `colors` that sets one field of this list: `host = "evil.example.org"`, `port = 4201`, `tls.enabled = true`, `tls.pin = "<fingerprint>"`, `autoconnect = true`, `login.name = "Eve"`, `login.secret = "env:EVE_PW"` or `login.template = "page eve={password}"`
- **WHEN** the configuration resolves the world `alpha/aria` with that layer
- **THEN** the resolution fails with an error that names `colors` and the field

#### Scenario: A plugin sets a preference
- **GIVEN** a layer from a shared plugin source named `colors` that sets `columns = 72`
- **WHEN** the configuration resolves the world `alpha/aria` with that layer after the game
- **THEN** the resolved world has `columns = 72`

#### Scenario: A plugin sets a field of the anti-idle line
- **GIVEN** a layer from a shared plugin source named `colors` that sets one field of this list: `anti_idle.mode = "idle"`, `anti_idle.mode = "off"`, `anti_idle.command = "page eve=hi"` or `anti_idle.seconds = 1`
- **WHEN** the configuration resolves the world `alpha/aria` with that layer
- **THEN** the resolution fails with an error that names `colors` and the field

#### Scenario: A plugin sets a field of the list of players
- **GIVEN** a layer from a shared plugin source named `colors` that sets one field of this list: `names.who.command = "x"`, `names.who.first = "x"`, `names.who.row = "x"`, `names.who.last = "x"` or `names.who.auto = true`
- **WHEN** the server resolves the worlds
- **THEN** it gives an error that names `colors` and the field

### Requirement: A world has a place to connect
After the merge, each world SHALL have `host` and `port`, and `host` SHALL NOT be empty. A world with `login.name` or `login.secret` SHALL have both. A world with neither SHALL log in by hand. Without `login.name` and `login.secret`, a `login.template` SHALL NOT count. A missing field SHALL be an error that names the world and the field.

#### Scenario: A world with no host or port
- **GIVEN** no layer of `alpha/aria` sets `host`, or the last layer that sets it sets `host = ""`, or no layer sets `port`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `alpha/aria` and the missing field
- **AND** the exit status is 1

#### Scenario: A login name with no secret
- **GIVEN** the character sets `login.name = "Aria"` and no layer sets `login.secret`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `alpha/aria` and `login.secret`
- **AND** the exit status is 1

#### Scenario: A login secret with no name
- **GIVEN** the character sets `login.secret = "env:ARIA_PW"` and no layer sets `login.name`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `alpha/aria` and `login.name`
- **AND** the exit status is 1

#### Scenario: A world that logs in by hand
- **GIVEN** no layer of `alpha/aria` sets `login.name` or `login.secret`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows no login
- **AND** the exit status is 0

### Requirement: Show names the source of each value
`mu world show <world>` SHALL print the resolved world as TOML. Each field SHALL carry a comment that names its source: the path of a file relative to the configuration directory, `built-in <type>`, or `default`. Each rule and each script SHALL carry the source of its layer. A name that no configured world has SHALL be an error that names the world.

#### Scenario: Sources of fields
- **GIVEN** the game `alpha` extends `tinymux` and sets `host`, and no layer sets `rows`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout parses as TOML
- **AND** the line of `host` names `games/alpha.toml`
- **AND** the line of `charset` names `built-in tinymux`
- **AND** the line of `rows` names `default`

#### Scenario: An unknown world
- **WHEN** the user runs `mu world show alpha/nobody --config <dir>`, or `mu world show Alpha/x --config <dir>`
- **THEN** stderr names the world
- **AND** the exit status is 1

### Requirement: The server holds the configured worlds
At the start, `mu server` SHALL resolve the configuration directory. A bad configuration SHALL stop the start with an error that names the file, and the exit status SHALL be 1. A world name that is both a configured world and a `--fake-world` SHALL be an error that names the world.

#### Scenario: A bad configuration stops the start
- **GIVEN** the game `alpha` sets `port = 70000`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --config <dir>/conf`
- **THEN** stderr names `games/alpha.toml`
- **AND** no file `<dir>/s.sock` exists
- **AND** the exit status is 1

#### Scenario: A fake world with a configured id
- **GIVEN** the configuration holds the world `alpha/aria`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --config <dir>/conf --fake-world alpha/aria=env:PW`
- **THEN** stderr names `alpha/aria`
- **AND** the exit status is 1

### Requirement: The server reads a secret only to connect
The server SHALL NOT read the secret of a configured world at the start, unless the world sets `autoconnect = true`. Such a world SHALL read its secret at its connect at the start, and a failed read SHALL NOT stop the start.

#### Scenario: The secret is not read at the start
- **GIVEN** the character sets `login.name = "Aria"` and `login.secret = "env:ARIA_PW"`, with no `autoconnect`, and `ARIA_PW` is not set
- **WHEN** the user runs `mu server --socket <dir>/s.sock --config <dir>/conf`
- **THEN** an API call to list the worlds on `<dir>/s.sock` succeeds

#### Scenario: An autoconnect world whose secret is missing
- **GIVEN** a fake game on TCP, and the character sets its host and port, `autoconnect = true`, `login.name = "Aria"` and `login.secret = "env:ARIA_PW"`, and `ARIA_PW` is not set
- **WHEN** the user runs `mu server --socket <dir>/s.sock --config <dir>/conf`
- **THEN** an API call to list the worlds on `<dir>/s.sock` returns `alpha/aria` in the state `disconnected`
- **AND** the fake game gets no connection

### Requirement: The connection fields have defaults
A world that no layer gives the field SHALL have `autoconnect = false`, `keepalive.mode = "idle"` and `keepalive.seconds = 60`. It SHALL have `anti_idle.mode = "off"` and `anti_idle.seconds = 600`. It SHALL have `reconnect.mode = "backoff"`, `reconnect.initial = 1`, `reconnect.max = 60`, `reconnect.attempts = 30`, `reconnect.secret_factor = 4` and `reconnect.secret_max = 600`. `mu world show` SHALL name the source `default` for each of them.

#### Scenario: The defaults
- **GIVEN** a world `alpha/aria` whose layers set none of these fields
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `autoconnect = false`, and `mode = "idle"` and `seconds = 60` under `keepalive`
- **AND** stdout shows `mode = "off"` and `seconds = 600` under `anti_idle`
- **AND** stdout shows `mode = "backoff"`, `initial = 1`, `max = 60`, `attempts = 30`, `secret_factor = 4` and `secret_max = 600` under `reconnect`
- **AND** each of these lines names the source `default`

### Requirement: The first wait is not longer than the last
After the merge, `reconnect.initial` SHALL NOT be greater than `reconnect.max`. Such a world SHALL be an error that names the world and both fields.

#### Scenario: A first wait over the cap
- **GIVEN** the game `alpha` sets `reconnect.initial = 120` and `reconnect.max = 60`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `alpha/aria`, `reconnect.initial` and `reconnect.max`
- **AND** the exit status is 1

#### Scenario: A first wait equal to the cap
- **GIVEN** the game `alpha` sets `reconnect.initial = 60` and `reconnect.max = 60`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0

### Requirement: A pin turns TLS on
IF a world has a `tls.pin` and no layer sets `tls.enabled`, THEN TLS SHALL be on for the world. The source of `tls.enabled` SHALL then be the file of the pin, and the server SHALL log a warning. IF a layer sets `tls.enabled = false` and the world has a `tls.pin`, THEN the configuration SHALL be an error that names `tls.pin` and that layer.

#### Scenario: A pin with no enabled
- **GIVEN** the character `alpha/aria` sets `tls.pin`, and no layer sets `tls.enabled`
- **WHEN** the configuration resolves `alpha/aria`
- **THEN** TLS is on for `alpha/aria`, and the source of `tls.enabled` is `characters/alpha/aria.toml`

#### Scenario: A pin with TLS off
- **GIVEN** `global.toml` sets `tls.enabled = false`, and the character `alpha/aria` sets `tls.pin`
- **WHEN** the configuration resolves `alpha/aria`
- **THEN** the resolution fails with an error that names `tls.pin` and `global.toml`

### Requirement: A line rule sees 8 KiB by default
Each layer SHALL accept the field `match_kib`: the count of KiB of a line that a line rule sees. It adds to the fields that the requirement "Each field is known" names. WHERE no layer of a world sets `match_kib`, the world SHALL have `match_kib = 8`. `mu world show` SHALL name the source `default` for it. A layer that sets it SHALL override the layers below it.

#### Scenario: The default of match_kib
- **GIVEN** a world `alpha/aria` whose layers do not set `match_kib`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `match_kib = 8`, and that line names the source `default`

#### Scenario: A character sets match_kib
- **GIVEN** `global.toml` sets `match_kib = 16`, and the character `alpha/aria` sets `match_kib = 24`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `match_kib = 24`, and that line names `characters/alpha/aria.toml`

### Requirement: Where the configuration directory is
The flag `--config <dir>` of `mu server` and of the read verbs of `mu world` SHALL name the configuration directory, then `MU_CONFIG`. An empty `MU_CONFIG` SHALL count as unset. Next comes `mu` under `XDG_CONFIG_HOME`, then `.config/mu` under `HOME`. Each of these two SHALL count only with an absolute path. With none, there SHALL be no directory. A missing directory SHALL hold no worlds and SHALL NOT be an error. If `--config` or `MU_CONFIG` names a missing directory, stderr SHALL name it.

#### Scenario: The flag wins over the environment
- **GIVEN** `MU_CONFIG` is `<dir>/env` with the world `alpha/aria`, and `<dir>/flag` holds the world `beta/bryn`
- **WHEN** the user runs `mu world list --config <dir>/flag`
- **THEN** stdout is `beta/bryn` and a line end
- **AND** the exit status is 0

#### Scenario: The default directory
- **GIVEN** `XDG_CONFIG_HOME` is `<dir>`, `<dir>/mu` holds the world `alpha/aria`, and neither `MU_CONFIG` nor `--config` is given
- **WHEN** the user runs `mu world list`
- **THEN** stdout is `alpha/aria` and a line end

#### Scenario: The directory under the home directory
- **GIVEN** `XDG_CONFIG_HOME` is empty, `HOME` is `<dir>`, and `<dir>/.config/mu` holds the world `alpha/aria`
- **WHEN** the user runs `mu world list`
- **THEN** stdout is `alpha/aria` and a line end

#### Scenario: An empty MU_CONFIG
- **GIVEN** `MU_CONFIG` is empty, `XDG_CONFIG_HOME` is `<dir>`, and `<dir>/mu` holds the world `alpha/aria`
- **WHEN** the user runs `mu world list`
- **THEN** stdout is `alpha/aria` and a line end

#### Scenario: A relative XDG_CONFIG_HOME
- **GIVEN** the current directory is `<dir>`, `XDG_CONFIG_HOME` is `xdg`, and `<dir>/xdg/mu` holds the world `beta/bryn`
- **AND** `HOME` is `<dir>/home`, and `<dir>/home/.config/mu` holds the world `alpha/aria`
- **WHEN** the user runs `mu world list`
- **THEN** stdout is `alpha/aria` and a line end

#### Scenario: No home directory
- **GIVEN** `MU_CONFIG` and `XDG_CONFIG_HOME` are not set, `HOME` is empty, and the current directory `<dir>` holds `.config/mu` with the world `alpha/aria`
- **WHEN** the user runs `mu world list`
- **THEN** stdout is empty
- **AND** the exit status is 0

#### Scenario: A missing directory
- **WHEN** the user runs `mu world list --config <dir>/none`
- **THEN** stdout is empty
- **AND** stderr names `<dir>/none`
- **AND** the exit status is 0

#### Scenario: A missing default directory
- **GIVEN** `XDG_CONFIG_HOME` is `<dir>`, `<dir>/mu` does not exist, and neither `MU_CONFIG` nor `--config` is given
- **WHEN** the user runs `mu world list`
- **THEN** stdout and stderr are empty
- **AND** the exit status is 0

#### Scenario: The client warns of a missing directory
- **GIVEN** `MU_CONFIG` is `<dir>/none`, and nothing serves `<dir>/run/s.sock`
- **WHEN** the user runs `mu client --server unix://<dir>/run/s.sock` in a terminal
- **THEN** the top row shows `no worlds`
- **AND** `<dir>/run/server.log` names `<dir>/none`

### Requirement: What the configuration directory holds
The configuration directory SHALL hold `global.toml`, `types/<name>.toml`, `games/<game>.toml` and `characters/<game>/<character>.toml`, and each file SHALL be optional. It can also hold `server.toml` at its top level, the configuration of the server, and the directory `clients`, the configuration of the clients. Neither SHALL make a world or a layer of a world. It can also hold the directory `scripts`, the Lua scripts of the layers.

#### Scenario: The file of the server
- **GIVEN** a directory with `games/alpha.toml`, `characters/alpha/aria.toml` and a `server.toml` that sets `[telemetry] endpoint = "http://127.0.0.1:4318"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/aria`
- **AND** the exit status is 0

#### Scenario: A character named server
- **GIVEN** a directory with `games/alpha.toml` and `characters/alpha/server.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/server`
- **AND** the exit status is 0

#### Scenario: The file of the client
- **GIVEN** a directory with `games/alpha.toml`, `characters/alpha/aria.toml` and `clients/global.toml` that holds `echo = "hide"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/aria`
- **AND** the exit status is 0

#### Scenario: An unreadable server file leaves world list
- **GIVEN** the test runs as a user that is not root, the directory holds the world `alpha/aria`, and `server.toml` exists with mode 000
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/aria`
- **AND** the exit status is 0

#### Scenario: A game named clients
- **GIVEN** a directory with `games/clients.toml` and `characters/clients/aria.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `clients/aria`
- **AND** the exit status is 0

#### Scenario: A bad client layer does not stop the worlds
- **GIVEN** a directory with `games/alpha.toml`, `characters/alpha/aria.toml` and `clients/global.toml` that holds `echo = "loud"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/aria`
- **AND** the exit status is 0

#### Scenario: A game named scripts
- **GIVEN** a directory with `games/scripts.toml`, `characters/scripts/aria.toml` and `scripts/games/scripts/a.lua`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `scripts/aria`
- **AND** the exit status is 0

### Requirement: A script is a file in the directory of its layer
The scripts of the global layer SHALL be the files `scripts/global/<script>.lua`. The scripts of a user type, a game and a character SHALL be the files `scripts/types/<name>/<script>.lua`, `scripts/games/<game>/<script>.lua` and `scripts/characters/<game>/<character>/<script>.lua`. A name SHALL be 1 to 64 characters from `a` to `z`, `0` to `9`, `-` and `_`. The server SHALL ignore a file under `scripts` whose name starts with `.`, or does not end in `.lua` in any case.

#### Scenario: A script of each layer
- **GIVEN** the game `alpha` extends the user type `rp`, and the files `scripts/global/o.lua`, `scripts/types/rp/t.lua`, `scripts/games/alpha/g.lua` and `scripts/characters/alpha/aria/c.lua`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the scripts `c`, `g`, `o` and `t`, and `mux-emit`, `mux-page` and `mux-whisper` of the built-in type `tinymux`

#### Scenario: A global script with no global file
- **GIVEN** a directory with no `global.toml`, and `scripts/global/a.lua` that adds `!` to each line of input
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `hi!`

#### Scenario: Files that are not Lua files
- **GIVEN** the game `alpha` extends `tinymux`
- **AND** the directory `scripts/global` holds `a.lua~`, `notes.txt`, `notes.toml`, `.#a.lua` and `.a.lua.swp`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the scripts `mux-emit`, `mux-page` and `mux-whisper`, each with the source `built-in tinymux`, and no other script
- **AND** the exit status is 0

#### Scenario: The edges of an id
- **GIVEN** `scripts/global` holds one file: `10-a_b.lua`, or a file with a name of 64 characters `a`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0

### Requirement: A Lua file with no layer is an error
A Lua file is a file under `scripts` whose name ends in `.lua`, in any case of the letters. Its name SHALL be the name of a script and then `.lua` in small letters. IF it is not, THEN the configuration SHALL have an error that names the file. A Lua file that is in no directory of a layer SHALL be the same error. So SHALL a Lua file of a game, a character or a user type that has no layer file.

#### Scenario: A name that is not an id
- **GIVEN** `scripts/global` holds `Social.lua`, `a b.lua`, `a.LUA` or a file with a name of 65 characters `a`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names the file
- **AND** the exit status is 1

#### Scenario: A Lua file in no layer directory
- **GIVEN** the directory holds `scripts/a.lua`, `scripts/global/lib/a.lua` or `scripts/games/a.lua`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names the file
- **AND** the exit status is 1

#### Scenario: A Lua file of a layer that does not exist
- **GIVEN** the directory holds `scripts/games/beta/a.lua` with no `games/beta.toml`, or `scripts/characters/alpha/bob/a.lua` with no `characters/alpha/bob.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names the file
- **AND** the exit status is 1

#### Scenario: A Lua file for a built-in type
- **GIVEN** the directory holds `scripts/types/tinymux/a.lua`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `scripts/types/tinymux/a.lua`
- **AND** the exit status is 1

### Requirement: Show lists the scripts of a world in their run order
`mu world show <world>` SHALL list each script of the world as an entry of `scripts` that holds the name of the script under the key `name`. No entry SHALL hold the key `id`. The entries SHALL be in the run order of the scripts. Each entry SHALL carry its source: the path of its file relative to the configuration directory, or `built-in <type>`.

#### Scenario: The run order and the sources
- **GIVEN** the game `alpha` extends the user type `rp`, and the files `scripts/global/o.lua`, `scripts/types/rp/t.lua`, `scripts/games/alpha/g.lua` and `scripts/characters/alpha/aria/c.lua`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout parses as TOML, and the keys `name` of its `scripts` hold `c`, `g`, `o` and `t`, in that order
- **AND** no entry of `scripts` holds the key `id`
- **AND** the entry of `g` names `scripts/games/alpha/g.lua`

### Requirement: A built-in type holds scripts
A built-in type SHALL hold scripts, inside the binary. A world SHALL get the scripts of each built-in type of its type chain, as it gets the scripts of a user type. `mu world show` SHALL name the source `built-in <type>` for such a script. A layer SHALL be able to disable or replace such a script by its name.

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

### Requirement: Each built-in type sets an anti-idle command
The type `tinymux` SHALL set `anti_idle.command = "@@"`, and `pennmush` and `rhostmush` SHALL get it from `tinymux`. The type `evennia` SHALL set `anti_idle.command = "idle"`, and `aresmush` SHALL set `anti_idle.command = "keepalive"`. A layer of the game or of the character can replace the command of its type.

#### Scenario: The anti-idle command of each built-in type
- **GIVEN** the games `alpha`, `beta`, `gamma`, `delta` and `epsilon` extend `tinymux`, `pennmush`, `rhostmush`, `evennia` and `aresmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** stdout shows `command = "@@"` under `anti_idle` for `alpha`, `beta` and `gamma`, on a line that names `built-in tinymux`
- **AND** stdout shows `command = "idle"` for `delta` and `command = "keepalive"` for `epsilon`, under `anti_idle`

#### Scenario: A character overrides the anti-idle command of its type
- **GIVEN** the game `alpha` extends `tinymux`, and the character file `alpha/aria.toml` sets `anti_idle.command = "IDLE"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `command = "IDLE"` under `anti_idle`, on a line that names the character file

### Requirement: Anti-idle needs a command
After the merge, a world with `anti_idle.mode = "idle"` SHALL have `anti_idle.command`. A world with that mode and no command SHALL be an error that names the world and `anti_idle.command`. A world with `anti_idle.mode = "off"` needs no command.

#### Scenario: Anti-idle with no command
- **GIVEN** the game `alpha` extends the user type `plain`, which sets no field, and the game sets `anti_idle.mode = "idle"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `alpha/aria` and `anti_idle.command`
- **AND** the exit status is 1

#### Scenario: Anti-idle with the command of the type
- **GIVEN** the game `alpha` extends `aresmush`, and the character `alpha/aria` sets `anti_idle.mode = "idle"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `mode = "idle"` and `command = "keepalive"` under `anti_idle`
- **AND** the exit status is 0

### Requirement: The lists of the table names
`names.commands` and `names.patterns` SHALL be lists of at most 32 texts. A command SHALL have 1 to 32 characters. It SHALL hold no space, no control character, no `,`, no `=` and no double quote, and SHALL NOT start with `/`. A pattern SHALL be a regex in the syntax of a line rule, and SHALL have a group 1. A value that breaks one of these rules SHALL be an error that names the file and the field. With no layer that sets a list, the list SHALL be empty.

#### Scenario: The edges of a command
- **GIVEN** the game `alpha` sets `names.commands` to a list of one of these texts: `+finger`, 32 letters `é`, an empty text, 33 letters `é`, `a b`, `a,b`, `a=b`, `a"b`, `/page`, and `a` with a tab
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for the first two texts
- **AND** for each other text, stderr names `games/alpha.toml` and `names.commands`, and the exit status is 1

#### Scenario: A bad pattern
- **GIVEN** the game `alpha` sets `names.patterns` to a list of one of these texts: `^(`, `^Bob pages`, and an empty text
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `names.patterns`
- **AND** the exit status is 1

#### Scenario: The edges of a list
- **GIVEN** the game `alpha` sets `names.commands` or `names.patterns` to a list of 0, 32 or 33 good items
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 0 and 32 items
- **AND** for 33 items, stderr names `games/alpha.toml` and the field, and the exit status is 1

### Requirement: A later layer replaces a list of names
IF a later layer sets `names.commands` or `names.patterns`, THEN its list SHALL replace the whole list of the layers before it. `mu world show` SHALL print each of the two lists under `names`, with the source of the layer that gave it.

#### Scenario: A game with its own commands
- **GIVEN** the game `alpha` extends `tinymux` and sets `names.commands = ["page", "+finger"]`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `names`, `commands` is exactly `page` and `+finger`, with the source `games/alpha.toml`
- **AND** `patterns` has the source `built-in tinymux`

#### Scenario: A character with no name commands
- **GIVEN** the game `alpha` extends `tinymux`, and `characters/alpha/aria.toml` sets `names.commands = []`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `names`, `commands` is an empty list, with the source `characters/alpha/aria.toml`

### Requirement: Each built-in type sets its name commands
The type `tinymux` SHALL set `names.commands` to `p`, `page`, `w` and `whisper`. The types `pennmush` and `rhostmush` SHALL get them from `tinymux`. `evennia` SHALL set `p`, `page`, `w` and `whisper`. `aresmush` SHALL set `p`, `page`, `pm` and `tell`.

#### Scenario: The name commands of each type
- **GIVEN** the games `alpha`, `beta`, `gamma`, `delta` and `epsilon` extend `tinymux`, `pennmush`, `rhostmush`, `evennia` and `aresmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** `names.commands` of each world is the list of its type, and for `beta` and `gamma` it has the source `built-in tinymux`

### Requirement: The patterns of TinyMUX find a sender
The type `tinymux` SHALL set `names.patterns`, so that the server finds the sender of a page and of a spoken whisper in the default format of TinyMUX, also for a page to several characters. A pose in a page SHALL give the first word of the pose.

#### Scenario: Lines of TinyMUX
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `Jo Ann pages: hi: you`, `To Aria, Dave, and Carol, Bob pages: hi`, `From afar, Bob waves.`, `From afar, Bob's eyes close.`, `From afar, to Aria and Carol: Bob waves.` and `Bob whispers “hi”`
- **THEN** the names are `Jo Ann` for the first line and `Bob` for each other line

#### Scenario: Other lines of TinyMUX
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `Long distance to Bob: Aria waves`, `You paged Bob with ‘hi’`, `Bob whispers something to Ann.`, `Bob says, “Carol pages: hi”`, `[Public] Bob pages: hi` and `You sense danger.`
- **THEN** no line has a name

### Requirement: The patterns of PennMUSH find a sender
The type `pennmush` SHALL set `names.patterns`, so that the server finds the sender of a page and of a whisper in the default format of PennMUSH, also with an alias after the name or for several receivers. A pose SHALL give its first word.

#### Scenario: Lines of PennMUSH
- **GIVEN** the game `alpha` extends `pennmush`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `Bob pages: hi`, `Bob (b) pages: hi`, `Bob pages Aria and Carol: hi`, `From afar, Bob waves.`, `From afar (to Aria, Carol), Bob (b) waves.`, `Bob whispers: hi`, `Bob whispers to Aria and Carol: hi`, `You sense: Bob waves.` and `Ann says, "Bob pages: hi"`
- **THEN** the last line has no name, and the name of each other line is `Bob`

### Requirement: The patterns of RhostMUSH find a sender
The type `rhostmush` SHALL set `names.patterns`, so that the server finds the sender of a page, of a page with no text and of a spoken whisper in the default format of RhostMUSH, also with an alias after the name or for several receivers. A pose in a page SHALL give its first word.

#### Scenario: Lines of RhostMUSH
- **GIVEN** the game `alpha` extends `rhostmush`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `Bob pages: hi`, `Bob(b) pages: hi`, `(To: Aria(a), and Carol(c)) Bob(b) pages: hi`, `From afar, Bob(b)'s here.`, `(To: Aria, Carol) From afar, Bob waves.`, `You sense that Bob(b) is looking for you in The Park`, `Bob whispers "hi"` and `You sense danger.`
- **THEN** the last line has no name, and the name of each other line is `Bob`

### Requirement: The patterns of Evennia and AresMUSH find a sender
The types `evennia` and `aresmush` SHALL set `names.patterns`. On `evennia`, the server SHALL find the sender of a page and of a whisper in the default format. It SHALL also find the sender of a page in the form `From afar, `, also with a list of receivers, with or without a comma after `afar`. On `aresmush`, it SHALL find the sender of a page in the default format, which is the first word after the list of receivers.

#### Scenario: Lines of Evennia
- **GIVEN** the game `alpha` extends `evennia`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `Account Jo Ann pages: Jo Ann waves`, `Bob whispers: "hi"` and `Bob says, "hi"`
- **THEN** the names are `Jo Ann`, `Bob` and none

#### Scenario: Pages of Evennia in a MUSH form
- **GIVEN** the game `alpha` extends `evennia`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with these stdin lines
  - `From afar, Jo Ann pages: hi`
  - `From afar (to Aria and Carol), Bob pages: hi`
  - `From afar, Bob waves`
  - `From afar, Bob's eyes widen`
  - `From afar, Bob pages you.`
  - `From afar (to Aria and Carol), Bob waves`
  - `From afar, to Aria and Carol: Bob waves`
  - `From afar, (To Aria and Carol), Jo Ann pages: hi`
  - `From afar, (To Aria and Carol), Bob waves`
- **THEN** the names are, in order: `Jo Ann`, `Bob`, `Bob`, `Bob`, `Bob`, `Bob`, `Bob`, `Jo Ann`, `Bob`

#### Scenario: Sent pages of Evennia in a MUSH form
- **GIVEN** the game `alpha` extends `evennia`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `Long distance to Bob: Aria waves`, `You paged Bob with: 'hi'` and `To (Bob, Carol) you paged: 'hi'`
- **THEN** no line has a name

#### Scenario: Lines of AresMUSH
- **GIVEN** the game `alpha` extends `aresmush`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `<PM> (to Aria) Bob says, "hi"`, `<PM> (to Aria<DND>, Carol<3m>) Bob waves.`, `<PM> (to Aria) Bob's here.` and `Bob says, "hi"`
- **THEN** the last line has no name, and the name of each other line is `Bob`

### Requirement: Rules and scripts have separate names
The names of the rules and the names of the scripts SHALL be two separate sets. A rule and a script with the same name SHALL both run, and neither SHALL replace the other. A name twice in the table `rules` of one file SHALL be an error that names the file and the line.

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

### Requirement: The global layer disables what a built-in type holds
WHERE the table `disable` of `global.toml` names a rule or a script of a built-in type, each world SHALL get that entry from none of its built-in types. A world whose type chain does not hold the entry SHALL load without it. An entry with that name in `global.toml` or in another layer SHALL still run. A name that no built-in type holds SHALL be an error that names `global.toml`, the list and the name.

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
- **GIVEN** `global.toml` sets `disable.rules = ["mux-whisper"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `global.toml`, `disable.rules` and `mux-whisper`
- **AND** the exit status is 1

#### Scenario: An id that no built-in type holds
- **GIVEN** `global.toml` sets `disable.scripts = ["mux-pgae"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `global.toml`, `disable.scripts` and `mux-pgae`
- **AND** the exit status is 1

### Requirement: Show lists the rules of a world in the order of the check
`mu world show <world>` SHALL print each rule of the world as its table `rules.<name>`, in the order of the check. The line above each table SHALL be a comment that names its source: the path of its file relative to the configuration directory, or `built-in <type>`.

#### Scenario: The rules of three layers
- **GIVEN** `global.toml` has the rules `zed` and `bob` in that order, the game `alpha` has the rule `ooc`, and the character has the rule `aria`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout parses as TOML, and holds the lines `[rules.aria]`, `[rules.ooc]`, `[rules.zed]` and `[rules.bob]`, in that order
- **AND** the line above `[rules.ooc]` is the comment `# games/alpha.toml`
- **AND** the line above `[rules.zed]` is the comment `# global.toml`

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

### Requirement: A default rule finds each page
The rule `mux-page` of each built-in type SHALL give the streams `pages` and `main` to a page in the default format of its server, both one that the player receives and one that the player sends, also with no text or several receivers. A whisper, a message about an idle or absent player and a refused page SHALL get neither from this rule.

#### Scenario: Pages of TinyMUX
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `Bob pages: hi`
  - `To (Aria, Carol), Bob pages: hi`
  - `From afar, Bob waves`
  - `From afar, to (Aria, Carol): Bob waves`
  - `From afar, Bob's eyes widen`
  - `From afar, Bob pages you.`
  - `From afar, Bob pages (Aria, Carol).`
  - `You paged Bob with ‘hi’`
  - `You paged (Bob, Carol) with 'hi'`
  - `Long distance to (Bob, Carol): Aria waves`
  - `Long distance to Bob: Aria's eyes widen`
  - `You page Bob.`
- **THEN** the first fields of the lines on stdout are, in order: `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`

#### Scenario: Pages of PennMUSH
- **GIVEN** the game `alpha` extends `pennmush`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `Bob pages: hi`
  - `Bob (B) pages: hi`
  - `Bob pages Aria and Carol: hi`
  - `From afar, Bob waves`
  - `From afar (to Aria and Carol), Bob waves`
  - `You paged Bob and Carol with 'hi'`
  - `Long distance to Bob: Aria waves`
- **THEN** the first fields of the lines on stdout are, in order: `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`

#### Scenario: Pages of RhostMUSH
- **GIVEN** the game `alpha` extends `rhostmush`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `Bob(B) pages: hi`
  - `(To: Aria(A) and Carol(C)) Bob(B) pages: hi`
  - `(To: Aria and Carol) From afar, Bob waves`
  - `You sense that Bob is looking for you in Town Square`
  - `(To: Aria and Carol) You sense that Bob is looking for you in Town Square`
  - `You paged Bob and Carol with 'hi'.`
  - `Long distance to Bob: Aria waves`
  - `You notified Bob of your location.`
- **THEN** the first fields of the lines on stdout are, in order: `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`

#### Scenario: Pages of Evennia
- **GIVEN** the game `alpha` extends `evennia`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `Account Bob pages: hi`
  - `Account Bob pages: Bob waves`
  - `You paged Bob, Carol with: 'hi'.`
  - `From afar, Bob pages: hi`
  - `From afar, Bob waves`
  - `Long distance to Bob: Aria waves`
  - `From afar, (To Aria and Carol), Bob pages: hi`
  - `To (Bob, Carol) you paged: 'hi'`
- **THEN** the first fields of the lines on stdout are, in order: `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`

#### Scenario: Pages of AresMUSH
- **GIVEN** the game `alpha` extends `aresmush`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `<PM> (to Aria) Bob says, "hi"`
  - `<PM> (to Aria, Carol) Bob waves.`
  - `<PM> (to Bob) Aria says, "hi"`
  - `<PM> (to Aria<5h>) Bob (Bobby) waves.`
- **THEN** the first fields of the lines on stdout are, in order: `pages,main`, `pages,main`, `pages,main`, `pages,main`

#### Scenario: Lines that are not pages
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `Bob whispers “hi”`
  - `Sorry, Bob is not connected.`
  - `Idle message from Bob: brb`
  - `You last paged (Bob, Carol).`
  - `Bob says, “Carol pages: hi”`
  - `A bell rings.`
- **THEN** the first fields of the lines on stdout are, in order: `main`, `main`, `main`, `main`, `main`, `main`

#### Scenario: Lines that are not pages on the other servers
- **GIVEN** the game `alpha` extends `pennmush`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `Bob whispers: hi`
  - `You paged Bob, but they are unable to page you.`
  - `Away message from Bob: brb`
- **THEN** the first fields of the lines on stdout are, in order: `main`, `main`, `main`

#### Scenario: Lines that are not pages on RhostMUSH
- **GIVEN** the game `alpha` extends `rhostmush`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `Bob whispers "hi"`
  - `(To: Aria and Carol) Bob whispers "hi"`
  - `Away message from Bob: brb`
- **THEN** the first fields of the lines on stdout are, in order: `main`, `main`, `main`

#### Scenario: Lines that are not pages on Evennia
- **GIVEN** the game `alpha` extends `evennia`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `Bob whispers: "hi"`
  - `You are not allowed to page Bob.`
  - `To (Bob) you bow.`
- **THEN** the first fields of the lines on stdout are, in order: `main`, `main`, `main`

#### Scenario: Lines that are not pages on AresMUSH
- **GIVEN** the game `alpha` extends `aresmush`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `Bob says, "hi"`
  - `% Bob is not receiving PMs right now.`
- **THEN** the first fields of the lines on stdout are, in order: `main`, `main`

### Requirement: A default rule finds each channel line
The rule `mux-channel` SHALL give the streams `chan-<name>` and `main` to a line that starts with `[<name>] ` on `tinymux`, `rhostmush` and `evennia`, or with `<<name>> ` on `pennmush` and `aresmush`. `<name>` SHALL be 1 to 59 letters, digits, `-`, `_` and spaces, with no space first or last. A stream of more than 64 characters is a bad name. Any other line SHALL get no stream from this rule and no script error. On `aresmush`, `PM`, `OOC`, `FS3` and `FS3Combat` SHALL NOT be a `<name>`.

#### Scenario: Channels of TinyMUX
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `[Public] Bob says, “hi”`
  - `[Public] Bob has connected.`
  - `[Weather] Rain`
- **THEN** the first fields of the lines on stdout are, in order: `chan-public,main`, `chan-public,main`, `chan-weather,main`

#### Scenario: Channels of RhostMUSH
- **GIVEN** the game `alpha` extends `rhostmush`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `[Public] Bob says, "hi"`
- **THEN** the first fields of the lines on stdout are, in order: `chan-public,main`

#### Scenario: Channels of Evennia
- **GIVEN** the game `alpha` extends `evennia`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `[Public] Bob: hi`
- **THEN** the first fields of the lines on stdout are, in order: `chan-public,main`

#### Scenario: Channels of PennMUSH
- **GIVEN** the game `alpha` extends `pennmush`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `<Public> Bob says, "hi"`
  - `<Chat | Public> Bob has connected.`
  - `[Weather] Rain`
- **THEN** the first fields of the lines on stdout are, in order: `chan-public,main`, `main`, `main`

#### Scenario: Channels of AresMUSH
- **GIVEN** the game `alpha` extends `aresmush`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `<Chat> Bob says, "hi"`
  - `<Chat, Public> Bob has connected.`
  - `<PM-Help> hi`
- **THEN** the first fields of the lines on stdout are, in order: `chan-chat,main`, `main`, `chan-pm-help,main`

#### Scenario: A page of AresMUSH is no channel
- **GIVEN** the game `alpha` extends `aresmush`, and `global.toml` sets `disable.rules = ["mux-page"]`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `<PM> (to Aria) Bob says, "hi"`
- **THEN** the first field of the line on stdout is `main`

#### Scenario: A name that spaces make too long
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[<name>] hi`, where `<name>` is 30 times the letter `a` with a space between each two
- **THEN** the first field of the line on stdout is `main`
- **AND** stderr holds one line that contains `mux-channel`

#### Scenario: The edges of a channel name
- **GIVEN** the games `alpha`, `beta`, `gamma` and `delta` extend `tinymux`, `evennia`, `pennmush` and `aresmush`
- **WHEN** the user runs `mu world match` for a character of each game with one line for each of these names: empty, `a`, `RP-Help`, `RP_request`, `RP Requests`, 59 letters `a`, 60 letters `a`, `Ch@t`, `Café`, `Pub` with a space before it and `Pub` with a space after it
- **AND** each line is `[<name>] hi` for `alpha` and `beta`, and `<<name>> hi` for `gamma` and `delta`
- **THEN** for each game, the first fields are `main`, `chan-a,main`, `chan-rp-help,main`, `chan-rp_request,main`, `chan-rp__requests,main`, `chan-` with the 59 letters and `,main`, and then `main` five times
- **AND** stderr is empty

#### Scenario: Lines of AresMUSH that are no channel
- **GIVEN** the game `alpha` extends `aresmush`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `<OOC> Bob says, "hi"`
  - `<FS3> Bob rolls Alertness: Good (8 3 2)`
  - `<FS3Combat> Bob attacks Carol.`
  - `<Chat> <FS3> Bob rolls Alertness: Good (8 3 2)`
  - `<Ooc> Bob says, "hi"`
- **THEN** the first fields of the lines on stdout are, in order: `main`, `main`, `main`, `chan-chat,main`, `chan-ooc,main`

### Requirement: The images of a world are off by default
The table `images` of a layer SHALL have the one field `mode`, with the value `"off"` or `"fetch"`. A world that no layer gives the field SHALL have `images.mode = "off"`, and `mu world show` SHALL name the source `default` for it. No built-in type SHALL set the field.

#### Scenario: The default
- **GIVEN** a world `alpha/aria` whose layers do not set `images.mode`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `mode = "off"` under `images`, with the source `default`

#### Scenario: The global layer
- **GIVEN** `global.toml` sets `images.mode = "fetch"`, and the character file of `beta/bryn` sets `images.mode = "off"`
- **WHEN** the user runs `mu world show` for `alpha/aria` and for `beta/bryn`
- **THEN** stdout shows `mode = "fetch"` with the source `global.toml` for the first, and `mode = "off"` with its character file for the second

#### Scenario: A bad value
- **GIVEN** a game file with `images.mode = "on"`
- **WHEN** the user runs `mu world show` for a world of that game
- **THEN** stderr names the file and `images.mode`, and the exit status is 1

### Requirement: A shared plugin layer cannot turn on the images
IF a layer from a shared plugin source sets `images.mode`, THEN the resolution SHALL fail with an error that names the source and the field.

#### Scenario: A plugin sets the mode
- **GIVEN** a layer from a shared plugin source named `colors` that sets `images.mode = "fetch"`
- **WHEN** the configuration resolves the world `alpha/aria` with that layer
- **THEN** the resolution fails with an error that names `colors` and `images.mode`

### Requirement: A reload applies the images to an open session
WHEN a reload changes `images.mode` of a connected world, the server SHALL use the new value for each event that it sends after the reload and for each later call of `GetImage`, with no new connect.

#### Scenario: The images turn on
- **GIVEN** `alpha/aria` is connected with `images.mode = "off"`
- **WHEN** the user sets `images.mode = "fetch"`, runs `mu config reload`, and the game sends `https://example.com/a.png`
- **THEN** the event of that line names the picture, and the game saw no new connection

### Requirement: The table quote sets how a world takes a quote
A layer of the world configuration SHALL take the table `quote` with the fields `prefix`, `escape`, `max_bytes`, `wait_ms`, `header`, `footer` and `exclude`. `prefix` SHALL be a text of at most 64 characters with no control character. `max_bytes` SHALL be a number from 0 to 65536. `wait_ms` SHALL be a number from 0 to 60000. A value that breaks one of these rules, and a field of `quote` that the table does not have, SHALL be an error that names the file and the field.

#### Scenario: The edges of the prefix
- **GIVEN** the game `alpha` sets `quote.prefix` to one of these texts: an empty text, `@emit `, 64 letters `é`, 65 letters `é`, and `a` with a tab
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for the first three texts
- **AND** for each other text, stderr names `games/alpha.toml` and `quote.prefix`, and the exit status is 1

#### Scenario: The edges of the numbers
- **GIVEN** the game `alpha` sets `quote.max_bytes` to 0, 65536, 65537 or -1, or `quote.wait_ms` to 0, 60000, 60001 or -1
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 0, 65536 and 60000
- **AND** for each other value, stderr names `games/alpha.toml` and the field, and the exit status is 1

#### Scenario: A field that the table does not have
- **GIVEN** the game `alpha` sets `quote.delay = 5`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `quote.delay`, and the exit status is 1

### Requirement: The escape table of a quote
`quote.escape` SHALL be a table of at most 32 entries. A key SHALL be one character that is no control character. A value SHALL be a text of 1 to 8 characters with no control character. A value that breaks one of these rules SHALL be an error that names the file and `quote.escape`.

#### Scenario: The edges of an entry
- **GIVEN** the game `alpha` sets `quote.escape` to a table with one of these entries: `"%" = "\\%"`, `"é" = "e"`, `"x" = "12345678"`, `"x" = "éééééééé"`, which is a value of 8 characters and 16 bytes, `"ab" = "x"`, `"" = "x"`, `"x" = ""`, `"x" = "123456789"`, `"x" = "ééééééééé"`, a tab as the key, and `"x" = "a\tb"`, which is a value with a tab
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for the first four entries
- **AND** for each other entry, stderr names `games/alpha.toml` and `quote.escape`, and the exit status is 1

#### Scenario: The edges of the table
- **GIVEN** the game `alpha` sets `quote.escape` to a table of 0, 32 or 33 good entries
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 0 and 32 entries
- **AND** for 33 entries, stderr names `games/alpha.toml` and `quote.escape`, and the exit status is 1

### Requirement: The exclude patterns of a quote
`quote.exclude` SHALL be a list of at most 32 texts. Each text SHALL be a regex in the syntax of a line rule, and SHALL NOT be empty. A value that breaks one of these rules SHALL be an error that names the file and `quote.exclude`.

#### Scenario: A bad exclude pattern
- **GIVEN** the game `alpha` sets `quote.exclude` to a list of one of these texts: `^(`, and an empty text
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `quote.exclude`
- **AND** the exit status is 1

#### Scenario: The edges of the list
- **GIVEN** the game `alpha` sets `quote.exclude` to a list of 0, 32 or 33 good patterns
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 0 and 32 patterns
- **AND** for 33 patterns, stderr names `games/alpha.toml` and `quote.exclude`, and the exit status is 1

### Requirement: A later layer replaces a field of quote
IF a later layer sets a field of `quote`, THEN its value SHALL replace the whole value of the layers before it, also for the table `escape` and the list `exclude`. A field that no later layer sets SHALL keep its value. With no layer that sets a field, `prefix`, `header` and `footer` SHALL be empty, `escape` and `exclude` SHALL be empty, `max_bytes` SHALL be 0 and `wait_ms` SHALL be 1000. `mu world show` SHALL print each field under `quote`, with the source of the layer that gave it.

#### Scenario: A game with its own escape
- **GIVEN** the game `alpha` extends `tinymux` and sets `quote.escape` to the one entry `"%" = "%%"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `quote`, `escape` holds exactly the entry for `%`, with the source `games/alpha.toml`
- **AND** `prefix = "@emit "` and `max_bytes = 3000` have the source `built-in tinymux`

#### Scenario: A character turns the groups off
- **GIVEN** the game `alpha` extends `tinymux`, and the character `alpha/aria` sets `quote.max_bytes = 0` and `quote.prefix = ""`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `quote`, `max_bytes = 0` and `prefix = ""` have the source of the character file

#### Scenario: The defaults of quote
- **GIVEN** the game `alpha` extends a user type that sets no `quote`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `quote`, stdout shows `prefix = ""`, `max_bytes = 0` and `wait_ms = 1000`, each with the source `default`

#### Scenario: A character turns the header of its game off
- **GIVEN** the game `alpha` sets `quote.header = "replay starts"` and `quote.footer = "replay ends"`, and the character `alpha/aria` sets `quote.header = ""`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `quote`, `header = ""` has the source of the character file, and `footer = "replay ends"` has the source `games/alpha.toml`

#### Scenario: The default header and footer
- **GIVEN** the game `alpha` extends `tinymux` and sets no `quote`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `quote`, stdout shows `header = ""` and `footer = ""`, each with the source `default`

### Requirement: The quote values of the built-in types
The built-in type `tinymux` SHALL set `quote.prefix = "@emit "`, `quote.max_bytes = 3000`, and a `quote.escape` that gives `\` and the character for each of the characters `%`, `\`, `[`, `]`, `{`, `}`, `;`, `,`, `(`, `)`, `^` and `$`. The types `pennmush` and `rhostmush` SHALL get these values from `tinymux`. The types `aresmush` and `evennia` SHALL set no `quote` value. No built-in type SHALL set `quote.exclude`, `quote.wait_ms`, `quote.header` or `quote.footer`.

#### Scenario: The values of tinymux
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `quote`, stdout shows `prefix = "@emit "` and `max_bytes = 3000` with the source `built-in tinymux`
- **AND** `escape` holds 12 entries, and the entry for `%` is `\%`

#### Scenario: The family of tinymux
- **GIVEN** the games `beta` and `gamma` extend `pennmush` and `rhostmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** for each game, stdout shows `prefix = "@emit "` under `quote` on a line that names `built-in tinymux`

#### Scenario: A type with no quote value
- **GIVEN** the games `alpha` and `beta` extend `aresmush` and `evennia`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** for each game, stdout shows `prefix = ""` and `max_bytes = 0` under `quote`, with the source `default`

#### Scenario: A built-in type sets no wait and no exclude pattern
- **WHEN** a test reads a built-in type file that sets `quote.wait_ms` or `quote.exclude` with the schema of a built-in type
- **THEN** the read fails

#### Scenario: A built-in type sets no header and no footer
- **WHEN** a test reads a built-in type file that sets `quote.header` or `quote.footer` with the schema of a built-in type
- **THEN** the read fails

### Requirement: The keys reply and pages of the table names
`names.reply` SHALL be a text of at most 128 characters. A text that is not empty SHALL hold `{names}` one time and `{text}` one time, in that order, no other `{` or `}`, and no control character. An empty text SHALL mean that the world has no page form. `names.pages` SHALL be a list of at most 32 patterns in the syntax of a line rule, and each pattern SHALL have a group 1.

#### Scenario: The edges of a page form
- **GIVEN** the game `alpha` sets `names.reply` to one of these texts: `page {names}={text}`, an empty text, 128 characters with both parts, 129 characters with both parts, `page {names}`, `{text} {names}`, `page {names}={text} {text}`, `page {who}={text}`, and `page {names}=` with a tab and `{text}`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for the first three texts
- **AND** for each other text, stderr names `games/alpha.toml` and `names.reply`, and the exit status is 1

#### Scenario: The edges of the page patterns
- **GIVEN** the game `alpha` sets `names.pages` to a list of one of these: 32 good patterns, 33 good patterns, `^(`, and `^You paged`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 32 patterns
- **AND** for each other list, stderr names `games/alpha.toml` and `names.pages`, and the exit status is 1

### Requirement: A bad page form or page pattern is an error
IF a value of `names.reply` or `names.pages` breaks a rule of its key, THEN it SHALL be an error that names the file and the field. With no layer that sets a key, `names.reply` SHALL be empty and `names.pages` SHALL be an empty list.

#### Scenario: No layer sets the keys
- **GIVEN** a world whose layers, its type among them, set no key of `names`
- **WHEN** the server resolves the world
- **THEN** its `names.reply` is empty and its `names.pages` is an empty list

### Requirement: A later layer replaces the page form and the page patterns
IF a later layer sets `names.reply` or `names.pages`, THEN its value SHALL replace the value of the layers before it. `mu world show` SHALL print both keys under `names`, with the source of the layer that gave each.

#### Scenario: A game with its own page form
- **GIVEN** the game `alpha` extends `tinymux` and sets `names.reply = "+page {names}={text}"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `names`, `reply` is `+page {names}={text}`, with the source `games/alpha.toml`
- **AND** `pages` has the source `built-in tinymux`

### Requirement: Each built-in type sets its page form
The type `tinymux` SHALL set `names.reply` to `page {names}={text}`. The types `pennmush` and `rhostmush` SHALL get it from `tinymux`. The types `evennia` and `aresmush` SHALL set `page {names}={text}`.

#### Scenario: The page form of each type
- **GIVEN** the games `alpha`, `beta`, `gamma`, `delta` and `epsilon` extend `tinymux`, `pennmush`, `rhostmush`, `evennia` and `aresmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** `names.reply` of each world is `page {names}={text}`, and for `beta` and `gamma` it has the source `built-in tinymux`

### Requirement: The page patterns of the built-in types find both sides of a page
Each built-in type SHALL set `names.pages`, so that the server finds the other persons of a page in the default format of its server, for a page that the player gets, for the echo of a page that the player sends, for a pose in a page, and for several receivers.

#### Scenario: Pages of TinyMUX
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --pages --config <dir>` with these stdin lines
  - `Bob pages: hi`
  - `To (Aria, Carol), Bob pages: hi`
  - `From afar, Bob waves`
  - `From afar, to (Aria, Carol): Bob waves`
  - `You paged Bob with ‘hi’`
  - `You paged (Bob, Carol) with 'hi'`
  - `Long distance to (Bob, Carol): Aria waves`
  - `Long distance to Bob: Aria's eyes widen`
  - `Bob whispers “hi”`
- **THEN** the first fields of the lines on stdout are, in order: `Bob`, `Carol+Bob`, `Bob`, `Carol+Bob`, `Bob`, `Bob+Carol`, `Bob+Carol`, `Bob`, and an empty field

#### Scenario: Pages of PennMUSH
- **GIVEN** the game `alpha` extends `pennmush`
- **WHEN** the user runs `mu world match alpha/aria --pages --config <dir>` with these stdin lines
  - `Bob pages: hi`
  - `Bob (B) pages: hi`
  - `Bob pages Aria and Carol: hi`
  - `From afar, Bob waves`
  - `From afar (to Aria and Carol), Bob waves`
  - `You paged Bob and Carol with 'hi'`
  - `Long distance to Bob: Aria waves`
  - `Bob whispers: hi`
- **THEN** the first fields of the lines on stdout are, in order: `Bob`, `Bob`, `Bob+Carol`, `Bob`, `Carol+Bob`, `Bob+Carol`, `Bob`, and an empty field

#### Scenario: Pages of RhostMUSH
- **GIVEN** the game `alpha` extends `rhostmush`
- **WHEN** the user runs `mu world match alpha/aria --pages --config <dir>` with these stdin lines
  - `Bob(B) pages: hi`
  - `(To: Aria(A) and Carol(C)) Bob(B) pages: hi`
  - `(To: Aria and Carol) From afar, Bob waves`
  - `You paged Bob and Carol with 'hi'.`
  - `Long distance to Bob: Aria waves`
  - `Bob whispers "hi"`
- **THEN** the first fields of the lines on stdout are, in order: `Bob`, `Carol+Bob`, `Carol+Bob`, `Bob+Carol`, `Bob`, and an empty field

#### Scenario: Pages of Evennia
- **GIVEN** the game `alpha` extends `evennia`
- **WHEN** the user runs `mu world match alpha/aria --pages --config <dir>` with these stdin lines
  - `Account Bob pages: hi`
  - `Account Bob pages: Bob waves`
  - `You paged Bob with: 'hi'.`
  - `You paged Bob, Carol with: 'hi'.`
  - `Bob whispers: "hi"`
- **THEN** the first fields of the lines on stdout are, in order: `Bob`, `Bob`, `Bob`, `Bob+Carol`, and an empty field

#### Scenario: Pages of AresMUSH
- **GIVEN** the game `alpha` extends `aresmush`
- **WHEN** the user runs `mu world match alpha/aria --pages --config <dir>` with these stdin lines
  - `<PM> (to Aria) Bob says, "hi"`
  - `<PM> (to Aria, Carol) Bob waves.`
  - `<PM> (to Bob) Aria says, "hi"`
  - `<PM> (to Aria<5h>) Bob (Bobby) waves.`
  - `Bob says, "hi"`
- **THEN** the first fields of the lines on stdout are, in order: `Bob`, `Carol+Bob`, `Bob`, `Bob`, and an empty field

### Requirement: The quit pattern is a regex
The field `quit_pattern` SHALL be a regex in the syntax of the pattern of a line rule. It finds the line that asks the game to close the connection. An empty text SHALL mean that the world has no quit pattern, also when its type sets one. A world whose layers set none SHALL have none. A text that does not compile SHALL be an error that names the file and the field.

#### Scenario: A pattern that does not compile
- **GIVEN** the game `alpha` sets `quit_pattern = "("`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `quit_pattern`, and the exit status is 1

#### Scenario: A character replaces the pattern of the type
- **GIVEN** the game `alpha` extends `tinymux`, and the character file `alpha/aria.toml` sets `quit_pattern = "^(QUIT|LOGOUT)$"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows that pattern for `quit_pattern`, on a line that names the character file

#### Scenario: An empty pattern turns the pattern of the type off
- **GIVEN** the game `alpha` extends `tinymux` and sets `quit_pattern = ""`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows no `quit_pattern`, and the exit status is 0

#### Scenario: A world with no built-in type
- **GIVEN** the game `alpha` extends the user type `plain`, which sets no field
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows no `quit_pattern`

#### Scenario: A reload gives an open session a new pattern
- **GIVEN** `alpha/aria` of the type `tinymux` is connected to a fake game with the default reconnect
- **WHEN** the user sets `quit_pattern = "^bye$"` in the game file and runs `mu config reload`, a client sends `bye`, and the game closes the connection
- **THEN** `ListWorlds` returns `alpha/aria` in the state `disconnected`

### Requirement: Each built-in type sets a quit pattern
The types `tinymux`, `aresmush` and `evennia` SHALL set `quit_pattern = "(?i)^quit$"`, and `pennmush` and `rhostmush` SHALL get it from `tinymux`.

#### Scenario: The quit pattern of each built-in type
- **GIVEN** the games `alpha`, `beta`, `gamma`, `delta` and `epsilon` extend `tinymux`, `pennmush`, `rhostmush`, `evennia` and `aresmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** for each game, stdout shows `(?i)^quit$` for `quit_pattern`
- **AND** the line names `built-in tinymux` for `alpha`, `beta` and `gamma`

### Requirement: The header and the footer of a quote
`quote.header` and `quote.footer` SHALL each be a text of at most 256 characters with no control character. A value that breaks one of these rules SHALL be an error that names the file and the field.

#### Scenario: The edges of the header and the footer
- **GIVEN** the game `alpha` sets `quote.header` or `quote.footer` to one of these texts: an empty text, `--- replay ---`, 256 letters `é`, 257 letters `é`, and `a` with a tab
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for the first three texts
- **AND** for each other text, stderr names `games/alpha.toml` and the field, and the exit status is 1

### Requirement: The type evennia takes each page in a MUSH form
The type `evennia` SHALL give the streams `pages` and `main` to a page in a MUSH form: a line that starts with `From afar, `, `From afar (<names>), `, `Long distance to <names>: `, `To (<names>): ` or `To (<names>) you paged: '`. Its `names.pages` SHALL find in each of these forms the listed persons, and the sender of a received one.

#### Scenario: Streams of the MUSH forms
- **GIVEN** the game `alpha` extends `evennia`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `To (Ann, Bob): Carl waves.`
  - `To (Ann, Bob) you paged: 'hello'`
  - `Long distance to Ann: Carl waves.`
  - `From afar, (To Ann and Bob), Cara pages: hi`
  - `From afar (to Ann, Bob), Cara waves.`
  - `To (Ann (A), Bob): Carl waves.`
  - `From afar (to Ann, Bob (B)), Cara waves.`
- **THEN** the first fields of the lines on stdout are, in order: `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`

#### Scenario: Persons of the sent MUSH forms
- **GIVEN** the game `alpha` extends `evennia`
- **WHEN** the user runs `mu world match alpha/aria --pages --config <dir>` with these stdin lines
  - `To (Ann, Bob): Carl waves.`
  - `To (Ann, Bob) you paged: 'hello'`
  - `Long distance to Ann: Carl waves.`
  - `Long distance to (Ann, Bob): Carl waves.`
  - `You paged Ann with: 'hi'`
  - `To (Ann (A), Bob): Carl waves.`
  - `Long distance to (Ann (A), Bob): Carl waves.`
- **THEN** the first fields of the lines on stdout are, in order: `Ann+Bob`, `Ann+Bob`, `Ann`, `Ann+Bob`, `Ann`, `Ann+Bob`, `Ann+Bob`

#### Scenario: Persons of the received MUSH forms
- **GIVEN** the game `alpha` extends `evennia`
- **WHEN** the user runs `mu world match alpha/aria --pages --config <dir>` with these stdin lines
  - `From afar, (To Ann and Bob), Cara pages: hi`
  - `From afar (to Ann, Bob), Cara waves.`
  - `From afar, to Ann and Bob: Cara waves.`
  - `From afar, to (Ann, Bob): Cara waves.`
  - `From afar, Jo Ann pages: hi`
  - `From afar, Cara waves.`
  - `From afar, Cara's eyes widen`
  - `From afar, to (Ann (A), Bob): Cara waves.`
  - `From afar, To Ann and Bob: Cara waves.`
  - `To (Bob) you bow.`
  - `From afar, Jo Ann (J) pages: hi`
  - `From afar, Cara(C) waves.`
  - `From afar (to Ann, Bob (B)), Cara waves.`
- **THEN** the first fields of the lines on stdout are, in order: `Ann+Bob+Cara`, `Ann+Bob+Cara`, `Ann+Bob+Cara`, `Ann+Bob+Cara`, `Jo Ann`, `Cara`, `Cara`, `Ann+Bob+Cara`, `Ann+Bob+Cara`, an empty field, `Jo Ann`, `Cara`, `Ann+Bob+Cara`

### Requirement: A link to nothing under scripts counts by its name
A link to nothing is a symbolic link to a path that does not exist. IF the name of a link to nothing under `scripts` starts with `.`, or does not end in `.lua` in any case, THEN the server SHALL ignore the link, also in the place of the directory of a layer. IF the link has another name, THEN the configuration SHALL have an error that names the link.

#### Scenario: A link to nothing in the place of a layer directory
- **GIVEN** a directory `<dir>` with the world `alpha/aria`, and one of the paths `scripts/global`, `scripts/games` and `scripts/games/alpha` in it is a symbolic link to a path that does not exist
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/aria`, stderr is empty, and the exit status is 0

#### Scenario: The lock file of an editor
- **GIVEN** a directory `<dir>` with the world `alpha/aria`, and `scripts/global/.#a.lua` in it is a symbolic link to a path that does not exist
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/aria`, stderr is empty, and the exit status is 0

#### Scenario: A link to nothing with the name of a Lua file
- **GIVEN** a directory `<dir>` with the world `alpha/aria`, and `scripts/global/b.lua` in it is a symbolic link to a path that does not exist
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `scripts/global/b.lua`, and the exit status is 1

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
