# text-match Specification

## Purpose

Defines the rule that decides whether a search text matches a text, and which characters of the text a client marks. The search of the journal and each list of the client use this one rule.

## Requirements

### Requirement: A text that holds each word in order matches
A search text SHALL be a list of words, with white space between them. A text SHALL match when it holds each word as one piece, in the order of the search text. A piece is a run of characters that are next to each other, at any place in the text. Two pieces SHALL NOT share a character, and they do not have to be next to each other. White space SHALL only separate the words. A search text with no word SHALL match each text.

#### Scenario: The words in the order of the search text
- **GIVEN** the journal of a server holds the lines `The dragon enters the cave.` and `In the cave sleeps a dragon.` of the game for `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `drag cav`
- **THEN** the reply holds the line `The dragon enters the cave.` and no other line

#### Scenario: A word is one piece
- **GIVEN** the journal of a server holds the lines `a dark rage` and `a dragon` of the game for `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `drag`
- **THEN** the reply holds the line `a dragon` and no other line

#### Scenario: A piece in the middle of a word
- **GIVEN** the journal of a server holds the line `a kabob` of the game for `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `bob`
- **THEN** the reply holds the line `a kabob`

#### Scenario: Two pieces share no character
- **GIVEN** the journal of a server holds the lines `nana` and `nanana` of the game for `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `nan ana`
- **THEN** the reply holds the line `nanana` and no other line

#### Scenario: The same word two times
- **GIVEN** the journal of a server holds the lines `the cat` and `the cat and the dog` of the game for `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `the the`
- **THEN** the reply holds the line `the cat and the dog` and no other line

#### Scenario: Spaces around the words
- **GIVEN** the journal of a server holds the lines `page bob` and `look` of the game for `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with a query of two spaces, `page`, three spaces, `bob` and one space
- **THEN** the reply holds the line `page bob` and no other line

#### Scenario: A search text with no word
- **GIVEN** the journal of a server holds the lines `page bob` and `look` of the game for `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with a query of one space
- **THEN** the reply holds both lines

### Requirement: An uppercase letter makes the match read case
The match SHALL ignore case, unless the search text holds an uppercase letter. This rule SHALL read the whole search text, and not each word alone.

#### Scenario: No uppercase letter
- **GIVEN** the journal of a server holds the lines `wave Bob` and `wave bob` of the game for `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `bob`
- **THEN** the reply holds both lines

#### Scenario: An uppercase letter
- **GIVEN** the journal of a server holds the lines `wave Bob` and `wave bob` of the game for `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `Bob`
- **THEN** the reply holds the line `wave Bob` and no other line

#### Scenario: An uppercase letter in one word
- **GIVEN** the journal of a server holds the lines `Bob waves` and `Bob Waves` of the game for `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `Bob waves`
- **THEN** the reply holds the line `Bob waves` and no other line

#### Scenario: A capital letter with an accent
- **GIVEN** the journal of a server holds the line `page Šarka` of the game for `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `šarka`
- **THEN** the reply holds the line `page Šarka`

### Requirement: Each character stands for itself
A letter with an accent SHALL NOT match the same letter with no accent, and the letter with no accent SHALL NOT match the letter with the accent. This SHALL hold for an accent that is a character of its own after the letter too. No character SHALL have a special meaning in the search text. Each character other than white space SHALL match only itself, or its other case by the rule of the case.

#### Scenario: An accent in a text
- **GIVEN** the journal of a server holds the lines `one café` and `one cafe` of the game for `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `cafe`
- **THEN** the reply holds the line `one cafe` and no other line

#### Scenario: An accent as a character of its own
- **GIVEN** the journal of a server holds a line of the game for `alpha/aria` with the text `cafe` and then the character U+0301
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `cafe`
- **THEN** the reply holds no line

#### Scenario: A percent sign and an underscore
- **GIVEN** the journal of a server holds the lines `100% sure`, `100 sure`, `a_b` and `axb` of the game for `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `100%`, and then with the query `a_b`
- **THEN** the first reply holds the line `100% sure` and no other line
- **AND** the second reply holds the line `a_b` and no other line

#### Scenario: Quotes, a star and an exclamation mark
- **GIVEN** the journal of a server holds the lines `Bob says "now"`, `bob's hat`, `a*b` and `page bob` of the game for `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the queries `"now"`, `b's`, `a*b` and `!bob`, one after the other
- **THEN** the first three replies hold the lines `Bob says "now"`, `bob's hat` and `a*b`, one line each
- **AND** the fourth reply holds no line

### Requirement: The match gives the characters that the words took
The match SHALL give the characters of the text that the words took, so that a client can mark them. Each word SHALL take one place. A place has a start: it is at the start of the text or after white space, or it is after another character that is no letter and no digit, or it is in the middle of a word. Each word SHALL take the first place with the best start, among its places after the word before it that leave room for each later word.

#### Scenario: A place at the start of a word
- **GIVEN** the client runs with the built-in theme, and the user sent `kabob bob` to the world in focus
- **WHEN** the user presses Ctrl+R and types `bob`
- **THEN** the three cells of the second `bob` in the row `kabob bob` have the color `#61afef` and bold
- **AND** no cell of `kabob` has that color

#### Scenario: A place that leaves room for the next word
- **GIVEN** the client runs with the built-in theme, and the user sent `cab ab` to the world in focus
- **WHEN** the user presses Ctrl+R and types `ab b`
- **THEN** the cells of `ab` in `cab` and the cell of `b` in the last word have the color `#61afef` and bold
- **AND** the cell of `a` in the last word does not have that color
