# player-names Specification

## Purpose

The server finds the names of players in the pages and the whispers of a world, and gives them to each client with the event. The client keeps them in a list for each world, so that completion can offer them.

## Requirements

### Requirement: A pattern finds the sender of a game line
For each line from the game, the server SHALL try the `names.patterns` of its world in order. The first pattern that matches SHALL decide, and its group 1 is the name. A pattern SHALL see the text of the line with no color codes, up to `match_kib`. The event that a client gets SHALL carry the name in `player_names`. A line with no match SHALL carry no name. A pattern SHALL NOT change the streams of a line.

#### Scenario: The sender of a page
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client sends `@line Bob pages: hi` to `alpha/aria` and reads the stream
- **THEN** the game event `Bob pages: hi` has the one player name `Bob` and the one stream `main`

#### Scenario: A line that only quotes a page
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client sends `Bob pages: hi` to `alpha/aria` and reads the stream
- **THEN** the game event `You say, "Bob pages: hi"` has no player name

#### Scenario: A colored page
- **GIVEN** a world of the type `tinymux` whose game sends `ESC [1m`, `Bob`, `ESC [0m` and ` pages: hi` as one line
- **WHEN** a client reads the stream
- **THEN** the event of the line has the one player name `Bob`

### Requirement: A name has a fixed form
The server SHALL trim the spaces around each name. A name SHALL have 1 to 64 characters, and SHALL hold no control character and none of `,`, `=`, `"`, `[`, `]`, `(`, `)`, `{`, `}`, `%`, `\` and `;`. The server SHALL leave out a name that breaks one of these rules. If a pattern matches but gives no such name, the line SHALL have no name, and no later pattern SHALL run.

#### Scenario: The edges of a name
- **GIVEN** the game `alpha` sets `names.patterns = ['^<(.*)> ', '^<a(.)']`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `< Bob > x`, `<> x`, `<a,b> x`, `<a=b> x`, `<a"b> x`, `<a[u(b)]> x`, and two lines `<n> x` where `n` is 64 and 65 letters `é`
- **THEN** the part of stdout before the first TAB is `Bob` for the first line and the 64 letters for the seventh line
- **AND** it is empty for each other line

### Requirement: A typed line gives the names of its list
WHEN a line of the player starts with a command of `names.commands` in any case and one or more spaces, and holds a `=` after them, its event SHALL carry the names before the first `=`. If the list holds a double quote, each quoted text is one name, and spaces and commas split the rest. Otherwise commas split the list, or spaces if it holds no comma. The line SHALL be the text that the game got. Each other event that is not a game line SHALL carry no name.

#### Scenario: Three forms of a list
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client sends `page Bob  Ann=hi`, `P Jo Ann, Bob=hi` and `w "Jo Ann" Bob=a=b` to `alpha/aria` and reads the stream
- **THEN** the player events have the names `Bob` and `Ann`, then `Jo Ann` and `Bob`, then `Jo Ann` and `Bob`

#### Scenario: Lines with no list of names
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client sends `page hello there`, `look Bob=x`, `pages Bob=x`, `page =hi` and `page/noeval Bob=hi` to `alpha/aria` and reads the stream
- **THEN** no player event has a player name

### Requirement: The own character gives no name
The server SHALL leave out of `player_names` each name that equals the login name of the world without double quotes around it, or the character part of its name, in any case. `mu world match --names` SHALL still print such a name.

#### Scenario: A login name with a space
- **GIVEN** the configured world `alpha/jo-ann` of the type `tinymux` with the login name `Jo Ann`, or the same name in double quotes, whose game sent `Jo Ann pages: a` and `Bob pages: b`
- **WHEN** a client reads the stream
- **THEN** the event `Jo Ann pages: a` has no player name, and the event `Bob pages: b` has the one player name `Bob`

