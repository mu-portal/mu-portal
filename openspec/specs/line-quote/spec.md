# line-quote Specification

## Purpose

The client core turns lines of the journal and the quote values of a world into the texts that go back to the game. Each client uses the same rules, so a quote is the same in the terminal client and in the Mac app.

## Requirements

### Requirement: A quote takes lines of the game of one world
A client SHALL give the core a world, lines that a page of the core gave, and a prefix. The core SHALL take each line one time, in the order of the sequence numbers, whatever the order of the client is. IF a line is a line that the player sent, or a line of another world, THEN the core SHALL NOT take the quote, and it SHALL send nothing.

#### Scenario: The order of the journal
- **GIVEN** the world `alpha/aria` has no quote value
- **WHEN** the client gives a quote for `alpha/aria` with the lines of the events 9, 4 and 9, with the texts `nine` and `four`, and an empty prefix
- **THEN** the texts of the quote are `four` and `nine`, in this order

#### Scenario: A sent line
- **WHEN** the client gives a quote for `alpha/aria` with a line of the game and a line that the player sent
- **THEN** the core did not take the quote, and the server gets no call of `Send`

#### Scenario: A line of another world
- **WHEN** the client gives a quote for `alpha/aria` with a line of `beta/bryn`
- **THEN** the core did not take the quote, and the server gets no call of `Send`

### Requirement: A quote is plain text
The text of a line in a quote SHALL be the text of the line with no code of a color. Each character of the line that is a key of the escape table of the world SHALL become the replacement of that key. The core SHALL replace each character one time, and it SHALL NOT replace a character of a replacement, of the prefix or of a line break.

#### Scenario: No color
- **GIVEN** the world `alpha/aria` has no quote value, and a line of the game holds the code for red and the text `a dragon`
- **WHEN** the client gives a quote with that line and an empty prefix
- **THEN** the one text of the quote is `a dragon`

