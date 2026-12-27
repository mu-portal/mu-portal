# Spec Delta

## ADDED Requirements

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
