# Spec Delta

## MODIFIED Requirements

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