#### Scenario: The escape table
- **GIVEN** the world `alpha/aria` has the escape table `%` to `\%` and `\` to `\\`
- **WHEN** the client gives a quote with the line `50% of a\b` and the prefix `@emit %`
- **THEN** the one text of the quote is `@emit %50\% of a\\b`

#### Scenario: A character with no key
- **GIVEN** the world `alpha/aria` has the escape table `[` to `\[`
- **WHEN** the client gives a quote with the line `é ] x` and an empty prefix
- **THEN** the one text of the quote is `é ] x`

### Requirement: With no groups each line is one text
WHILE the world has `max_bytes` 0 or no line break, the core SHALL make one text for each line that holds a character other than white space. It SHALL drop each other line. The core SHALL judge this on the text of the line before the escape.

#### Scenario: Three lines and an empty line
- **GIVEN** the world `alpha/aria` has no quote value and the line break `%r`
- **WHEN** the client gives a quote with the lines `one`, an empty line, a line of two spaces, and `two`, and the prefix `@emit `
- **THEN** the texts of the quote are `@emit one` and `@emit two`

#### Scenario: An escape of the space
- **GIVEN** the world `alpha/aria` has no line break, and its escape table has one entry, a space to `%b`
- **WHEN** the client gives a quote with the line `a b` and a line of two spaces, and an empty prefix
- **THEN** the one text of the quote is `a%bb`

#### Scenario: A size limit and no line break
- **GIVEN** the world `beta/bryn` has `max_bytes` 100 and no line break
- **WHEN** the client gives a quote with the lines `one` and `two` and an empty prefix
- **THEN** the texts of the quote are `one` and `two`

### Requirement: Lines join into groups under the size limit
WHILE the world has a line break and `max_bytes` above 0, the core SHALL join lines into groups, with a line feed between two lines, and one text SHALL hold one group. The size of a text SHALL be the bytes of the prefix, of its lines after the escape, and of the line break of the world for each line feed. The core SHALL add the next line to a group while the size is at most `max_bytes`.

#### Scenario: Two groups
- **GIVEN** the world `alpha/aria` has the line break `%r` and `max_bytes` 20
- **WHEN** the client gives a quote with the lines `aaaa`, `bbbb` and `cccc`, and the prefix `@emit `
- **THEN** the texts of the quote are `@emit aaaa`, a line feed and `bbbb`, and then `@emit cccc`

#### Scenario: A size that equals the limit
- **GIVEN** the world `alpha/aria` has the line break `%r` and `max_bytes` 16
- **WHEN** the client gives a quote with the lines `aaaa` and `bbbb` and the prefix `@emit `
- **THEN** the one text of the quote holds both lines

#### Scenario: One byte over the limit
- **GIVEN** the world `alpha/aria` has the line break `%r` and `max_bytes` 15
- **WHEN** the client gives a quote with the lines `aaaa` and `bbbb` and the prefix `@emit `
- **THEN** the texts of the quote are `@emit aaaa` and `@emit bbbb`

#### Scenario: The size counts bytes after the escape
- **GIVEN** the world `alpha/aria` has the line break `%r` and the escape table `%` to `\%`
- **WHEN** the client gives a quote with the lines `é%` and `ab`, and an empty prefix
- **THEN** with `max_bytes` 8, the one text of the quote is `é\%`, a line feed and `ab`
- **AND** with `max_bytes` 7, the texts of the quote are `é\%` and `ab`

### Requirement: A line that is longer than the limit goes alone
IF one line with the prefix is longer than `max_bytes`, THEN the core SHALL make one text with that line alone. It SHALL NOT cut the line.

#### Scenario: A long line between two short lines
- **GIVEN** the world `alpha/aria` has the line break `%r` and `max_bytes` 12
- **WHEN** the client gives a quote with the lines `ab`, a line of 30 letters `x`, and `cd`, and the prefix `@emit `
- **THEN** the texts of the quote are `@emit ab`, `@emit ` with the 30 letters `x`, and `@emit cd`

### Requirement: A group keeps an empty line only inside it
A group SHALL NOT start or end with a line that holds no character other than white space before the escape. The core SHALL drop such a line at the start and at the end of a group, and SHALL keep it between two other lines of a group.

#### Scenario: An empty line between two paragraphs
- **GIVEN** the world `alpha/aria` has the line break `%r` and `max_bytes` 100
- **WHEN** the client gives a quote with an empty line, `one`, an empty line, `two` and an empty line, and an empty prefix
- **THEN** the one text of the quote is `one`, two line feeds and `two`

#### Scenario: An empty line at the edge of a group
- **GIVEN** the world `alpha/aria` has the line break `%r` and `max_bytes` 6
- **WHEN** the client gives a quote with the lines `aaaa`, an empty line and `bbbb`, and an empty prefix
- **THEN** the texts of the quote are `aaaa` and `bbbb`

### Requirement: A quote has limits
A quote SHALL hold at most 1000 lines. A prefix SHALL hold at most 64 characters and no control character. IF a quote breaks one of these limits, or none of its lines holds a character other than white space, THEN the core SHALL NOT take the quote, and it SHALL give a warning that names the reason.

#### Scenario: The count of the lines
- **WHEN** the client gives a quote with 1000 lines, and then a quote with 1001 lines
- **THEN** the core took the first quote, and it did not take the second
- **AND** a warning contains `at most 1000 lines`

#### Scenario: The prefix
- **WHEN** the client gives a quote with a prefix of 64 letters `é`, then one with 65 letters `é`, and then one with a prefix that holds a tab
- **THEN** the core took the first quote, and it did not take the other two

#### Scenario: Only empty lines
- **WHEN** the client gives a quote with an empty line and a line of spaces
- **THEN** the core did not take the quote, and a warning contains `no line to send`

### Requirement: A quote says its counts before it goes
WHEN a client asks for the plan of a quote with a world, lines, a prefix, a header and a footer, the core SHALL give the count of the lines that go, the count of the texts, and the wait, the prefix, the header and the footer of the world, and it SHALL send nothing. The counts SHALL be those of the quote that the same values give. The header and the footer SHALL count as one line and one text each.

#### Scenario: The plan of a quote
- **GIVEN** the world `alpha/aria` has the line break `%r`, `max_bytes` 20, the prefix `@emit ` and the wait 500 ms
- **WHEN** the client asks for the plan of a quote with the lines `aaaa`, `bbbb`, `cccc` and an empty line, and the prefix `@emit `
- **THEN** the plan holds 3 lines, 2 texts, the wait 500 ms and the prefix `@emit `
- **AND** the server gets no call of `Send`

#### Scenario: An empty line inside a group counts
- **GIVEN** the world `alpha/aria` has the line break `%r` and `max_bytes` 100
- **WHEN** the client asks for the plan of a quote with the lines `one`, an empty line and `two`, and an empty prefix
- **THEN** the plan holds 3 lines and 1 text

#### Scenario: A world with no quote value
- **GIVEN** the world `alpha/aria` has no quote value
- **WHEN** the client asks for the plan of a quote with the line `one` and an empty prefix
- **THEN** the plan holds 1 line, 1 text, the wait 1000 ms and an empty prefix

#### Scenario: A world with the wait 0
- **GIVEN** the reply of `ListWorlds` gave `alpha/aria` quote values with `wait_ms` 0
- **WHEN** the client asks for the plan of a quote with the line `one` and an empty prefix
- **THEN** the plan holds the wait 0 ms

#### Scenario: The plan of a quote with a header and a footer
- **GIVEN** the world `alpha/aria` has the line break `%r`, `max_bytes` 20, the header `replay starts` and the footer `replay ends`
- **WHEN** the client asks for the plan of a quote with the lines `aaaa`, `bbbb` and `cccc`, the prefix `@emit `, that header and that footer
- **THEN** the plan holds 5 lines and 4 texts, the header `replay starts` and the footer `replay ends`

#### Scenario: The plan without the header of the world
- **GIVEN** the world `alpha/aria` has the header `replay starts`
- **WHEN** the client asks for the plan of a quote with the line `one`, and an empty prefix, header and footer
- **THEN** the plan holds 1 line and 1 text, and the header `replay starts`

### Requirement: A quote goes as a paced send
WHEN the core takes a quote, it SHALL start a paced send to the world of the quote with the texts of the quote and the wait of the world. IF the paced send does not start, THEN the core SHALL NOT take the quote.

#### Scenario: The texts go with the wait of the world
- **GIVEN** the world `alpha/aria` has the wait 500 ms and no other quote value
- **WHEN** the client gives a quote for `alpha/aria` with the lines `one` and `two` and the prefix `@emit `
- **THEN** the server gets `@emit one` for `alpha/aria`
- **AND** the server gets `@emit two` 500 ms after its answer to `@emit one`, and not before

#### Scenario: A world with a running send
- **GIVEN** a paced send to `alpha/aria` runs
- **WHEN** the client gives a quote for `alpha/aria` with the line `one`
- **THEN** the core did not take the quote

### Requirement: A quote can have a header and a footer
A client SHALL give the core a header and a footer with each quote, and an empty text SHALL mean none. The header SHALL be the first text of the quote and the footer the last one, each with the prefix before it. The core SHALL NOT join them with a line or with a group, and it SHALL NOT replace a character of them by the escape table.

#### Scenario: A header and a footer around two lines
- **GIVEN** the world `alpha/aria` has no quote value
- **WHEN** the client gives a quote with the lines `one` and `two`, the prefix `@emit `, the header `replay starts` and the footer `replay ends`
- **THEN** the texts of the quote are `@emit replay starts`, `@emit one`, `@emit two` and `@emit replay ends`, in this order

#### Scenario: A header with groups
- **GIVEN** the world `alpha/aria` has the line break `%r` and `max_bytes` 100
- **WHEN** the client gives a quote with the lines `one` and `two`, an empty prefix, the header `replay starts` and an empty footer
- **THEN** the texts of the quote are `replay starts`, and then `one`, a line feed and `two`

#### Scenario: A header that is longer than the size limit
- **GIVEN** the world `alpha/aria` has the line break `%r` and `max_bytes` 10
- **WHEN** the client gives a quote with the line `one`, an empty prefix, a header of 30 letters `x` and an empty footer
- **THEN** the texts of the quote are the 30 letters `x`, and `one`

#### Scenario: A header with a key of the escape table
- **GIVEN** the world `alpha/aria` has the escape table `%` to `\%`
- **WHEN** the client gives a quote with the line `5%`, an empty prefix, the header `%chreplay` and an empty footer
- **THEN** the texts of the quote are `%chreplay` and `5\%`

#### Scenario: The header of the world and a quote with none
- **GIVEN** the world `alpha/aria` has the header `replay starts`
- **WHEN** the client gives a quote with the line `one`, and an empty prefix, header and footer
- **THEN** the one text of the quote is `one`

### Requirement: A header and a footer have limits
A header and a footer SHALL each hold at most 256 characters and no control character. IF one of them breaks a limit, or none of the lines of the quote holds a character other than white space, THEN the core SHALL NOT take the quote, and it SHALL give a warning that names the reason. The header and the footer SHALL NOT count for the limit of 1000 lines.

#### Scenario: The edges of a header and a footer
- **WHEN** the client gives quotes whose header is 256 letters `é`, 257 letters `é`, or `a` with a tab, and quotes whose footer is each of these texts
- **THEN** the core took the two quotes with 256 letters, and it did not take the other four
- **AND** the warning of each refused quote names `header` or `footer`, the text that breaks the limit

#### Scenario: 1000 lines with a header and a footer
- **WHEN** the client gives a quote with 1000 lines, a header and a footer
- **THEN** the core took the quote

#### Scenario: Only empty lines between a header and a footer
- **WHEN** the client gives a quote with an empty line, a header and a footer
- **THEN** the core did not take the quote, and a warning contains `no line to send`