#### Scenario: The character part of the id
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `@line Aria pages: a`, types `page ` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`

### Requirement: The journal does not store names
The server SHALL find the names of an event when it sends the event to a client, and SHALL NOT write them to the journal. It SHALL use the `names` that `ListWorlds` describes for that world at that moment, for old events too. An event of a world that the server does not hold SHALL carry no name.

#### Scenario: Names after a restart of the server
- **GIVEN** a server with a journal file and the configured world `alpha/aria` of the type `tinymux`, whose game sent `Bob pages: hi`
- **WHEN** the server stops and starts again, and a client reads the stream from the first event
- **THEN** the event `Bob pages: hi` has the one player name `Bob`

#### Scenario: A new pattern reads old events
- **GIVEN** the configured world `alpha/aria` of the type `tinymux`, whose game sent `Bob beeps you.`
- **WHEN** the user sets `names.patterns = ['^(\w+) beeps you']`, runs `mu config reload` and connects the world again, and a client then reads the stream from the first event
- **THEN** the event `Bob beeps you.` has the one player name `Bob`

#### Scenario: A world that left the configuration
- **GIVEN** the configured world `alpha/aria` of the type `tinymux`, whose game sent `Bob pages: hi`
- **WHEN** the user runs `mu world remove alpha/aria`, and a client then reads the stream from the first event
- **THEN** the event `Bob pages: hi` has no player name

### Requirement: A bad match turns its pattern off
IF a match ends in an error of the engine, such as the backtrack limit, takes more than 250 ms or ends in a panic of the engine, THEN that pattern SHALL give no name for the line, and the next pattern SHALL run. The pattern SHALL be off for the rest of that stream until a connect event of the world. The server SHALL write one warning to its log that names the world and the pattern, such as `names.patterns[0]`. The warning SHALL NOT hold the text of the line.

#### Scenario: A pattern that backtracks too much
- **GIVEN** the game `alpha` sets `names.patterns = ['^(a|aa)+\1b', '^(a)']`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with two stdin lines of 40 letters `a`
- **THEN** stdout has two lines that start with `a` TAB
- **AND** stderr holds one line, which contains `names.patterns[0]` and `backtrack limit`, and the exit status is 0

#### Scenario: The warning of the server
- **GIVEN** a configured world `alpha/aria` with `names.patterns = ['^(a|aa)+\1b']`, whose game sent two lines of 40 letters `a`
- **WHEN** a client reads the stream
- **THEN** the log of the server holds one warning with `alpha/aria` and `names.patterns[0]`
- **AND** the warning does not hold the line

### Requirement: `mu world match --names` shows the name of each line
`mu world match <world> --names --config <dir>` SHALL read stdin as `mu world match` does. For each line, it SHALL print the name that `names.patterns` finds, or nothing, then a TAB, then the line. It SHALL run no line rule. It SHALL print each error of a pattern on stderr and still exit 0. An unknown world or a bad configuration SHALL be an error with the exit status 1.

#### Scenario: One page and one other line
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `Bob pages: hi` and `hello`
- **THEN** stdout is the lines `Bob` TAB `Bob pages: hi` and TAB `hello`
- **AND** the exit status is 0

#### Scenario: A rule does not show
- **GIVEN** `global.toml` has the rule `page` with `pattern = 'pages: '` and `stream = "pages"`, and the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin line `Bob pages: hi`
- **THEN** stdout is the line `Bob` TAB `Bob pages: hi`

### Requirement: The client keeps the names of each world
The client SHALL keep one list of names for each world, the newest first. A name of a new event SHALL move to the front. For an event with several names, the last one SHALL be the first in the list. Two names that differ only in case SHALL be one name, with the spelling of the last game line that gave it. The list SHALL hold at most 1000 names, and the oldest SHALL go first.

#### Scenario: The newest name comes first
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `@line Bob pages: a`, `@line Ann pages: b` and `@line Bob pages: c`, types `page ` and presses Ctrl+Space
- **THEN** the rows of the completion menu are `Bob` and `Ann`

#### Scenario: The spelling of the game
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `@line Bob pages: a` and `page bob=hi`, types `page ` and presses Ctrl+Space
- **THEN** the one row of the completion menu is `Bob`

#### Scenario: Two names of one line
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `page Bob Ann=hi`, types `page ` and presses Ctrl+Space
- **THEN** the rows of the completion menu are `Ann` and `Bob`

#### Scenario: Two worlds
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the game of `beta/bryn` sent `Bob pages: hi`
- **WHEN** the user types `page ` in `alpha/aria` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`

