# Spec Delta

## ADDED Requirements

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
- **GIVEN** the game `alpha` sets no `extends` and no key of `names`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `names`, `reply` is empty and `pages` is an empty list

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
  - `You paged Bob, Carol with: 'hi'.`
  - `From afar, Bob pages: hi`
  - `From afar, (To Aria and Carol), Bob pages: hi`
  - `To (Bob, Carol) you paged: 'hi'`
  - `Long distance to Bob: Aria waves`
  - `Bob whispers: "hi"`
- **THEN** the first fields of the lines on stdout are, in order: `Bob`, `Bob+Carol`, `Bob`, `Carol+Bob`, `Bob+Carol`, `Bob`, and an empty field

#### Scenario: Pages of AresMUSH
- **GIVEN** the game `alpha` extends `aresmush`
- **WHEN** the user runs `mu world match alpha/aria --pages --config <dir>` with these stdin lines
  - `<PM> (to Aria) Bob says, "hi"`
  - `<PM> (to Aria, Carol) Bob waves.`
  - `<PM> (to Bob) Aria says, "hi"`
  - `<PM> (to Aria<5h>) Bob (Bobby) waves.`
  - `Bob says, "hi"`
- **THEN** the first fields of the lines on stdout are, in order: `Bob`, `Carol+Bob`, `Bob`, `Bob`, and an empty field
