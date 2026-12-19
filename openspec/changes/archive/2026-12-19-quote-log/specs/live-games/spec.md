# Spec Delta

## ADDED Requirements

### Requirement: A quote group reaches the live TinyMUX game
The live test of the family `tinymux` SHALL send one text that the quote values of the built-in type `tinymux` give for two lines: the prefix, the two lines after the escape, and a line feed between them. The first line SHALL hold each character of the escape table and a text that no other line holds. The second line SHALL hold a second such text. The game SHALL give back two lines, and each SHALL be equal to its line before the escape.

#### Scenario: Two lines with each escaped character
- **GIVEN** a world of type `tinymux` that logged in
- **WHEN** the world sends the text of a quote of the lines `50% \ [add(1,2)] {x}; (y) ^ $ ` with a first marker, and `second ` with a second marker
- **THEN** a line from the game is equal to the first line, and the next line from the game is equal to the second line

### Requirement: A quote group of the size limit comes back whole
The live test of the family `tinymux` SHALL send one text of a quote whose size is the `max_bytes` of the built-in type `tinymux`. Each line of the group SHALL come back from the game, and the last one SHALL NOT be cut.

#### Scenario: A group of the size of the limit
- **GIVEN** a world of type `tinymux` that logged in
- **WHEN** the world sends the text of a quote of lines of 70 letters, each with its number, and a last line of the length that makes the text exactly `max_bytes` bytes, with `%r` for each line feed
- **THEN** a line from the game is equal to each line of the group, the last one included