#### Scenario: A new client has the names
- **GIVEN** a server with the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** a second client starts, and the user types `page bo` in it and presses Tab
- **THEN** its editor holds `page Bob`

### Requirement: The words of a known name are one name
IF a list of a line of the player holds no comma and no double quote, and its words, joined with one space each, are a name that the client already holds in any case, THEN the client SHALL take them as that one name. This SHALL also hold if one word is the own character. An Evennia world needs this, because its game gets a name with a space and no mark around it.

#### Scenario: A name with a space on a second page
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `@line Jo Ann pages: a` and `page jo ann=hi`, types `page ` and presses Ctrl+Space
- **THEN** the one row of the completion menu is `Jo Ann`

#### Scenario: A known name that holds the own character
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `@line Jo Aria pages: a` and `page jo aria=hi`, types `page ` and presses Ctrl+Space
- **THEN** the one row of the completion menu is `Jo Aria`

### Requirement: A world describes the list of its game
The table `names.who` of a layer SHALL set `command`, the line that asks the game for its list; `first`, `row` and `last`, the patterns of the first line, of a row (group 1 is the name) and of the last line; and `auto`, whether mu sends the command after a connect, with the default `true`. A world that sets some of `command`, `first`, `row` and `last`, but not all four, SHALL be a configuration error that names the missing field. A pattern SHALL compile, and `row` SHALL have a group 1.

#### Scenario: A part of the table
- **GIVEN** a game of a type of the user with no base, which sets only `names.who.command = "WHO"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `names.who.first` and the exit status is 1

#### Scenario: A row with no group
- **GIVEN** a game of the type `tinymux` that sets `names.who.row = "x"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `names.who.row` and the exit status is 1

#### Scenario: A layer changes one field
- **GIVEN** a game of the type `tinymux` that sets `names.who.auto = false`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** the table `names` on stdout shows `who.auto = false` and the `who.command` of `tinymux`

### Requirement: mu asks for the list after a connect
WHEN a world with a stored login and a `names.who` with `auto` connects, the server SHALL send `command` once, after the login line. The line SHALL be recorded as an input of the system, so the client shows it in the stream `sent` and marks no world for it. A world with no stored login, or with `auto = false`, SHALL get no command on connect.

#### Scenario: A connect with a login
- **GIVEN** a configured world with a login and a `names.who`
- **WHEN** the world connects
- **THEN** the game receives the login line and then `command`, once

#### Scenario: A connect with no login
- **GIVEN** a configured world with a `names.who` and no login
- **WHEN** the world connects
- **THEN** the game receives no `command`

#### Scenario: Turned off
- **GIVEN** a configured world with a login, a `names.who` and `names.who.auto = false`
- **WHEN** the world connects
- **THEN** the game receives no `command`

### Requirement: The reply of a hidden command goes to an internal stream
WHILE a command that mu sent waits for its reply, the server SHALL give each line from the first line to the last line of the reply the one stream `__player_names`, and SHALL run no line rule on it. Lines before the first line SHALL keep their streams. The lines SHALL stay in the journal, each with the metadata `mu.reply` = `player_names`, and that metadata SHALL give them their stream. A `WHO` that the user types SHALL keep its streams.

#### Scenario: A hidden reply between other lines
- **GIVEN** a game that answers the hidden command with a line `before`, a reply and a line `after`
- **WHEN** a client reads the stream
- **THEN** each line of the reply has the one stream `__player_names`
- **AND** `before` and `after` have the stream `main`

#### Scenario: A rule that matches a row
- **GIVEN** a rule with `pattern = "Bob"` and `stream = "friends"`, and a hidden reply with a row of `Bob`
- **WHEN** a client reads the stream
- **THEN** the row has the one stream `__player_names`

#### Scenario: A reply that the user typed
- **GIVEN** a world whose hidden reply ended
- **WHEN** the user sends `command` and the game answers with a reply
- **THEN** each line of that reply has the stream `main`

