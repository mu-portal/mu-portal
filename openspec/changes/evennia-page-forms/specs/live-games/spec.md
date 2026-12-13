# Spec Delta

## MODIFIED Requirements

### Requirement: The commands in their TinyMUX form reach each live game
For each family, the test SHALL send an emit, an `@emit`, a pose and a page in their TinyMUX form, through the scripts of the built-in type. The page SHALL go to the account of the world. Each line SHALL hold a text that no other line holds. For each line, a line from the game that does not hold the line as sent SHALL hold that text. AresMUSH refuses a page to the sender alone, so its check SHALL find the answer of the game to the page instead.

#### Scenario: The commands on TinyMUX
- **GIVEN** a world of type `tinymux` that logged in
- **WHEN** the world sends `emit` with a text, `@emit` with a second text, `:` with a third text, and `p wizard=:` with a fourth text
- **THEN** for each text, a line from the game holds it

#### Scenario: The commands on AresMUSH
- **GIVEN** a world of type `aresmush` that logged in
- **WHEN** the world sends `emit` with a text, `@emit` with a second text, `:` with a third text, and `p Headwiz,Headwiz=:` with a fourth text
- **THEN** for each of the first three texts, a line from the game holds it
- **AND** a line from the game holds `You can't PM just yourself.`

#### Scenario: The commands on Evennia
- **GIVEN** a world of type `evennia` that logged in
- **WHEN** the world sends `emit` with a text, `@emit` with a second text, `;'s` with a third text, `p admin=:` with a fourth text, `p admin=;'s` with a fifth text, `p ;'s` with a sixth text, and `w admin=` with a seventh text
- **THEN** for each of the first two texts, a line from the game holds it
- **AND** a line from the game holds `admin's` and the third text
- **AND** a line from the game holds `admin` and the fourth text
- **AND** a line from the game holds `admin 's` and the fifth text
- **AND** a line from the game holds `admin 's` and the sixth text
- **AND** a line from the game holds the seventh text
