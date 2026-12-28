# Spec Delta

## MODIFIED Requirements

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