#### Scenario: The metadata of a reply
- **GIVEN** a server with `--journal-file <dir>/j.db`, and a game that answers the hidden command with a line `before` and a reply
- **WHEN** the server stops, and a test reads the events from `<dir>/j.db`
- **THEN** each line of the reply has the metadata `mu.reply` = `player_names`, and `before` has none

#### Scenario: A reply of a world that left the configuration
- **GIVEN** a server with a journal file that holds a hidden reply of the configured world `alpha/aria`
- **WHEN** the user runs `mu world remove alpha/aria`, and a client reads the stream from sequence 1
- **THEN** each line of the reply has the one stream `__player_names`

### Requirement: A reply has limits
A reply SHALL end at its last line, at its 500th line (the first line is line 1), or at a line that comes more than 10 seconds after its first line. A command whose first line does not come in 10 seconds SHALL wait no more, also with no line from the game. After the end, a line SHALL show as normal. A disconnect SHALL end the wait.

#### Scenario: No last line
- **GIVEN** a hidden command whose game sends a first line and 600 other lines
- **WHEN** a client reads the stream
- **THEN** the 500th line of the reply has the stream `__player_names` and the 501st has `main`

#### Scenario: A late reply
- **GIVEN** a hidden command whose game sends nothing for more than 10 seconds and then a reply
- **WHEN** a client reads the stream
- **THEN** each line of the reply has the stream `main`

#### Scenario: A drop in a reply
- **GIVEN** a hidden command whose game sends a first line and one row and then drops
- **WHEN** the world connects again and the game sends a line in the form of a row
- **THEN** that line has the stream `main`

### Requirement: A reply with no last line is named
If a hidden reply that started ends with no last line, by the count of lines or by the time, the server SHALL record one script error that names `names.who.last`, at its 500th line, or with the next line or request after the time. It SHALL record no other such error until the world connects again.

#### Scenario: A reply with no last line is named
- **GIVEN** a hidden command whose game sends a first line, waits more than 10 seconds and sends a line, two times
- **WHEN** a client reads the events
- **THEN** there is one script error, and its text contains `names.who.last`

### Requirement: A pattern of the list that is off stays off
A pattern of the list that went off while the server read a reply to `command` SHALL stay off for each later reply, until the world connects again or a reload changes the table `names.who` of the world. Such a reload SHALL turn each pattern of the list on for these replies.

#### Scenario: A pattern stays off
- **GIVEN** a connected world with `names.who.first = '^(a|aa)+\1b'`, which passes the backtrack limit on a line of 100 letters `a`
- **AND** the game answered `/players-refresh` with such a line, so the journal holds one script error that names `names.who.first`
- **WHEN** the user sends `/players-refresh` again more than 10 seconds later, and the game sends such a line again
- **THEN** the journal still holds exactly one script error

#### Scenario: A reload turns a corrected pattern on
- **GIVEN** a connected world with `names.who.first = '^(a|aa)+\1b'`, which is off because it passed the backtrack limit on a line of the game
- **WHEN** a reload sets `names.who.first = '^first$'` with no new connection, the user sends `/players-refresh`, and the game answers with the lines `before`, `first`, `row Bob`, `last` and `after`
- **THEN** the lines `first`, `row Bob` and `last` have the one stream `__player_names`
- **AND** the lines `before` and `after` have the one stream `main`

### Requirement: The client can ask for the list again
The client command `/players-refresh` SHALL ask the server to send `command` to the current world, or to the world of its argument, also with no stored login and with `auto = false`. It SHALL give an error for a world that is not connected, and for a world with no `names.who`. While a command waits for its reply, a new request SHALL send nothing.

#### Scenario: A request
- **GIVEN** a connected world with a `names.who` and no login
- **WHEN** the user sends `/players-refresh`
- **THEN** the game receives `command`, and its reply is hidden

#### Scenario: A world with no list
- **GIVEN** a connected world with no `names.who`
- **WHEN** the user sends `/players-refresh`
- **THEN** the client shows an error that names the world, and the game receives nothing

