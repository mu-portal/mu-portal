# Spec Delta

## ADDED Requirements

### Requirement: An event of a page names its other persons
For each line from the game, the server SHALL try the `names.pages` of its world in order, on the same text as `names.patterns`, and the first pattern that matches SHALL decide. The event SHALL carry the names of that match in `page_names`, each one time in any case, in the order of the line. A line with no match, and each event that is not a game line, SHALL carry no `page_names`.

#### Scenario: A page that the player gets and one that the player sends
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`
- **WHEN** its game sends `Bob pages: hi` and `You paged Bob with 'hello'`, and a client reads the stream
- **THEN** both events have the page names `Bob`
- **AND** the second event has no player name

#### Scenario: A page to several characters
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`
- **WHEN** its game sends `To (Aria, Jo Ann), Bob pages: hi`, and a client reads the stream
- **THEN** the event has the page names `Jo Ann` and `Bob`

#### Scenario: A line that is no page
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`
- **WHEN** its game sends `Bob whispers “hi”` and `Bob says, “Carol pages: hi”`, and a client reads the stream
- **THEN** no event has a page name

#### Scenario: A typed page
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client sends `page Bob=hi` to `alpha/aria` and reads the stream
- **THEN** the player event has the player name `Bob` and no page name

### Requirement: Page names are not stored and change no other name
The server SHALL find `page_names` when it sends an event and SHALL NOT write them to the journal. `page_names` SHALL NOT change `player_names`, the streams of a line or the list of names of a world.

#### Scenario: Page names after a restart of the server
- **GIVEN** a server with a journal file and the configured world `alpha/aria` of the type `tinymux`, whose game sent `You paged Bob with 'hi'`
- **WHEN** the server stops and starts again, and a client reads the stream from the first event
- **THEN** the event has the page names `Bob` and no player name

### Requirement: The names of a page come from each group of the match
Each group of a match of `names.pages` that took part SHALL give a list of names, which commas and the word ` and ` split. The server SHALL trim the spaces around each name, remove a text in parentheses or in angle brackets at the end of a name, such as the alias in `Bob(B)` or the mark in `Aria<5h>`, and leave out an empty name. It SHALL apply the rules of the requirements "A name has a fixed form" and "The own character gives no name" to each name.

#### Scenario: Aliases and marks
- **GIVEN** the game `alpha` extends `tinymux` and sets `names.pages = ['^To \(([^)]*)\), (.+?) pages: ']`
- **WHEN** the user runs `mu world match alpha/aria --pages --config <dir>` with the stdin line `To (Aria(A), Carol<5h> and Jo Ann), Bob(B) pages: hi`
- **THEN** stdout is the line `Carol+Jo Ann+Bob` TAB and the stdin line

### Requirement: mu world match --pages shows the other persons of each line
`mu world match <world> --pages --config <dir>` SHALL read stdin as `mu world match` does. For each line, it SHALL print the names that `names.pages` finds, joined by `+`, or nothing, then a TAB, then the line. It SHALL run no line rule. It SHALL leave out the own character as the server does. It SHALL print each error of a pattern on stderr and still exit 0. `--pages` and `--names` together SHALL be a usage error with the exit status 2.

#### Scenario: Pages in both directions
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --pages --config <dir>` with the stdin lines `Bob pages: hi`, `You paged (Bob, Carol) with 'hi'` and `hello`
- **THEN** stdout is the lines `Bob` TAB `Bob pages: hi`, `Bob+Carol` TAB `You paged (Bob, Carol) with 'hi'`, and TAB `hello`
- **AND** the exit status is 0

#### Scenario: Two flags
- **WHEN** the user runs `mu world match alpha/aria --pages --names --config <dir>`
- **THEN** the exit status is 2
