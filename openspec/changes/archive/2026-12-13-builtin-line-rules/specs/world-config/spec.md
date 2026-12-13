# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Built-in types set only quirks`
- TO: `### Requirement: Built-in types set only quirks and line rules`

## ADDED Requirements

### Requirement: The line rules of the built-in types
Each built-in type SHALL give its worlds the line rules `mux-page` and `mux-channel`. A type SHALL get a rule that it does not hold from a type that it extends. A layer SHALL be able to disable or replace such a rule by its id. `mu world show` SHALL name the source `built-in <type>` for it. A built-in rule SHALL keep the line in `main`.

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
- **THEN** the first fields of the lines on stdout are, in order: `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`, `pages,main`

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
- **THEN** the first fields of the lines on stdout are, in order: `main`, `main`

#### Scenario: Lines that are not pages on AresMUSH
- **GIVEN** the game `alpha` extends `aresmush`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with these stdin lines
  - `Bob says, "hi"`
  - `% Bob is not receiving PMs right now.`
- **THEN** the first fields of the lines on stdout are, in order: `main`, `main`

### Requirement: A default rule finds each channel line
The rule `mux-channel` SHALL give the streams `chan-<name>` and `main` to a line that starts with `[<name>] ` on `tinymux`, `rhostmush` and `evennia`, or with `<<name>> ` on `pennmush` and `aresmush`. `<name>` SHALL be 1 to 59 letters, digits, `-`, `_` and spaces, with no space first or last. A stream of more than 64 characters is a bad name. Any other line SHALL get no stream from this rule and no script error. On `aresmush`, `<PM> ` SHALL NOT be a channel.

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

## MODIFIED Requirements

### Requirement: Built-in types set only quirks and line rules
The binary SHALL hold the built-in types `tinymux`, `pennmush`, `rhostmush`, `aresmush` and `evennia`. A built-in type SHALL set only line rules and the quirk fields `charset`, `line_break`, `login.template`, `anti_idle.command`, `names.commands` and `names.patterns`. With `extends`, it gets each quirk that it does not set from another built-in type. It can hold scripts. `pennmush` and `rhostmush` SHALL extend `tinymux`. A user type SHALL NOT have the name of a built-in type.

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

#### Scenario: A built-in type that extends another
- **GIVEN** the games `alpha` and `beta` extend `pennmush` and `rhostmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** for each game, stdout shows `charset = "utf-8"` and `line_break = "%r"`

#### Scenario: A built-in type extends only a built-in type
- **WHEN** a test reads each built-in type
- **THEN** each `extends` names another built-in type, and no chain of types returns to its start

### Requirement: Rules and scripts accumulate
The rules and the scripts of the layers SHALL accumulate in the merge order. The id of a script SHALL be the name of its file without `.lua`. Of two rules with one id, the rule whose layer is first in the order of the check SHALL replace the other. A script with the id of an inherited script SHALL replace that script in its place.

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

### Requirement: Disable names rules and scripts apart
The table `disable` of a layer SHALL hold the lists `rules` and `scripts`, both optional. Each id in `disable.rules` SHALL remove the inherited rule with that id, and each id in `disable.scripts` the inherited script. An id SHALL NOT remove an entry of the other kind. An id that names no inherited entry of its kind SHALL be an error that names the file, the list and the id.

#### Scenario: A disable of the rule keeps the script
- **GIVEN** `global.toml` has the rule `greet`, `scripts/global/greet.lua` exists, and the character sets `disable.rules = ["greet"]`
- **AND** `global.toml` sets `disable.rules = ["mux-page", "mux-channel"]`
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
- **GIVEN** `global.toml` sets `disable.rules = ["mux-whisper"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `global.toml`, `disable.rules` and `mux-whisper`
- **AND** the exit status is 1

#### Scenario: An id that no built-in type holds
- **GIVEN** `global.toml` sets `disable.scripts = ["mux-pgae"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `global.toml`, `disable.scripts` and `mux-pgae`
- **AND** the exit status is 1