#### Scenario: A second request
- **GIVEN** a command that waits for its reply
- **WHEN** the user sends `/players-refresh`
- **THEN** the game receives no second `command`

#### Scenario: A request after a silent game
- **GIVEN** a command that got no reply and no other line for more than 10 seconds
- **WHEN** the user sends `/players-refresh`
- **THEN** the game receives `command` again

### Requirement: The rows of a list give names
For each reply of the list, hidden or typed, the server SHALL take group 1 of `row` from each line between the first line and the last line as a name, under the rules of the form of a name and of the own character. The event SHALL carry it apart from the names of pages, whispers and typed lists. The limits of a reply SHALL apply. `mu world match --names` SHALL print the name of a row too.

#### Scenario: A typed list
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with a `WHO` reply of TinyMUX on stdin
- **THEN** each row prints its player name, and the first line and the last line print no name

#### Scenario: A row outside a list
- **GIVEN** the same world
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with one row and no first line
- **THEN** it prints no name

### Requirement: Names of a list rank after met names
The client SHALL offer the names of pages, whispers and typed lists first, then the names that only a list of the game gave. A name of both kinds SHALL count as the first kind. The words of a known name rule SHALL hold for both kinds. The two kinds together SHALL hold at most 1000 names; the oldest name that only a list gave SHALL go first.

#### Scenario: The order of completion
- **GIVEN** a world where `Cid` paged the player, after which the `WHO` list gave `Ann` and `Bob`
- **WHEN** the user types `page ` and presses Ctrl+Space
- **THEN** `Cid` is the first row, before `Ann` and `Bob`

#### Scenario: A person before the first page
- **GIVEN** a world whose hidden reply holds `Bob`
- **WHEN** the user types `page bo` and presses Tab
- **THEN** the editor holds `page Bob`

### Requirement: The built-in types describe their lists
The built-in types `tinymux`, `rhostmush`, `pennmush`, `aresmush` and `evennia` SHALL set `names.who` so that the stock reply of their server gives the name of each row.

#### Scenario: The stock reply of each type
- **GIVEN** a world of each of the five types
- **WHEN** the user runs `mu world match <world> --names --config <dir>` with the stock reply of that server on stdin
- **THEN** each row prints its player name, and no other line prints a name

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
Each group of a match of `names.pages` that took part SHALL give a list of names, which commas and the word ` and ` split. The server SHALL trim the spaces around each name, remove a text in parentheses, in angle brackets or in square brackets at the end of a name, such as the alias in `Bob(B)` or a mark in `Aria<5h>` or `Aria[Web]`, and leave out an empty name. It SHALL apply the rules of the requirements "A name has a fixed form" and "The own character gives no name" to each name.

#### Scenario: Aliases and marks
- **GIVEN** the game `alpha` extends `tinymux` and sets `names.pages = ['^To \((.*)\), (\S+) pages: ']`
- **WHEN** the user runs `mu world match alpha/aria --pages --config <dir>` with the stdin line `To (Aria(A), Carol<5h> and Jo Ann), Bob(B) pages: hi`
- **THEN** stdout is the line `Carol+Jo Ann+Bob` TAB and the stdin line

#### Scenario: The marks of AresMUSH
- **GIVEN** the game `alpha` extends `aresmush`
- **WHEN** the user runs `mu world match alpha/aria --pages --config <dir>` with these stdin lines
  - `<PM> (to Ann[Web]) Jo waves.`
  - `<PM> (to Ann<Off>) Jo waves.`
  - `<PM> (to Ann<AFK>) Jo waves.`
  - `<PM> (to Ann<2h>) Jo waves.`
  - `<PM> (to Ann) Jo waves.`
  - `<PM> (to Ann<2h>, Bob[Web]) Jo waves.`
- **THEN** the first fields of the lines on stdout are, in order: `Ann+Jo`, `Ann+Jo`, `Ann+Jo`, `Ann+Jo`, `Ann+Jo`, `Ann+Bob+Jo`
- **AND** with `--names` in place of `--pages`, each of these lines gives `Jo`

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
