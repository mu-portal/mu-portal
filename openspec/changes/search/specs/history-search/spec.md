## MODIFIED Requirements

### Requirement: The best match is at the bottom
The client SHALL match the texts by the rule of the capability `text-match`. It SHALL rank the texts that match as it ranks the names in the list of commands, with the best match in the last row. A text equal to the search text SHALL rank first, then each text that starts with it, then each other text. Among the other texts, a word at the start of a word of the text SHALL rank before a word in its middle. Between two texts of the same rank and score, the newer text SHALL be nearer to the bottom.

#### Scenario: The newer of two equal matches
- **GIVEN** the user sent `wave ann`, `wave bob` and `look` to the world in focus
- **WHEN** the user presses Ctrl+R and types `wave`
- **THEN** the rows of the list are `wave ann` and `wave bob` from top to bottom, and `wave bob` is selected

#### Scenario: An equal text before a newer text
- **GIVEN** the user sent `look` and then `look bob` to the world in focus
- **WHEN** the user presses Ctrl+R and types `look`
- **THEN** the rows of the list are `look bob` and `look` from top to bottom

#### Scenario: A text that starts with two words
- **GIVEN** the user sent `page bob` and then `page ann, bob` to the world in focus
- **WHEN** the user presses Ctrl+R and types `page b`
- **THEN** the rows of the list are `page ann, bob` and `page bob` from top to bottom

#### Scenario: A backslash before a space
- **GIVEN** the user sent `think a\ b` and then `think a b` to the world in focus
- **WHEN** the user presses Ctrl+R and types `think a\ b`
- **THEN** the last row of the list is `think a\ b`

#### Scenario: The start of a word before its middle
- **GIVEN** the user sent `say bob`, `a-bob` and `kabob` to the world in focus
- **WHEN** the user presses Ctrl+R and types `bob`
- **THEN** the rows of the list are `kabob`, `a-bob` and `say bob` from top to bottom

#### Scenario: A loose match
- **GIVEN** the history of the world in focus holds `page bob`
- **WHEN** the user presses Ctrl+R and types `pgb`
- **THEN** the list shows the one row `no match`

#### Scenario: The words in another order
- **GIVEN** the history of the world in focus holds `page bob=hi`
- **WHEN** the user presses Ctrl+R and types `bob page`, and then removes it and types `page bob`
- **THEN** after `bob page` the list shows the one row `no match`
- **AND** after `page bob` the list shows `page bob=hi`

### Requirement: The match covers the whole text
The match SHALL read the whole text of an entry, whatever its length and its count of lines. White space SHALL only separate the words of the search text, and a search text of only white space SHALL match each text.

#### Scenario: A word on the second line
- **GIVEN** the history of the world in focus holds a text with the lines `Aria waves.` and `She sits down.`
- **WHEN** the user presses Ctrl+R and types `sits`
- **THEN** the list shows the row `Aria waves.⏎She sits down.`

#### Scenario: Two words on two lines
- **GIVEN** the history of the world in focus holds a text with the lines `Aria waves.` and `She sits down.`
- **WHEN** the user presses Ctrl+R and types `waves sits`
- **THEN** the list shows the row `Aria waves.⏎She sits down.`

#### Scenario: A word at the end of a long pose
- **GIVEN** the history of the world in focus holds two texts of 4096 characters that end with `lantern`, and only one of them holds an `é`
- **AND** no other text holds `lantern`
- **WHEN** the user presses Ctrl+R and types `lantern`
- **THEN** the list shows only the rows of those two texts

#### Scenario: The limit of a loose match
- **GIVEN** the history of the world in focus holds a text of 256 bytes and a text of 257 bytes, and each starts with `page bob`
- **WHEN** the user presses Ctrl+R and types `pgb`, and then removes it and types `page b`
- **THEN** after `pgb` the list shows the one row `no match`
- **AND** after `page b` the list shows both texts

#### Scenario: Spaces in the search text
- **GIVEN** the history of the world in focus holds `page bob` and `look`
- **WHEN** the user presses Ctrl+R and types `page` and one space
- **THEN** the list shows only `page bob`
- **AND** with one space alone, the list shows both texts

#### Scenario: A very long word in the search text
- **GIVEN** the history of the world in focus holds one word of 5000 characters, and the editor holds the same word
- **WHEN** the user presses Ctrl+R
- **THEN** the list shows the one row of that word, which ends with `…`, and the client still runs
- **AND** after Esc the editor holds the same word
