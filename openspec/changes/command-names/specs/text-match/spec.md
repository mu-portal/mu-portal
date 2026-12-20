# Spec Delta

## MODIFIED Requirements

### Requirement: The match gives the characters that the words took
The match SHALL give the characters of the text that the words took, so that a client can mark them. Each word SHALL take one place. A place has a start: it is at the start of the text or after white space, or it is after another character that is no letter and no digit, or it is in the middle of a word. Each word SHALL take the first place with the best start, among its places after the word before it that leave room for each later word.

#### Scenario: A place at the start of a word
- **GIVEN** the client runs with the built-in theme, and the user sent `kabob bob` to the current world
- **WHEN** the user presses Ctrl+R and types `bob`
- **THEN** the three cells of the second `bob` in the row `kabob bob` have the color `#61afef` and bold
- **AND** no cell of `kabob` has that color

#### Scenario: A place that leaves room for the next word
- **GIVEN** the client runs with the built-in theme, and the user sent `cab ab` to the current world
- **WHEN** the user presses Ctrl+R and types `ab b`
- **THEN** the cells of `ab` in `cab` and the cell of `b` in the last word have the color `#61afef` and bold
- **AND** the cell of `a` in the last word does not have that color
