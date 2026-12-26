## RENAMED Requirements

- FROM: `### Requirement: Rules and scripts have separate ids`
- TO: `### Requirement: Rules and scripts have separate names`

## MODIFIED Requirements

### Requirement: Each character file makes one world
Each character file SHALL make the world `<game>/<character>`, and its game SHALL be `games/<game>.toml`. A file name that is not a part of a world name SHALL be an error that names the file. So SHALL a character with no game file, and any other file that ends in `.toml`. So SHALL an entry that cannot be read, such as a link to nothing.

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

### Requirement: Rules and scripts accumulate
The rules and the scripts of the layers SHALL accumulate in the merge order. The name of a script SHALL be the name of its file without `.lua`. Of two rules with one name, the rule whose layer is first in the order of the check SHALL replace the other. A script with the name of an inherited script SHALL replace that script in its place.

#### Scenario: Entries from each layer
- **GIVEN** `global.toml` has the rule `hl-page`, the game `alpha` has the rule `hl-ooc`, and the character has the rule `hl-aria`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the rules `hl-aria`, `hl-ooc` and `hl-page`, in that order

#### Scenario: A layer disables an inherited rule
- **GIVEN** `global.toml` has the rules `hl-page` and `hl-ooc`, and the character sets `disable.rules = ["hl-ooc"]`
- **AND** `global.toml` sets `disable.rules = ["mux-page", "mux-channel"]`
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
`mu world show <world>` SHALL list each script of the world as an entry of `scripts` that holds its `id`. The entries SHALL be in the run order of the scripts. Each entry SHALL carry its source: the path of its file relative to the configuration directory, or `built-in <type>`.

#### Scenario: The run order and the sources
- **GIVEN** the game `alpha` extends the user type `rp`, and the files `scripts/global/o.lua`, `scripts/types/rp/t.lua`, `scripts/games/alpha/g.lua` and `scripts/characters/alpha/aria/c.lua`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout parses as TOML, and its `scripts` hold the names `c`, `g`, `o` and `t`, in that order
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
- **AND** `global.toml` sets `disable.rules = ["mux-page", "mux-channel"]`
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
Each built-in type SHALL give its worlds the line rules `mux-page` and `mux-channel`. A type SHALL get a rule that it does not hold from a type that it extends. A layer SHALL be able to disable or replace such a rule by its name. `mu world show` SHALL name the source `built-in <type>` for it. A built-in rule SHALL keep the line in `main`.

#### Scenario: The rules of each type
- **GIVEN** the games `alpha`, `beta`, `gamma`, `delta` and `epsilon` extend `tinymux`, `pennmush`, `rhostmush`, `evennia` and `aresmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** each output lists the rules `mux-page` and `mux-channel`
- **AND** each rule names the built-in type of its game, but `mux-channel` of `gamma` names `built-in tinymux`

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
