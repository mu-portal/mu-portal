# Spec Delta

## MODIFIED Requirements

### Requirement: The patterns of Evennia and AresMUSH find a sender
The types `evennia` and `aresmush` SHALL set `names.patterns`. On `evennia`, the server SHALL find the sender of a page and of a whisper in the default format. It SHALL also find the sender of a page in the form `From afar, `, also with a list of receivers. On `aresmush`, it SHALL find the sender of a page in the default format, which is the first word after the list of receivers.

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
- **THEN** the names are, in order: `Jo Ann`, `Bob`, `Bob`, `Bob`, `Bob`, `Bob`, `Bob`

#### Scenario: Sent pages of Evennia in a MUSH form
- **GIVEN** the game `alpha` extends `evennia`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `Long distance to Bob: Aria waves` and `You paged Bob with: 'hi'`
- **THEN** neither line has a name

#### Scenario: Lines of AresMUSH
- **GIVEN** the game `alpha` extends `aresmush`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `<PM> (to Aria) Bob says, "hi"`, `<PM> (to Aria<DND>, Carol<3m>) Bob waves.`, `<PM> (to Aria) Bob's here.` and `Bob says, "hi"`
- **THEN** the last line has no name, and the name of each other line is `Bob`
